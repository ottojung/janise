use super::Handle;
use super::errno::{BADF, SPIPE, from_io};
use super::mem::{Ctx, check, iovecs, read, size, write};
use std::io::{Read, Seek, SeekFrom, Write};

/// Write each iovec to stdout or stderr. Stdout stops growing once it
/// exceeds the output limit, which the caller turns into a trap.
pub fn fd_write(c: &mut Ctx, fd: i32, vectors: i32, count: i32) -> Result<u32, i32> {
    let mut total = 0;
    for (at, length) in iovecs(c, vectors, count)? {
        let bytes = read(c, at, length)?;
        let state = c.data_mut();
        let full = state.stdout.len() as u64 > state.output;
        match state.handle(fd)? {
            Handle::Stdout if full => break,
            Handle::Stdout => state.stdout.extend(&bytes),
            Handle::Stderr => std::io::stderr().write_all(&bytes).map_err(from_io)?,
            _ => return Err(BADF),
        }
        total += bytes.len() as u32;
    }
    Ok(total)
}

/// Read into the iovecs, which must lie in memory. The host buffer is at
/// most the size of the module's memory.
pub fn fd_read(c: &mut Ctx, fd: i32, vectors: i32, count: i32) -> Result<u32, i32> {
    let vectors = iovecs(c, vectors, count)?;
    for &(at, length) in &vectors {
        check(c, at, length)?;
    }
    let wanted = vectors
        .iter()
        .map(|v| v.1 as u32 as usize)
        .fold(0, usize::saturating_add);
    let mut buffer = vec![0; wanted.min(size(c)?)];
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
