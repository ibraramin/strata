//! `.vbin` format tests (`docs/specs/ABI.md` §1).

use vasm::{HEADER_SIZE, IMAGE_MAGIC, IMAGE_VERSION, Image, ImageError};

fn header(magic: u32, version: u32, entry: u32, load: u32, size: u32, stack: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&magic.to_le_bytes());
    bytes.extend_from_slice(&version.to_le_bytes());
    bytes.extend_from_slice(&entry.to_le_bytes());
    bytes.extend_from_slice(&load.to_le_bytes());
    bytes.extend_from_slice(&size.to_le_bytes());
    bytes.extend_from_slice(&stack.to_le_bytes());
    bytes
}

#[test]
fn header_is_little_endian_and_starts_with_vbin() {
    let image = Image {
        entry: 0x0010_0004,
        load_addr: 0x0010_0000,
        stack_top: 0x0011_0000,
        payload: vec![0x13, 0x00, 0x00, 0x00],
    };
    let bytes = image.to_bytes();
    assert_eq!(&bytes[0..4], b"VBIN");
    assert_eq!(bytes.len(), HEADER_SIZE as usize + 4);
    assert_eq!(
        u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]),
        0x0010_0004
    );
    assert_eq!(
        u32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]),
        4
    );
    assert_eq!(Image::from_bytes(&bytes), Ok(image));
}

#[test]
fn decode_rejects_bad_magic() {
    let bytes = header(0, IMAGE_VERSION, 0, 0, 0, 0);
    assert_eq!(
        Image::from_bytes(&bytes),
        Err(ImageError::BadMagic { found: 0 })
    );
    assert_eq!(IMAGE_MAGIC, 0x4E49_4256);
}

#[test]
fn decode_rejects_bad_version() {
    let bytes = header(IMAGE_MAGIC, 2, 0, 0, 0, 0);
    assert_eq!(
        Image::from_bytes(&bytes),
        Err(ImageError::BadVersion { found: 2 })
    );
}

#[test]
fn decode_rejects_truncated_input() {
    assert_eq!(
        Image::from_bytes(&[0u8; 8]),
        Err(ImageError::TruncatedHeader)
    );
}

#[test]
fn decode_rejects_a_length_mismatch() {
    let bytes = header(IMAGE_MAGIC, IMAGE_VERSION, 0, 0, 8, 0);
    assert_eq!(
        Image::from_bytes(&bytes),
        Err(ImageError::PayloadLength {
            declared: 8,
            actual: 0
        })
    );
}

#[test]
fn decode_rejects_an_oversized_declared_payload() {
    let bytes = header(IMAGE_MAGIC, IMAGE_VERSION, 0, 0, 0x0040_0000, 0);
    assert_eq!(
        Image::from_bytes(&bytes),
        Err(ImageError::PayloadTooLarge {
            declared: 0x0040_0000
        })
    );
}
