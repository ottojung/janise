use std::process::Command;

#[test]
fn version_identifies_binary() {
    let output = Command::new(env!("CARGO_BIN_EXE_coexecutive"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        concat!("coexecutive ", env!("CARGO_PKG_VERSION"), "\n")
    );
}
