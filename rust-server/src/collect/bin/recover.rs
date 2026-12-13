use super::assess::{BinState, assess};
use super::{Bins, Dry, Mount, registry};

/// Forget missing placements and reuse known mount-root and sibling bins.
/// The pressure loop, not wake-up recovery, governs removal of contents.
pub fn recover(
    bins: &mut Bins,
    registry_path: &std::path::Path,
    mounts: &[Mount],
    dry: Option<&Dry>,
    cleanup: bool,
) {
    let mut recorded: Vec<_> = bins.recorded.iter().map(|(p, i)| (p.clone(), *i)).collect();
    recorded.sort();
    for (path, identity) in recorded {
        match assess(&path, identity, mounts) {
            BinState::Absent if cleanup => match dry {
                Some(dry) => dry.would(format!("forget the missing bin {}", path.display())),
                None => match registry::forget_bin(registry_path, &path) {
                    Ok(()) => drop(bins.recorded.remove(&path)),
                    Err(e) => eprintln!("janise: {e}"),
                },
            },
            BinState::Owned => {
                let Some(parent) = path.parent() else {
                    continue;
                };
                if mounts.iter().any(|m| m.point == parent && !m.read_only) {
                    bins.mounts.entry(parent.into()).or_insert(path);
                } else {
                    bins.parents.entry(parent.into()).or_insert(path);
                }
            }
            _ => {}
        }
    }
}
