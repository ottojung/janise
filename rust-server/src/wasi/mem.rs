use super::State;
use super::errno::FAULT;
use wasmi::{Caller, Extern, Memory};

pub type Ctx<'a> = Caller<'a, State>;

fn memory(ctx: &Ctx) -> Result<Memory, i32> {
    ctx.get_export("memory")
        .and_then(Extern::into_memory)
        .ok_or(FAULT)
}

fn range(at: i32, length: usize) -> Result<std::ops::Range<usize>, i32> {
    let start = at as u32 as usize;
    Ok(start..start.checked_add(length).ok_or(FAULT)?)
}

/// The size of the module's memory in bytes.
pub fn size(ctx: &Ctx) -> Result<usize, i32> {
    Ok(memory(ctx)?.data(ctx).len())
}

/// Fail unless `length` bytes at `at` lie in the module's memory.
pub fn check(ctx: &Ctx, at: i32, length: i32) -> Result<(), i32> {
    let end = range(at, length as u32 as usize)?.end;
    if end <= size(ctx)? {
        Ok(())
    } else {
        Err(FAULT)
    }
}

pub fn read(ctx: &Ctx, at: i32, length: i32) -> Result<Vec<u8>, i32> {
    let data = memory(ctx)?.data(ctx);
    let bytes = data.get(range(at, length as u32 as usize)?).ok_or(FAULT)?;
    Ok(bytes.to_vec())
}

pub fn write(ctx: &mut Ctx, at: i32, bytes: &[u8]) -> Result<(), i32> {
    let data = memory(ctx)?.data_mut(ctx);
    let target = data.get_mut(range(at, bytes.len())?).ok_or(FAULT)?;
    target.copy_from_slice(bytes);
    Ok(())
}

pub fn write_u32(ctx: &mut Ctx, at: i32, value: u32) -> Result<(), i32> {
    write(ctx, at, &value.to_le_bytes())
}

pub fn write_u64(ctx: &mut Ctx, at: i32, value: u64) -> Result<(), i32> {
    write(ctx, at, &value.to_le_bytes())
}

/// Read `count` iovecs as (pointer, length) pairs.
pub fn iovecs(ctx: &Ctx, at: i32, count: i32) -> Result<Vec<(i32, i32)>, i32> {
    let raw = read(ctx, at, count.checked_mul(8).ok_or(FAULT)?)?;
    let word = |b: &[u8]| i32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    Ok(raw
        .chunks_exact(8)
        .map(|c| (word(&c[..4]), word(&c[4..])))
        .collect())
}
