mod explore;
mod nearest;

use super::Item;
use explore::{Scope, explore};
use std::collections::HashSet;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// A maximal subtree that contains no more specific registration.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub path: PathBuf,
    pub directory: bool,
    /// The nearest registration governing this candidate.
    pub registration: Option<usize>,
}

/// Find candidates under root, staying on its filesystem and outside the bin.
pub fn discover(
    root: &Path,
    bin: &Path,
    items: &[Item],
    skip: &HashSet<PathBuf>,
) -> Vec<Candidate> {
    let mut found = Vec::new();
    match std::fs::metadata(root) {
        Ok(meta) => explore(
            &Scope {
                device: meta.dev(),
                bin,
                items,
                skip,
            },
            root,
            &mut found,
        ),
        Err(e) => eprintln!("janise: cannot inspect root {}: {e}", root.display()),
    }
    found
}
