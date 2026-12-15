use super::{Candidate, Receipt, directory, move_in, relocate};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;

#[test]
fn an_ordinary_directory_with_a_failed_rename_keeps_its_inode_and_protected_child() {
    let temp = std::env::temp_dir().join(format!("janise-retained-{}", std::process::id()));
    let path = temp.join("ordinary");
    let bin = path.join("bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(path.join("discard"), b"yes").unwrap();
    let protected = path.join("keep");
    fs::write(&protected, b"no").unwrap();
    let saved = directory(&path).unwrap();
    let candidate = Candidate {
        path: path.clone(),
        mount: PathBuf::from("/"),
        directory: true,
        proposed: false,
        registration: None,
        pool: 0,
    };
    let receipt = Receipt {
        original: path.clone(),
        registration: None,
        value: crate::valuation::Valuation::unknown(),
    };
    assert!(move_in(&candidate, &bin, &receipt).is_err());
    let moved = relocate(
        &path,
        &saved,
        &bin,
        &HashSet::from([protected.clone()]),
        None,
        &receipt,
    )
    .unwrap();
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].original, path.join("discard"));
    assert_eq!(fs::read(&moved[0].payload).unwrap(), b"yes");
    assert!(path.is_dir() && protected.is_file() && bin.is_dir());
    assert!(!path.join("discard").exists());
}
