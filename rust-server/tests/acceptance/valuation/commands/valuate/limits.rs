use super::{Env, query, wasm};

#[test]
fn limits_are_used_and_help_replaces_the_worker_interface() {
    let env = Env::new();
    let p = env.at("d");
    let path = p.to_str().unwrap();
    let module = env.register("d", &wasm::value("NONE", "0"), &[]);
    let help = env.janise(&["valuate", "--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("--memory"));
    for args in [
        vec!["valuate", path, "--instructions", "1"],
        vec![
            "_valuate",
            module.to_str().unwrap(),
            path,
            "/",
            "1",
            "1",
            "1",
            "{}",
        ],
        vec!["valuate", path, "--memory", "1B"],
        vec!["valuate", path, "--path", path],
        vec!["valuate", path, "--instructions", "0"],
        vec![
            "valuate",
            module.to_str().unwrap(),
            path,
            "/",
            "1",
            "1",
            "1",
            "{}",
        ],
    ] {
        assert!(!env.janise(&args).status.success(), "{args:?}");
    }
    let value = query(&env, &[path, "--memory", "64000000"]);
    assert_eq!(value["permanent_loss"], "NONE");
}
