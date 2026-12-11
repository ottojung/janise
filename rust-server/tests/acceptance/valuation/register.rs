use super::{Env, wasm};
use janise::registry;

#[test]
fn registration_fails_completely_when_its_valuation_fails() {
    let env = Env::new();
    env.register("d", &wasm::value("MINOR", "5"), &[]);
    let items = || registry::read(&env.paths.registry()).unwrap();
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
