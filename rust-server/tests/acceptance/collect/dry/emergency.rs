use super::{Env, Fake, dry, state, wasm};

#[test]
fn a_dry_run_reports_what_a_wake_up_would_delete_and_changes_nothing() {
    let env = Env::new();
    env.file("gone/data", 10);
    env.register("gone", &wasm::value("NONE", "0"), &[]);
    env.wake(&Fake::new(&env, 0), &env.config(1000, 750, 550));
    let database = rusqlite::Connection::open(env.paths.registry()).unwrap();
    let aged = "UPDATE registration SET idle_since = idle_since - 1728000";
    database.execute(aged, []).unwrap();
    for name in ["broken/data", "junk/data", "keep/data", "minor/data"] {
        env.file(name, 10);
    }
    let bin = janise::registry::bins(&database).unwrap().remove(0).path;
    std::fs::write(bin.join("left"), b"leftover").unwrap();
    env.register("keep", &wasm::infinite(), &[]);
    env.register("minor", &wasm::value("MINOR", "0"), &[]);
    env.register_failing("broken", &wasm::broken());
    let before = state(&env);
    let output = dry(&env, "1000TB", "999TB", "998TB");
    assert_eq!(state(&env), before);
    let root = env.root.display();
    for expected in [
        format!("would remove bin {} with 1 leftover entries", bin.display()),
        format!("would remove the registration of {root}/gone and its store"),
        format!("valuation.wasm: the valuation of {root}/broken failed"),
        format!("would warn {root}/broken: The valuation registered"),
        format!("would delete {root}/junk ("),
        format!("would delete {root}/minor ("),
        "under emergency pressure".to_string(),
        "expects MINOR permanent loss".to_string(),
        "no eligible candidates remain".to_string(),
    ] {
        assert!(
            output.contains(&expected),
            "{expected} missing from {output}"
        );
    }
    assert!(!output.contains(&format!("would delete {root}/keep")));
    assert!(!output.contains(&format!("would delete {root}/gone")));
    let minor = output.find(&format!("{root}/minor (")).unwrap();
    assert!(output.find(&format!("{root}/junk (")).unwrap() < minor);
}
