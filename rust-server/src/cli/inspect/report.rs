use super::{hooks, registry};
use registry::{encode, history::Event};
use std::path::Path;

pub(super) fn report(event: &Event, path: &Path) {
    let relative = path.strip_prefix(&event.original).unwrap();
    let staged = hooks::utc(event.staged_at);
    let target = if relative.as_os_str().is_empty() {
        event.payload.clone()
    } else {
        event.payload.join(relative)
    };
    if event.purged {
        let end = hooks::utc(event.ended_at.unwrap());
        println!(
            "{}: permanently purged at {end}; staged at {staged}",
            encode(&event.original)
        );
    } else if event.ended_at.is_some() {
        println!(
            "{}: bin payload missing (restored or otherwise removed; purge unconfirmed); staged at {staged}",
            encode(&event.original)
        );
    } else if event.available && exists_beneath(&event.payload, relative) {
        println!(
            "{}: in bin at {}; staged at {staged}{}",
            encode(path),
            encode(&target),
            if event.blocked { "; purge blocked" } else { "" }
        );
    } else {
        println!(
            "{}: recorded bin location {} unavailable; staged at {staged}",
            encode(path),
            encode(&target)
        );
    }
}

fn exists_beneath(base: &Path, relative: &Path) -> bool {
    let mut target = base.to_path_buf();
    for part in relative.components() {
        if !std::fs::symlink_metadata(&target).is_ok_and(|m| m.is_dir()) {
            return false;
        }
        target.push(part);
    }
    std::fs::symlink_metadata(target).is_ok()
}
