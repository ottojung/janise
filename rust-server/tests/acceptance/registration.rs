use super::support::{Env, Fake, wasm};
use janise::registry::{self, Item};

fn items(env: &Env) -> Vec<Item> {
    registry::load(&env.paths.registry()).unwrap()
}

#[test]
fn registered_scripts_run_from_private_store_copies() {
    let env = Env::new();
    env.file("d/data", 10);
    let log = env.temp.path().join("ran.log");
    let script = env.script("notify", &format!("echo \"$0\" >> '{}'", log.display()));
    let options = [
        "--notification-script",
        script.to_str().unwrap(),
        "--metadata",
        "owner",
    ];
    let module = env.register("d", &wasm::value("NONE", "0"), &options);
    let item = items(&env).remove(0);
    assert!(item.store.starts_with(env.paths.store()));
    let listing = String::from_utf8(env.janise(&["list"]).stdout).unwrap();
    assert!(listing.contains(&format!("{}\n", env.at("d").display())));
    assert!(listing.contains("metadata: owner"));
    env.wake(&Fake::new(&env, 0), &env.config(3000, 2000, 1000));
    assert!(!env.at("d").exists());
    let ran = std::fs::read_to_string(&log).unwrap();
    assert_eq!(ran.trim(), item.notify_script().unwrap().to_str().unwrap());
    assert!(module.exists() && script.exists());
}

#[test]
fn registering_again_replaces_and_unregistering_removes_the_store() {
    let env = Env::new();
    env.register("d", &wasm::value("NONE", "0"), &[]);
    let first = items(&env).remove(0).store;
    env.register("d", &wasm::infinite(), &[]);
    let current = items(&env);
    assert_eq!(current.len(), 1);
    assert!(!first.exists() && current[0].valuation_module().exists());
    let path = env.at("d");
    let unregister = ["unregister", "--path", path.to_str().unwrap()];
    assert!(env.janise(&unregister).status.success());
    assert!(items(&env).is_empty() && !current[0].store.exists());
    assert!(!env.janise(&unregister).status.success());
}
