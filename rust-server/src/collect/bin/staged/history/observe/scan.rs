use super::{
    BinState, Bins, Event, HashMap, HashSet, Mount, Path, PathBuf, assess, fs, mount_id,
    receipt_event,
};

pub fn scan(bins: &Bins, mounts: &[Mount]) -> (HashSet<PathBuf>, HashMap<PathBuf, Event>) {
    let mut verified = HashSet::new();
    let mut found = HashMap::new();
    for (bin, id) in &bins.recorded {
        match assess(bin, *id, mounts) {
            BinState::Absent => {
                verified.insert(bin.clone());
            }
            BinState::Owned => {
                if let Ok(entries) = fs::read_dir(bin) {
                    verified.insert(bin.clone());
                    for dir in entries.flatten() {
                        if let Some(event) = entry(bin, &dir.path()) {
                            found.insert(event.payload.clone(), event);
                        }
                    }
                }
            }
            BinState::Unverified => {}
        }
    }
    (verified, found)
}

fn entry(bin: &Path, dir: &Path) -> Option<Event> {
    let payload = dir.join("item");
    let mount = mount_id(bin).ok()?;
    if !fs::symlink_metadata(dir).ok()?.is_dir()
        || mount_id(dir).ok()? != mount
        || mount_id(&payload).ok()? != mount
    {
        return None;
    }
    receipt_event(&payload)
}
