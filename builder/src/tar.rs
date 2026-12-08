//! Minimal POSIX ustar writer/reader.
//!
//! The writer is deterministic on purpose: entries are sorted by path and every
//! header uses mode 0644 and uid/gid 0; the caller supplies one mtime for the
//! whole archive (the HEAD commit time, or "now" for a dirty worktree).

use std::fmt::Write as _;

pub struct Entry {
    pub path: String,
    pub data: Vec<u8>,
}

/// Serialise entries into a tar archive (sorted by path, fixed metadata).
pub fn write(entries: &mut [Entry], mtime: u64) -> Result<Vec<u8>, String> {
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    let mut out = Vec::new();
    for entry in entries {
        out.extend(header(&entry.path, entry.data.len(), mtime)?);
        out.extend_from_slice(&entry.data);
        let padding = (512 - entry.data.len() % 512) % 512;
        out.extend(std::iter::repeat_n(0, padding));
    }
    out.extend([0u8; 1024]);
    Ok(out)
}

/// Parse a tar archive into its file entries.
pub fn read(bytes: &[u8]) -> Result<Vec<Entry>, String> {
    let mut entries = Vec::new();
    let mut offset = 0;
    while offset + 512 <= bytes.len() {
        let block = &bytes[offset..offset + 512];
        if block.iter().all(|byte| *byte == 0) {
            break;
        }
        let path = field(block, 0, 100)?;
        let size = octal(&block[124..136])? as usize;
        offset += 512;
        if offset + size > bytes.len() {
            return Err(format!("tar entry `{path}` runs past the archive"));
        }
        entries.push(Entry {
            path,
            data: bytes[offset..offset + size].to_vec(),
        });
        offset += size.div_ceil(512) * 512;
    }
    Ok(entries)
}

fn header(path: &str, size: usize, mtime: u64) -> Result<[u8; 512], String> {
    if path.len() > 100 {
        return Err(format!("tar entry path is too long: {path}"));
    }
    if size > 0o77777777777 {
        return Err(format!("tar entry is too large: {path}"));
    }
    let mut header = [0u8; 512];
    header[..path.len()].copy_from_slice(path.as_bytes());
    octal_field(&mut header[100..108], 0o644);
    octal_field(&mut header[108..116], 0);
    octal_field(&mut header[116..124], 0);
    octal_field(&mut header[124..136], size as u64);
    octal_field(&mut header[136..148], mtime);
    header[148..156].fill(b' ');
    header[156] = b'0'; // regular file
    header[257..263].copy_from_slice(b"ustar\0");
    header[263..265].copy_from_slice(b"00");

    let checksum: u32 = header.iter().map(|byte| u32::from(*byte)).sum();
    let mut text = String::new();
    write!(text, "{checksum:06o}").expect("checksum fits");
    header[148..154].copy_from_slice(text.as_bytes());
    header[154] = 0;
    header[155] = b' ';
    Ok(header)
}

fn octal_field(field: &mut [u8], value: u64) {
    let digits = field.len() - 1;
    let text = format!("{value:0digits$o}");
    field[..digits].copy_from_slice(text.as_bytes());
    field[digits] = 0;
}

fn octal(field: &[u8]) -> Result<u64, String> {
    let text = field
        .iter()
        .take_while(|byte| **byte != 0)
        .map(|byte| *byte as char)
        .collect::<String>();
    let text = text.trim();
    if text.is_empty() {
        return Ok(0);
    }
    u64::from_str_radix(text, 8).map_err(|error| format!("invalid tar size `{text}`: {error}"))
}

fn field(block: &[u8], start: usize, len: usize) -> Result<String, String> {
    let bytes = &block[start..start + len];
    let end = bytes.iter().position(|byte| *byte == 0).unwrap_or(len);
    String::from_utf8(bytes[..end].to_vec()).map_err(|error| format!("invalid tar path: {error}"))
}
