use super::Env;
use janise::hooks::create_once;
use std::io::{Error, Write};

#[test]
fn a_failed_write_leaves_nothing_behind_and_an_existing_file_is_kept() {
    let env = Env::new();
    let file = env.at("JANISE_WARNING-0000000000000000.md");
    let failed = create_once(&file, |f| {
        f.write_all(b"part").and(Err(Error::other("full")))
    });
    assert!(failed.is_err() && !file.exists());
    create_once(&file, |f| f.write_all(b"whole")).unwrap();
    create_once(&file, |_| Err(Error::other("full"))).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), b"whole");
}
