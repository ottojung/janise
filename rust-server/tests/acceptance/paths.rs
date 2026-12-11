//! Paths that are not valid UTF-8 survive the registry and the agent exactly.

use super::support::{Env, JANISE, wasm};
use janise::registry::{self, decode, encode};
use std::ffi::OsStr;
use std::process::Command;

#[test]
fn registry_and_listing_keep_distinct_raw_bytes() {
    let env = Env::new();
    let module = env.temp.path().join("m.wasm");
    std::fs::write(&module, wasm::value("NONE", "0")).unwrap();
    let names: [&[u8]; 3] = [b"b\xFF%25\xC3\xA9", b"b\xFE", b"b%FF"];
    for name in names {
        let status = Command::new(JANISE)
            .args([OsStr::new("register"), OsStr::new("--path")])
            .arg(env.raw(name))
            .args([OsStr::new("--valuation"), module.as_os_str()])
            .env("XDG_DATA_HOME", env.temp.path().join("data"))
            .env("XDG_CONFIG_HOME", env.temp.path().join("config"))
            .status();
        assert!(status.unwrap().success());
    }
    let items = registry::read(&env.paths.registry()).unwrap();
    let stored: Vec<_> = items.iter().map(|i| i.path.clone()).collect();
    let mut expected: Vec<_> = names.iter().map(|n| env.raw(n)).collect();
    expected.sort();
    assert_eq!(stored, expected);
    assert!(
        items
            .iter()
            .all(|i| decode(&encode(&i.store)).unwrap() == i.store)
    );
    let listing = String::from_utf8(env.janise(&["list"]).stdout).unwrap();
    for encoded in ["b%FF%2525é\n", "b%FE\n", "b%25FF\n"] {
        assert!(listing.contains(encoded), "{listing}");
    }
    assert!(decode("b%F").is_err() && decode("b%GG").is_err());
}
