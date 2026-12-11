use super::Handle;
use super::errno::{BADF, SPIPE, from_io};
use super::mem::{Ctx, iovecs, read, write};
use std::io::{Read, Seek, SeekFrom, Write};

pub fn fd_write(c: &mut Ctx, fd: i32, vectors: i32, count: i32) -> Result<u32, i32> {
    let mut bytes = Vec::new();
    for (at, length) in iovecs(c, vectors, count)? {
        bytes.extend(read(c, at, length)?);
    }
    match c.data_mut().handle(fd)? {
        Handle::Stdout => c.data_mut().stdout.extend(&bytes),
        Handle::Stderr => std::io::stderr().write_all(&bytes).map_err(from_io)?,
        _ => return Err(BADF),
    }
    Ok(bytes.len() as u32)
}

pub fn fd_read(c: &mut Ctx, fd: i32, vectors: i32, count: i32) -> Result<u32, i32> {
    let vectors = iovecs(c, vectors, count)?;
    let mut buffer = vec![0; vectors.iter().map(|v| v.1 as u32 as usize).sum()];
    let Handle::File(file) = c.data_mut().handle(fd)? else {
        return Err(BADF);
    };
    let total = file.read(&mut buffer).map_err(from_io)?;
    let mut done = 0;
    for (at, length) in vectors {
        let end = total.min(done + length as u32 as usize);
        write(c, at, &buffer[done..end])?;
        done = end;
    }
    Ok(total as u32)
}

pub fn seek(c: &mut Ctx, fd: i32, from: SeekFrom) -> Result<u64, i32> {
    match c.data_mut().handle(fd)? {
        Handle::File(file) => file.seek(from).map_err(from_io),
        _ => Err(SPIPE),
    }
}
