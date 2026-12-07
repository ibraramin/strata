//! The frozen `.vbin` flat image format (`docs/specs/ABI.md` §1).
//!
//! Header (24 bytes, little-endian) followed by the payload:
//!
//! | Off | Field | Meaning |
//! |---|---|---|
//! | 0x00 | magic `0x4E49_4256` | bytes `56 42 49 4E` = "VBIN" |
//! | 0x04 | version | 1 |
//! | 0x08 | entry | absolute entry address |
//! | 0x0C | load_addr | payload load address |
//! | 0x10 | image_size | payload length in bytes |
//! | 0x14 | stack_top | initial `sp` |
//!
//! The image is flat: no segments, no relocations, no linker.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// `.vbin` magic as a little-endian word (`b"VBIN"` read as `u32`).
pub const IMAGE_MAGIC: u32 = 0x4E49_4256;
/// `.vbin` format version written by this assembler.
pub const IMAGE_VERSION: u32 = 1;
/// Size of the `.vbin` header in bytes.
pub const HEADER_SIZE: u32 = 24;
/// Largest payload the format can carry (`4 MiB - 24`).
pub const MAX_IMAGE_PAYLOAD: u32 = 0x0040_0000 - HEADER_SIZE;
/// Default kernel stack top (`docs/specs/MEMORY-MAP.md` §1).
pub const DEFAULT_STACK_TOP: u32 = 0x000F_0000;

/// Why a `.vbin` byte stream could not be decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageError {
    /// Fewer than 24 header bytes.
    TruncatedHeader,
    /// Magic word mismatch.
    BadMagic {
        /// Magic word that was found.
        found: u32,
    },
    /// Unsupported format version.
    BadVersion {
        /// Version word that was found.
        found: u32,
    },
    /// Declared `image_size` does not match the bytes that follow the header.
    PayloadLength {
        /// Payload length declared in the header.
        declared: u32,
        /// Payload bytes actually present.
        actual: usize,
    },
    /// Declared `image_size` exceeds the format limit.
    PayloadTooLarge {
        /// Payload length declared in the header.
        declared: u32,
    },
}

impl fmt::Display for ImageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TruncatedHeader => write!(f, "image is shorter than the 24-byte header"),
            Self::BadMagic { found } => {
                write!(f, "bad image magic {found:#010x} (expected {IMAGE_MAGIC:#010x})")
            }
            Self::BadVersion { found } => {
                write!(f, "unsupported image version {found} (expected {IMAGE_VERSION})")
            }
            Self::PayloadLength { declared, actual } => write!(
                f,
                "header declares {declared} payload bytes but {} are present",
                actual
            ),
            Self::PayloadTooLarge { declared } => write!(
                f,
                "payload of {declared} bytes exceeds the {MAX_IMAGE_PAYLOAD}-byte format limit"
            ),
        }
    }
}

/// A decoded flat image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    /// Absolute entry address (`pc` on boot).
    pub entry: u32,
    /// Address the payload is loaded at.
    pub load_addr: u32,
    /// Initial stack pointer.
    pub stack_top: u32,
    /// Payload bytes, loaded contiguously at [`Image::load_addr`].
    pub payload: Vec<u8>,
}

impl Image {
    /// Creates an empty image with the given header fields.
    pub fn new(entry: u32, load_addr: u32, stack_top: u32) -> Self {
        Self {
            entry,
            load_addr,
            stack_top,
            payload: Vec::new(),
        }
    }

    /// Payload length in bytes, as stored in the header's `image_size`.
    pub fn image_size(&self) -> u32 {
        self.payload.len() as u32
    }

    /// Address one past the last payload byte.
    pub fn end_addr(&self) -> u64 {
        u64::from(self.load_addr) + u64::from(self.image_size())
    }

    /// Encodes the image as header + payload (little-endian).
    ///
    /// # Panics
    ///
    /// Panics when the payload exceeds [`MAX_IMAGE_PAYLOAD`] (4 MiB - 24); the assembler rejects
    /// oversized programs before this point.
    pub fn to_bytes(&self) -> Vec<u8> {
        let size = self.image_size();
        assert!(size <= MAX_IMAGE_PAYLOAD, "payload exceeds the .vbin format limit");
        let mut out = Vec::with_capacity(HEADER_SIZE as usize + self.payload.len());
        out.extend_from_slice(&IMAGE_MAGIC.to_le_bytes());
        out.extend_from_slice(&IMAGE_VERSION.to_le_bytes());
        out.extend_from_slice(&self.entry.to_le_bytes());
        out.extend_from_slice(&self.load_addr.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&self.stack_top.to_le_bytes());
        out.extend_from_slice(&self.payload);
        out
    }

    /// Decodes header + payload. Validates magic, version and the declared payload length.
    ///
    /// Loader policy (RAM bounds, class caps) belongs to the runner, not to the format.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ImageError> {
        if bytes.len() < HEADER_SIZE as usize {
            return Err(ImageError::TruncatedHeader);
        }
        let word = |offset: usize| -> u32 {
            u32::from_le_bytes([
                bytes[offset],
                bytes[offset + 1],
                bytes[offset + 2],
                bytes[offset + 3],
            ])
        };
        let magic = word(0);
        if magic != IMAGE_MAGIC {
            return Err(ImageError::BadMagic { found: magic });
        }
        let version = word(4);
        if version != IMAGE_VERSION {
            return Err(ImageError::BadVersion { found: version });
        }
        let entry = word(8);
        let load_addr = word(12);
        let image_size = word(16);
        let stack_top = word(20);
        if image_size > MAX_IMAGE_PAYLOAD {
            return Err(ImageError::PayloadTooLarge {
                declared: image_size,
            });
        }
        let actual = bytes.len() - HEADER_SIZE as usize;
        if u64::from(image_size) != actual as u64 {
            return Err(ImageError::PayloadLength {
                declared: image_size,
                actual,
            });
        }
        Ok(Self {
            entry,
            load_addr,
            stack_top,
            payload: bytes[HEADER_SIZE as usize..].to_vec(),
        })
    }

    /// One-line human description used by `vrun disasm` and diagnostics.
    pub fn describe(&self) -> String {
        format!(
            "entry={:#010x} load={:#010x} size={} stack_top={:#010x}",
            self.entry,
            self.load_addr,
            self.image_size(),
            self.stack_top
        )
    }
}
