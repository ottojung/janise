use super::errno::INVAL;
use super::mem::{Ctx, write, write_u32};
use std::hash::{BuildHasher, RandomState};

pub fn args_get(c: &mut Ctx, argv: i32, buf: i32) -> Result<(), i32> {
    let mut offset = buf;
    for (index, arg) in c.data().args.clone().iter().enumerate() {
        write_u32(c, argv + 4 * index as i32, offset as u32)?;
        write(c, offset, &[arg.as_slice(), &[0]].concat())?;
        offset += arg.len() as i32 + 1;
    }
    Ok(())
}

pub fn clock(c: &Ctx, id: i32) -> Result<u64, i32> {
    let since_epoch = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    match id {
        0 => Ok(since_epoch.as_nanos() as u64),
        1..=3 => Ok(c.data().start.elapsed().as_nanos() as u64),
        _ => Err(INVAL),
    }
}

pub fn random(length: i32) -> Vec<u8> {
    let state = RandomState::new();
    (0..length).map(|i| state.hash_one(i) as u8).collect()
}
