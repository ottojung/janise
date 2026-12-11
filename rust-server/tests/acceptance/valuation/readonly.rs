use super::{JANISE, Temp};
use janise::collect::{System, World};
use janise::valuation::Raw;
use std::time::Duration;

const VANDAL: &str = include_str!("vandal.wat");

#[test]
fn a_valuation_cannot_modify_the_filesystem() {
    let temp = Temp::new();
    let root = temp.path().join("root");
    std::fs::create_dir_all(root.join("subdir")).unwrap();
    std::fs::write(root.join("victim"), "keep").unwrap();
    let before = std::fs::metadata(root.join("victim"))
        .unwrap()
        .modified()
        .unwrap();
    let module = temp.path().join("vandal.wasm");
    std::fs::write(&module, wat::parse_str(VANDAL).unwrap()).unwrap();
    let world = System {
        janise: JANISE.into(),
        backstop: Duration::from_secs(5),
    };
    let raw = world.valuate(&module, &root.join("victim"), &root, 1_000_000);
    assert!(matches!(raw, Raw::Output(ref out) if out == b"done"));
    let mut names: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    names.sort();
    assert_eq!(names, ["subdir", "victim"]);
    assert_eq!(
        std::fs::read_to_string(root.join("victim")).unwrap(),
        "keep"
    );
    let after = std::fs::metadata(root.join("victim"))
        .unwrap()
        .modified()
        .unwrap();
    assert_eq!(before, after);
}
