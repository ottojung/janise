use super::Handle;
use super::errno::from_io;
use super::mem::Ctx;
use std::fs::{FileType, Metadata};
use std::os::unix::fs::{FileTypeExt, MetadataExt};

pub fn fd_stat(c: &mut Ctx, fd: i32) -> Result<[u8; 64], i32> {
    match c.data_mut().handle(fd)? {
        Handle::File(file) => file.metadata().map(|m| filestat(&m)).map_err(from_io),
        Handle::Dir(path) => std::fs::metadata(path)
            .map(|m| filestat(&m))
            .map_err(from_io),
        _ => Ok(std::array::from_fn(|i| if i == 16 { 2 } else { 0 })),
    }
}

pub fn filestat(meta: &Metadata) -> [u8; 64] {
    let nanos = |s: i64, n: i64| (s as i128 * 1_000_000_000 + n as i128).max(0) as u64;
    let words = [
        meta.dev(),
        meta.ino(),
        filetype(meta.file_type()).into(),
        meta.nlink(),
        meta.size(),
        nanos(meta.atime(), meta.atime_nsec()),
        nanos(meta.mtime(), meta.mtime_nsec()),
        nanos(meta.ctime(), meta.ctime_nsec()),
    ];
    let mut stat = [0; 64];
    for (index, word) in words.iter().enumerate() {
        stat[index * 8..index * 8 + 8].copy_from_slice(&word.to_le_bytes());
    }
    stat
}

pub fn filetype(kind: FileType) -> u8 {
    let kinds = [
        (kind.is_block_device(), 1),
        (kind.is_char_device(), 2),
        (kind.is_dir(), 3),
        (kind.is_file(), 4),
        (kind.is_socket(), 6),
        (kind.is_symlink(), 7),
    ];
    kinds.iter().find(|k| k.0).map_or(0, |k| k.1)
}
