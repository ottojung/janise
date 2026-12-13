use janise::config::parse;
use std::process::Command;
use std::time::Duration;

#[test]
fn version_identifies_binary() {
    let output = Command::new(env!("CARGO_BIN_EXE_janise"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        concat!("janise ", env!("CARGO_PKG_VERSION"), "\n")
    );
}

#[test]
fn documented_example_configurations_parse() {
    for doc in ["design.md", "operating.md"] {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/").to_string() + doc;
        let text = std::fs::read_to_string(path).unwrap();
        let example = text.split("```json\n").nth(1).unwrap().split("```").next();
        let config = parse(example.unwrap()).unwrap();
        let unset = example
            .unwrap()
            .replace("\"notification_script\"", "\"unknown\"");
        let unset = parse(&unset).unwrap_err();
        assert_eq!(unset, "notification_script is missing");
        assert_eq!(config.wake_up_interval, Duration::from_secs(300));
        assert_eq!(config.invocation_timeout, Duration::from_secs(60));
        assert_eq!(config.space_limit_light, 70_000_000_000);
        assert_eq!(config.space_limit_emergency, 10_000_000_000);
        let equal = example.unwrap().replace("70GB", "10GB");
        assert_eq!(
            parse(&equal).err().as_deref(),
            Some("space limits must satisfy emergency < light")
        );
        assert_eq!(config.valuation_memory_limit, 32_000_000);
        assert_eq!(config.output_limit, 8_000_000);
        assert_eq!(config.deleted_path_retention, Duration::from_secs(864_000));
    }
}
