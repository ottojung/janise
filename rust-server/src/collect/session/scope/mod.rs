mod inspect;
use super::{Bins, Config, Item, Session, Valuation, World, encode, valuation};
pub use inspect::inspect_registered;
use std::path::Path;
use valuation::Target;

impl Session<'_> {
    /// A bad proposal has the normal UNKNOWN rating, but cannot bypass any boundary.
    pub(super) fn guard(&self, index: usize, value: Valuation) -> Valuation {
        let Valuation::Finite(finite) = &value else {
            return value;
        };
        let anchor = &self.items[index].path;
        let valid = match &finite.target {
            Target::Whole => true,
            Target::Invalid => false,
            Target::Below(relative) => self.inside(anchor, &anchor.join(relative)),
        };
        if valid {
            return value;
        }
        eprintln!(
            "janise: invalid subpath in valuation of {}; treating it as UNKNOWN",
            encode(anchor)
        );
        Valuation::unknown()
    }

    fn inside(&self, anchor: &Path, path: &Path) -> bool {
        let crosses = |boundary: &Path| {
            boundary != anchor
                && boundary.starts_with(anchor)
                && (path.starts_with(boundary) || boundary.starts_with(path))
        };
        path.starts_with(&self.config.root)
            && !self.items.iter().any(|i| crosses(&i.path))
            && !self.bins.paths().iter().any(|b| crosses(b))
            && !self
                .world
                .mounts(&self.config.root)
                .iter()
                .any(|m| crosses(&m.point))
            && !path
                .ancestors()
                .skip(1)
                .take_while(|p| p.starts_with(anchor))
                .any(|p| std::fs::symlink_metadata(p).is_ok_and(|meta| !meta.is_dir()))
    }
}
