use super::entries::entries;
use super::mem::Ctx;
use std::os::unix::ffi::OsStrExt;

/// Encode dirents after `cookie`, in name order, truncated to `size` bytes.
pub fn listing(c: &mut Ctx, fd: i32, cookie: u64, size: usize) -> Result<Vec<u8>, i32> {
    let mut entries = entries(c.data_mut().dir(fd)?)?;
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
