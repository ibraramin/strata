//! `vrun disk pack` — the VBFS image builder (`docs/specs/OS.md` §6).
//!
//! A VBFS image is 512-byte sectors:
//!
//! ```text
//! sector 0        superblock (16 B used): "VBFS" | version u32 = 1 | file_count u32 | reserved u32
//! sector 1..4     file table: 64 entries × 32 B
//! sector 5..      file data (each file starts at a sector boundary)
//! ```
//!
//! File entry (32 B): `name[16]` (NUL-padded, 1–15 bytes), `flags u32` (bit0 = executable),
//! `base_lba u32`, `byte_len u32`, `reserved u32`. Files are packed in byte order of their names,
//! so the image is a pure function of the directory's contents. A file whose first four bytes are
//! the `.vbin` magic (`VBIN`) is marked executable (bit0); the kernel still validates the image
//! header at spawn time, so the flag is informational in v1.
//!
//! Validation: at most 64 files, names 1–15 bytes with no `/` or NUL, regular files only, and the
//! total must stay within the kernel's VBFS limit of 2^20 sectors (`MAX_SECTORS`). The last sector is zero-padded.

use std::fs;
use std::path::Path;

const SECTOR: usize = 512;
const SUPERBLOCK_MAGIC: &[u8; 4] = b"VBFS";
const VERSION: u32 = 1;
const MAX_FILES: usize = 64;
const MAX_NAME: usize = 15;
const TABLE_SECTOR: usize = 1;
const DATA_SECTOR: usize = 5;
const ENTRY_BYTES: usize = 32;
const EXECUTABLE: u32 = 1;
const MAX_SECTORS: usize = 0x0010_0000; // mirrors the kernel's FS_MAX_SECTORS (fs.vl)
const VBIN_MAGIC: &[u8; 4] = b"VBIN";

/// What one pack wrote, for the CLI's summary line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PackReport {
    /// Number of files packed.
    pub files: u32,
    /// Total sectors in the image (superblock + table + data).
    pub sectors: u32,
}

struct Entry {
    name: String,
    bytes: Vec<u8>,
}

fn sector_count_for(len: usize) -> Result<usize, String> {
    // `(len + 511) / 512` without overflowing usize on a 32-bit host.
    let sectors = len.div_ceil(SECTOR);
    if u64::try_from(sectors).unwrap_or(u64::MAX) > u64::from(u32::MAX) {
        return Err(String::from("the image exceeds 2^32 sectors"));
    }
    Ok(sectors)
}

/// Pure layout: per-file starting sectors and the total sector count for
/// files of the given byte lengths, with the `MAX_SECTORS` cap check.
///
/// Data starts after the fixed superblock + table (`DATA_SECTOR`).
fn image_layout(lengths: &[usize]) -> Result<(Vec<usize>, usize), String> {
    let mut bases = Vec::with_capacity(lengths.len());
    let mut next_sector = DATA_SECTOR;
    for &len in lengths {
        bases.push(next_sector);
        next_sector += sector_count_for(len)?;
    }
    let total_sectors = next_sector;
    if total_sectors > MAX_SECTORS {
        return Err(format!(
            "the image exceeds {MAX_SECTORS} sectors (the kernel's VBFS limit)"
        ));
    }
    Ok((bases, total_sectors))
}

fn put_u32(image: &mut [u8], offset: usize, value: u32) {
    image[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn read_entries(directory: &Path) -> Result<Vec<Entry>, String> {
    let read = fs::read_dir(directory).map_err(|error| {
        format!("cannot read directory `{}`: {error}", directory.display())
    })?;
    let mut entries = Vec::new();
    for item in read {
        let item = item.map_err(|error| {
            format!("cannot read an entry of `{}`: {error}", directory.display())
        })?;
        let file_type = item.file_type().map_err(|error| {
            format!("cannot stat `{}`: {error}", item.path().display())
        })?;
        if !file_type.is_file() {
            return Err(format!(
                "`{}` is not a regular file (VBFS is a flat file store)",
                item.path().display()
            ));
        }
        let name = item
            .file_name()
            .to_str()
            .ok_or_else(|| format!("`{}` has a non-UTF-8 name", item.path().display()))?
            .to_string();
        let bytes = fs::read(item.path())
            .map_err(|error| format!("cannot read `{}`: {error}", item.path().display()))?;
        entries.push(Entry { name, bytes });
    }
    entries.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));
    Ok(entries)
}

fn validate(entries: &[Entry]) -> Result<(), String> {
    if entries.len() > MAX_FILES {
        return Err(format!(
            "{} files; VBFS holds at most {MAX_FILES}",
            entries.len()
        ));
    }
    for entry in entries {
        let name = entry.name.as_bytes();
        if name.is_empty() {
            return Err(String::from("a file name is empty"));
        }
        if name.len() > MAX_NAME {
            return Err(format!(
                "file name `{}` is {} bytes; VBFS names are at most {MAX_NAME} bytes",
                entry.name,
                name.len()
            ));
        }
        if name.contains(&b'/') {
            return Err(format!("file name `{}` contains `/`", entry.name));
        }
        if name.contains(&0) {
            return Err(format!("file name `{}` contains a NUL byte", entry.name));
        }
        if entry.name == "." || entry.name == ".." {
            return Err(format!("file name `{}` is reserved", entry.name));
        }
        if u64::try_from(entry.bytes.len()).unwrap_or(u64::MAX) > u64::from(u32::MAX) {
            return Err(format!(
                "file `{}` is {} bytes; a VBFS entry stores u32 byte_len",
                entry.name,
                entry.bytes.len()
            ));
        }
    }
    Ok(())
}

fn is_executable(bytes: &[u8]) -> bool {
    bytes.len() >= 4 && &bytes[0..4] == VBIN_MAGIC
}

/// Packs `directory` into a VBFS image and writes it to `output`.
pub fn pack(directory: &Path, output: &Path) -> Result<PackReport, String> {
    let entries = read_entries(directory)?;
    validate(&entries)?;

    // Assign each file its starting sector; data starts after the fixed superblock + table.
    let lengths: Vec<usize> = entries.iter().map(|entry| entry.bytes.len()).collect();
    let (bases, total_sectors) = image_layout(&lengths)?;
    let image_len = total_sectors
        .checked_mul(SECTOR)
        .ok_or_else(|| String::from("the image size overflows the host address space"))?;

    let mut image = vec![0u8; image_len];
    image[0..4].copy_from_slice(SUPERBLOCK_MAGIC);
    put_u32(&mut image, 4, VERSION);
    put_u32(&mut image, 8, u32::try_from(entries.len()).unwrap_or(u32::MAX));
    put_u32(&mut image, 12, 0); // reserved (OS §6)

    for (index, entry) in entries.iter().enumerate() {
        let record = TABLE_SECTOR * SECTOR + index * ENTRY_BYTES;
        image[record..record + entry.name.len()].copy_from_slice(entry.name.as_bytes());
        let flags = if is_executable(&entry.bytes) {
            EXECUTABLE
        } else {
            0
        };
        put_u32(&mut image, record + 16, flags);
        put_u32(&mut image, record + 20, bases[index] as u32);
        put_u32(&mut image, record + 24, entry.bytes.len() as u32);
        put_u32(&mut image, record + 28, 0); // reserved (OS §6)
        let start = bases[index] * SECTOR;
        image[start..start + entry.bytes.len()].copy_from_slice(&entry.bytes);
    }

    fs::write(output, &image)
        .map_err(|error| format!("cannot write `{}`: {error}", output.display()))?;
    Ok(PackReport {
        files: u32::try_from(entries.len()).unwrap_or(u32::MAX),
        sectors: u32::try_from(total_sectors).unwrap_or(u32::MAX),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_sorted_by_name_bytes() {
        let root = std::env::temp_dir().join(format!("vbfs-sort-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("b"), b"bee").unwrap();
        fs::write(root.join("a"), b"ay").unwrap();
        fs::write(root.join("C"), b"cee").unwrap();
        let entries = read_entries(&root).unwrap();
        let names: Vec<&str> = entries.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, ["C", "a", "b"], "byte order: uppercase sorts first");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn sector_count_rounds_up() {
        assert_eq!(sector_count_for(0).unwrap(), 0);
        assert_eq!(sector_count_for(1).unwrap(), 1);
        assert_eq!(sector_count_for(512).unwrap(), 1);
        assert_eq!(sector_count_for(513).unwrap(), 2);
    }

    #[test]
    fn image_layout_accepts_exactly_max_sectors() {
        // Fabricated lengths only: data sectors + DATA_SECTOR == MAX_SECTORS.
        let lengths = [(MAX_SECTORS - DATA_SECTOR) * SECTOR];
        let (bases, total) = image_layout(&lengths).unwrap();
        assert_eq!(bases, [DATA_SECTOR]);
        assert_eq!(total, MAX_SECTORS);
    }

    #[test]
    fn image_layout_rejects_over_max_sectors() {
        // One length of MAX_SECTORS*512, and a total of exactly MAX_SECTORS+1,
        // both exceed the cap (error string preserved from pack()).
        let expected =
            format!("the image exceeds {MAX_SECTORS} sectors (the kernel's VBFS limit)");
        assert_eq!(
            image_layout(&[MAX_SECTORS * SECTOR]).unwrap_err(),
            expected
        );
        assert_eq!(
            image_layout(&[(MAX_SECTORS - DATA_SECTOR + 1) * SECTOR]).unwrap_err(),
            expected
        );
    }
}
