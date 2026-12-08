//! Deterministic PNG output for `vrun run --frame-out` (`docs/specs/ABI.md` §5).
//!
//! The encoder is deliberately dependency-free and byte-stable:
//!
//! - RGBA8, non-interlaced, 640×480 (or any size passed in), filter type 0 on every scanline;
//! - a zlib stream that uses **stored** (uncompressed) deflate blocks, so the bytes depend only on
//!   the pixels — not on a compressor version, a CPU feature or a hash seed;
//! - CRC-32 (IEEE) per chunk and Adler-32 for the zlib stream.
//!
//! A 640×480 frame is ~1.2 MB. Size is not a goal; reproducibility is
//! (`docs/specs/ABI.md` §6: same image + flags = identical framebuffer, and the handoff records a
//! sha256 of the file).

/// PNG signature.
const SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Largest payload one stored deflate block can carry.
const MAX_STORED: usize = 0xFFFF;

/// Encodes an RGBA8 image (`width × height × 4` bytes, row-major) as a PNG file.
pub fn encode(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let expected = u64::from(width) * u64::from(height) * 4;
    if width == 0 || height == 0 {
        return Err(format!("PNG dimensions must be non-zero, got {width}×{height}"));
    }
    if expected != rgba.len() as u64 {
        return Err(format!(
            "PNG needs {expected} bytes of RGBA data for {width}×{height}, got {}",
            rgba.len()
        ));
    }

    // Filtered scanlines: one filter byte (0 = None) before every row.
    let row_len = width as usize * 4;
    let mut raw = Vec::with_capacity((row_len + 1) * height as usize);
    for row in rgba.chunks_exact(row_len) {
        raw.push(0);
        raw.extend_from_slice(row);
    }

    let mut out = Vec::with_capacity(raw.len() + 4096);
    out.extend_from_slice(&SIGNATURE);
    write_chunk(&mut out, b"IHDR", &ihdr(width, height));
    write_chunk(&mut out, b"IDAT", &zlib_stored(&raw));
    write_chunk(&mut out, b"IEND", &[]);
    Ok(out)
}

fn ihdr(width: u32, height: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity(13);
    data.extend_from_slice(&width.to_be_bytes());
    data.extend_from_slice(&height.to_be_bytes());
    data.push(8); // bit depth
    data.push(6); // color type: truecolour with alpha
    data.push(0); // compression: deflate
    data.push(0); // filter method: adaptive
    data.push(0); // interlace: none
    data
}

fn write_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let mut crc = Crc32::new();
    crc.update(kind);
    crc.update(data);
    out.extend_from_slice(&crc.finish().to_be_bytes());
}

/// A zlib stream (`0x78 0x01`) whose deflate body is a sequence of stored blocks.
fn zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + raw.len() / MAX_STORED * 5 + 16);
    out.push(0x78); // CM = 8 (deflate), CINFO = 7 (32 KiB window)
    out.push(0x01); // FCHECK so that 0x7801 % 31 == 0, no preset dictionary
    let mut chunks = raw.chunks(MAX_STORED).peekable();
    if raw.is_empty() {
        out.extend_from_slice(&[0x01, 0, 0, 0xFF, 0xFF]); // final empty stored block
    }
    while let Some(chunk) = chunks.next() {
        let final_block = chunks.peek().is_none();
        out.push(u8::from(final_block)); // BFINAL, BTYPE = 00 (stored)
        let len = chunk.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    out.extend_from_slice(&adler32(raw).to_be_bytes());
    out
}

/// CRC-32 (IEEE 802.3, reflected polynomial `0xEDB8_8320`), as used by PNG chunks.
#[derive(Clone, Copy, Debug)]
pub struct Crc32 {
    state: u32,
}

impl Crc32 {
    /// Starts a new checksum (the initial value is `0xFFFF_FFFF`).
    pub fn new() -> Self {
        Self { state: 0xFFFF_FFFF }
    }

    /// Folds `bytes` into the checksum.
    pub fn update(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.state ^= u32::from(byte);
            for _ in 0..8 {
                let carry = self.state & 1;
                self.state >>= 1;
                if carry != 0 {
                    self.state ^= 0xEDB8_8320;
                }
            }
        }
    }

    /// Returns the finalised checksum.
    pub fn finish(self) -> u32 {
        !self.state
    }
}

impl Default for Crc32 {
    fn default() -> Self {
        Self::new()
    }
}

/// Adler-32 of `bytes`, the zlib stream checksum.
pub fn adler32(bytes: &[u8]) -> u32 {
    const MOD: u32 = 65_521;
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &byte in bytes {
        a = (a + u32::from(byte)) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses the PNG we produce and reconstructs the RGBA rows through the stored zlib stream.
    fn decode(png: &[u8]) -> (u32, u32, Vec<u8>) {
        assert_eq!(&png[..8], &SIGNATURE, "signature");
        let mut offset = 8;
        let mut width = 0;
        let mut height = 0;
        let mut idat = Vec::new();
        let mut saw_end = false;
        while offset < png.len() {
            let len = u32::from_be_bytes(png[offset..offset + 4].try_into().unwrap()) as usize;
            let kind = &png[offset + 4..offset + 8];
            let data = &png[offset + 8..offset + 8 + len];
            let crc = u32::from_be_bytes(
                png[offset + 8 + len..offset + 12 + len].try_into().unwrap(),
            );
            let mut check = Crc32::new();
            check.update(kind);
            check.update(data);
            assert_eq!(crc, check.finish(), "chunk CRC for {:?}", kind);
            match kind {
                b"IHDR" => {
                    width = u32::from_be_bytes(data[0..4].try_into().unwrap());
                    height = u32::from_be_bytes(data[4..8].try_into().unwrap());
                    assert_eq!(&data[8..], &[8, 6, 0, 0, 0], "RGBA8, non-interlaced");
                }
                b"IDAT" => idat.extend_from_slice(data),
                b"IEND" => saw_end = true,
                other => panic!("unexpected chunk {other:?}"),
            }
            offset += 12 + len;
        }
        assert!(saw_end, "IEND present");
        assert_eq!(offset, png.len(), "no trailing bytes");

        assert_eq!(&idat[..2], &[0x78, 0x01], "zlib header");
        assert_eq!(
            u32::from_be_bytes(idat[idat.len() - 4..].try_into().unwrap()),
            adler32(&inflate_stored(&idat[2..idat.len() - 4])),
            "adler32"
        );
        let raw = inflate_stored(&idat[2..idat.len() - 4]);
        let row_len = width as usize * 4 + 1;
        assert_eq!(raw.len(), row_len * height as usize, "scanline bytes");
        let mut pixels = Vec::with_capacity((row_len - 1) * height as usize);
        for row in raw.chunks_exact(row_len) {
            assert_eq!(row[0], 0, "filter type 0");
            pixels.extend_from_slice(&row[1..]);
        }
        (width, height, pixels)
    }

    /// Minimal inflater for the stored blocks this encoder emits.
    fn inflate_stored(mut data: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            let header = data[0];
            assert_eq!(header & 0b110, 0, "stored block");
            let len = u16::from_le_bytes([data[1], data[2]]) as usize;
            let nlen = u16::from_le_bytes([data[3], data[4]]);
            assert_eq!(nlen, !(len as u16), "NLEN complement");
            out.extend_from_slice(&data[5..5 + len]);
            data = &data[5 + len..];
            if header & 1 == 1 {
                assert!(data.is_empty(), "no bytes after the final block");
                return out;
            }
        }
    }

    #[test]
    fn crc32_and_adler32_match_the_reference_vectors() {
        // Reference values for "123456789" (RFC 1950/1952 and the PNG spec's CRC).
        assert_eq!(Crc32::new().finish(), 0);
        let mut crc = Crc32::new();
        crc.update(b"123456789");
        assert_eq!(crc.finish(), 0xCBF4_3926);
        assert_eq!(adler32(b"123456789"), 0x091E_01DE);
        assert_eq!(adler32(b""), 1);
    }

    #[test]
    fn one_red_pixel_round_trips() {
        let png = encode(1, 1, &[255, 0, 0, 255]).expect("encodes");
        assert_eq!(&png[..8], &SIGNATURE);
        let (width, height, pixels) = decode(&png);
        assert_eq!((width, height), (1, 1));
        assert_eq!(pixels, vec![255, 0, 0, 255]);
    }

    #[test]
    fn multi_row_image_round_trips() {
        let width = 3;
        let height = 2;
        let mut rgba = Vec::new();
        for i in 0..(width * height) {
            rgba.extend_from_slice(&[i as u8, (i * 2) as u8, (i * 3) as u8, 255]);
        }
        let png = encode(width, height, &rgba).expect("encodes");
        let (w, h, pixels) = decode(&png);
        assert_eq!((w, h), (width, height));
        assert_eq!(pixels, rgba);
    }

    #[test]
    fn encoding_is_byte_stable() {
        let rgba: Vec<u8> = (0..(4 * 3 * 4)).map(|i| (i * 7) as u8).collect();
        let first = encode(4, 3, &rgba).unwrap();
        let second = encode(4, 3, &rgba).unwrap();
        assert_eq!(first, second);
    }

    #[test]
    fn large_images_span_several_stored_blocks() {
        // 640×480 RGBA is 1,229,280 filtered bytes: 19 stored blocks (18 full + one partial).
        let rgba = vec![0x5Au8; 640 * 480 * 4];
        let png = encode(640, 480, &rgba).expect("encodes");
        let (w, h, pixels) = decode(&png);
        assert_eq!((w, h), (640, 480));
        assert_eq!(pixels.len(), 640 * 480 * 4);
        assert!(pixels.iter().all(|&byte| byte == 0x5A));
    }

    #[test]
    fn size_mismatches_are_rejected() {
        assert!(encode(2, 2, &[0; 15]).is_err());
        assert!(encode(0, 1, &[]).is_err());
        assert!(encode(1, 0, &[]).is_err());
    }
}
