use super::Env;
use janise::collect::{World, wake_up};
use janise::config::Config;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::process::Command;

impl Env {
    /// Create a file of `size` bytes under the root, with its parents.
    pub fn file(&self, relative: &str, size: usize) -> PathBuf {
        let path = self.at(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, vec![b'x'; size]).unwrap();
        path
    }

    /// An executable shell script outside the root. It is installed by a
    /// child process so no thread of this process holds it open for writing.
    pub fn script(&self, name: &str, body: &str) -> PathBuf {
        let (source, path) = (
            self.temp.path().join(format!("{name}.sh")),
            self.temp.path().join(name),
        );
        std::fs::write(&source, format!("#!/bin/sh\n{body}\n")).unwrap();
        let status = Command::new("install")
            .args(["-m", "755"])
            .arg(&source)
            .arg(&path)
            .status();
        assert!(status.unwrap().success());
        path
    }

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

    /// A path under the root whose name is raw bytes.
    pub fn raw(&self, name: &[u8]) -> PathBuf {
        self.root.join(OsStr::from_bytes(name))
    }

    pub fn wake(&self, world: &dyn World, config: &Config) {
        wake_up(world, config, &self.paths);
    }
}
