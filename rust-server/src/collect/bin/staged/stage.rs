use super::remove;
use super::{Path, PathBuf, Receipt, fs, io, record, registry};

/// Record the valuation and exact restore path before attempting the rename.
pub fn move_with_receipt(
    bin: &Path,
    receipt: &Receipt,
    rename: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<PathBuf> {
    let dir = bin.join(format!("{:016x}", registry::store::random()));
    fs::create_dir(&dir)?;
    let payload = dir.join("item");
    if let Err(error) = receipt
        .write(&dir)
        .and_then(|()| fs::File::open(bin)?.sync_all())
        .and_then(|()| rename(&payload))
    {
        discard_receipt(&dir);
        return Err(error);
    }
    Ok(payload)
}

pub fn purge(payload: &Path) -> io::Result<()> {
    remove(payload)?;
    if let Some(dir) = payload.parent() {
        discard_receipt(dir);
    }
    Ok(())
}

fn discard_receipt(dir: &Path) {
    let _ = fs::remove_file(dir.join(record::NAME));
    let _ = fs::remove_dir(dir);
}
