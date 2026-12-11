use super::{Env, wasm};
use janise::registry;

#[test]
fn registration_fails_completely_when_its_valuation_fails() {
    let env = Env::new();
    env.register("d", &wasm::value("MINOR", "5"), &[]);
    let items = || registry::load(&env.paths.registry()).unwrap();
    let before = items();
    let broken = env.temp.path().join("broken.wasm");
    std::fs::write(&broken, wasm::broken()).unwrap();
    for path in [env.at("d"), env.at("missing")] {
        let (path, module) = (path.to_str().unwrap(), broken.to_str().unwrap());
        let output = env.janise(&["register", "--path", path, "--valuation", module]);
        let error = String::from_utf8(output.stderr).unwrap();
        assert!(
            !output.status.success() && error.contains("valuation of"),
            "{error}"
        );
    }
    assert_eq!(items(), before);
    assert_eq!(std::fs::read_dir(env.paths.store()).unwrap().count(), 1);
    assert!(broken.exists() && before[0].valuation_module().exists());
}

#[test]
fn a_committed_replacement_keeps_its_store_whatever_happens_to_the_old_one() {
    let env = Env::new();
    let module = env.register("d", &wasm::value("MINOR", "5"), &[]);
    let current = || registry::load(&env.paths.registry()).unwrap().remove(0);
    let (path, module) = (env.at("d"), module.to_str().unwrap().to_owned());
    let path = path.to_str().unwrap().to_owned();
    for broken_old_store in [true, false] {
        let old = current();
        std::fs::remove_dir_all(&old.store).unwrap();
        if broken_old_store {
            std::fs::write(&old.store, "not a store").unwrap();
        }
        let output = env.janise(&["register", "--path", &path, "--valuation", &module]);
        assert!(output.status.success(), "{output:?}");
        let error = String::from_utf8(output.stderr).unwrap();
        assert_eq!(error.contains("cannot remove store"), broken_old_store);
        assert!(current().store != old.store && current().valuation_module().exists());
    }
}
