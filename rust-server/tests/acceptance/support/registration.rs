use super::Env;
use janise::registry;
use std::path::PathBuf;

impl Env {
    /// Register `relative` with a valuation module and extra CLI options.
    pub fn register(&self, relative: &str, module: &[u8], extra: &[&str]) -> PathBuf {
        let original = self.temp.path().join(relative.replace('/', "_") + ".wasm");
        std::fs::write(&original, module).unwrap();
        let path = self.at(relative);
        let (path, module) = (path.to_str().unwrap(), original.to_str().unwrap());
        let args = [&["register", "--path", path, "--valuation", module], extra].concat();
        let output = self.janise(&args);
        assert!(output.status.success(), "{output:?}");
        original
    }

    /// Register `relative` with a working module, then replace its stored
    /// copy with `module`, as when a valuation starts failing after registration.
    pub fn register_failing(&self, relative: &str, module: &[u8]) -> PathBuf {
        let original = self.register(relative, &super::wasm::value("NONE", "0"), &[]);
        let items = registry::read(&self.paths.registry()).unwrap();
        let item = items.iter().find(|i| i.path == self.at(relative)).unwrap();
        std::fs::write(item.valuation_module(), module).unwrap();
        original
    }
}
