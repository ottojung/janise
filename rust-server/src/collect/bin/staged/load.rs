use super::{Entry, Path, Receipt, World, identity};

/// Load an entry just moved into an already verified bin.
pub fn lookup(payload: &Path, pool: u64, world: &dyn World) -> Option<Entry> {
    let parent = payload.parent()?;
    let payload_identity = identity(payload).ok()?;
    let bin_identity = identity(parent.parent()?).ok()?;
    let receipt = Receipt::read(parent)?;
    let bytes = world.bin_bytes(payload);
    Some(Entry {
        payload: payload.into(),
        pool,
        receipt,
        bytes,
        blocked: false,
        identity: payload_identity,
        bin_identity,
    })
}
