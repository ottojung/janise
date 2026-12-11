use super::assess::{BinState, assess};
use super::{Bins, Dry, Mount, registry};
use std::path::Path;

/// At every real wake-up, delete previously recorded bins and, once a bin
/// is confirmed absent, its record. A bin whose ownership cannot be
/// established, or whose cleanup fails, keeps its record for the next
/// wake-up and its contents are left alone. A dry run only reports.
pub fn recover(bins: &mut Bins, registry_path: &Path, mounts: &[Mount], dry: Option<&Dry>) {
    let recorded: Vec<_> = bins.recorded.iter().map(|(p, i)| (p.clone(), *i)).collect();
    let mut recorded = recorded;
    recorded.sort();
    for (path, identity) in recorded {
        match assess(&path, identity, mounts) {
            BinState::Absent => absent(bins, registry_path, &path, dry),
            BinState::Owned => owned(bins, registry_path, &path, dry),
            BinState::Unverified if dry.is_none() => {
                eprintln!(
                    "janise: keeping bin {}: ownership not established",
                    path.display()
                );
            }
            BinState::Unverified => {}
        }
    }
}

fn absent(bins: &mut Bins, registry_path: &Path, path: &Path, dry: Option<&Dry>) {
    match dry {
        Some(dry) => dry.would(format!("forget the missing bin {}", path.display())),
        None => forget(bins, registry_path, path),
    }
}

fn owned(bins: &mut Bins, registry_path: &Path, path: &Path, dry: Option<&Dry>) {
    let count = std::fs::read_dir(path).map_or(0, |e| e.count());
    match dry {
        Some(dry) => dry.would(format!(
            "remove bin {} with {count} leftover entries",
            path.display()
        )),
        None => match super::remove::remove(path) {
            Ok(()) => forget(bins, registry_path, path),
            Err(e) => eprintln!("janise: cannot clean bin {}: {e}", path.display()),
        },
    }
}

fn forget(bins: &mut Bins, registry_path: &Path, path: &Path) {
    match registry::forget_bin(registry_path, path) {
        Ok(()) => drop(bins.recorded.remove(path)),
        Err(e) => eprintln!("janise: {e}"),
    }
}
