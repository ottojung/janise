mod mount_id;
pub use mount_id::mount_id;

use super::Mount;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

pub enum BinState {
    Absent,
    Owned,
    Unverified,
}

pub fn assess(path: &Path, identity: Option<(u64, u64)>, mounts: &[Mount]) -> BinState {
    let meta = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let parent = path
                .ancestors()
                .skip(1)
                .find_map(|p| std::fs::metadata(p).ok());
            return if identity.is_none()
                || parent.is_some_and(|m| identity.is_some_and(|id| m.dev() == id.0))
            {
                BinState::Absent
            } else {
                BinState::Unverified
            };
        }
        Err(_) => return BinState::Unverified,
    };
    let mounted = mounts.iter().any(|m| m.point.starts_with(path));
    let owned = identity == Some((meta.dev(), meta.ino()))
        && meta.is_dir()
        && !meta.file_type().is_symlink()
        && !mounted;
    match owned {
        true => BinState::Owned,
        false => BinState::Unverified,
    }
}
