mod credit;
pub(super) mod history;
mod load;
mod record;
mod scan;
mod stage;

use super::assess::{BinState, assess};
use super::mount_id;
use super::remove::remove;
use super::{Bins, Mount, Path, PathBuf, World, registry};
use super::{Valuation, valuation};
use std::{fs, io, os::unix::fs::MetadataExt};

pub use load::lookup;
pub use record::Receipt;

pub use stage::move_with_receipt;

pub struct Entry {
    pub payload: PathBuf,
    pub pool: u64,
    pub receipt: Receipt,
    pub bytes: u64,
    pub blocked: bool,
    identity: (u64, u64),
    bin_identity: (u64, u64),
}

impl Entry {
    pub fn purge(&self, mounts: &[Mount], registry_path: &Path) -> io::Result<()> {
        let dir = self
            .payload
            .parent()
            .ok_or_else(|| io::Error::other("bin entry has no parent"))?;
        let same = identity(&self.payload).ok() == Some(self.identity)
            && dir.parent().and_then(|bin| identity(bin).ok()) == Some(self.bin_identity);
        if !same || mounts.iter().any(|m| m.point.starts_with(dir)) {
            return Err(io::Error::other(
                "bin entry changed or intersects another mount",
            ));
        }
        history::purge(&self.payload, registry_path)
    }
}

fn identity(path: &Path) -> io::Result<(u64, u64)> {
    let info = fs::symlink_metadata(path)?;
    Ok((info.dev(), info.ino()))
}
