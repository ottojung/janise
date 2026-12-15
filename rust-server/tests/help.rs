use std::process::Command;

fn help(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_janise"))
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn help_screens_share_the_complete_valuation_usage() {
    let detailed = help(&["valuate", "--help"]);
    let main = help(&["--help"]);
    let usage = detailed
        .split("\n\n")
        .next()
        .unwrap()
        .strip_prefix("Usage:\n")
        .unwrap();
    assert!(main.contains(usage));
    for option in [
        "--path",
        "--module",
        "--instructions",
        "--memory",
        "--root",
        "--output",
        "--target-free",
        "--timeout-ms",
        "--raw",
        "--help",
    ] {
        assert!(usage.contains(option), "{option} missing from usage");
        assert!(
            detailed
                .split("\n\n")
                .skip(1)
                .any(|part| part.contains(option))
        );
    }
    assert!(usage.contains("(PATH | --path PATH)"));
    assert!(usage.contains("[--module MODULE [--raw]]"));
    assert!(main.contains("[--daemon | --interactive]"));
    assert_eq!(help(&["valuate", "-h"]), detailed);
}
