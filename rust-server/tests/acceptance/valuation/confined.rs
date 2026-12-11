use super::{JANISE, Temp};
use janise::collect::{System, World};
use janise::valuation::Raw;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const GUEST: &str = include_str!("guest.rs");
const REPORT: &str = "inside=ok near=ok list=ok readlink=ok far=denied absolute=denied \
    through=denied stat=denied listout=denied parent=denied write=denied remove=denied ";

/// Compile the guest, which uses ordinary std filesystem calls, for WASI.
fn compile(dir: &Path) -> PathBuf {
    let (source, module) = (dir.join("guest.rs"), dir.join("guest.wasm"));
    std::fs::write(&source, GUEST).unwrap();
    let status = Command::new("rustc")
        .args(["--edition", "2024", "--target", "wasm32-wasip1"])
        .args(["-C", "opt-level=1", "-C", "strip=symbols", "-o"])
        .args([&module, &source])
        .status()
        .unwrap();
    assert!(status.success());
    module
}

#[test]
fn a_compiled_valuation_reads_only_beneath_the_root() {
    let temp = Temp::new();
    let (root, outside) = (temp.path().join("root"), temp.path().join("outside"));
    let item = root.join("item");
    std::fs::create_dir_all(item.join("sub")).unwrap();
    std::fs::create_dir(&outside).unwrap();
    std::fs::write(outside.join("secret"), "secret").unwrap();
    std::fs::write(item.join("inside"), "in").unwrap();
    std::fs::write(item.join("sub/deep"), "deep").unwrap();
    symlink("sub/deep", item.join("near")).unwrap();
    symlink("../../outside/secret", item.join("far")).unwrap();
    symlink(outside.join("secret"), item.join("absolute")).unwrap();
    symlink("../../outside", item.join("outside")).unwrap();
    let world = System {
        janise: JANISE.into(),
        backstop: Duration::from_secs(5),
    };
    let raw = world.valuate(&compile(temp.path()), &item, &root, 1_000_000_000);
    assert!(matches!(raw, Raw::Output(ref out) if out == REPORT.as_bytes()));
    assert_eq!(std::fs::read_dir(&item).unwrap().count(), 6);
    assert_eq!(std::fs::read_to_string(item.join("inside")).unwrap(), "in");
    assert_eq!(
        std::fs::read_to_string(outside.join("secret")).unwrap(),
        "secret"
    );
}
