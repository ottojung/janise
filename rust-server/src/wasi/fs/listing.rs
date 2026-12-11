use super::errno::from_io;
use super::filestat::filetype;
use super::mem::Ctx;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::DirEntryExt;

/// Encode dirents after `cookie`, in name order, truncated to `size` bytes.
pub fn listing(c: &mut Ctx, fd: i32, cookie: u64, size: usize) -> Result<Vec<u8>, i32> {
    let directory = c.data_mut().dir(fd)?;
    let mut entries: Vec<_> = std::fs::read_dir(directory)
        .map_err(from_io)?
        .flatten()
        .map(|e| (e.file_name(), e.ino(), e.file_type().map_or(0, filetype)))
        .collect();
    entries.sort();
    let mut bytes = Vec::new();
    for (index, (name, inode, kind)) in entries.iter().enumerate().skip(cookie as usize) {
        bytes.extend((index as u64 + 1).to_le_bytes());
        bytes.extend(inode.to_le_bytes());
        bytes.extend((name.len() as u32).to_le_bytes());
        bytes.extend([*kind, 0, 0, 0]);
        bytes.extend(name.as_bytes());
        if bytes.len() >= size {
            break;
        }
    }
    bytes.truncate(size);
    Ok(bytes)
}
