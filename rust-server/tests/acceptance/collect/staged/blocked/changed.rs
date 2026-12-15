use super::Fake;
use janise::{
    collect::{Mount, World},
    config::Config,
    valuation::Raw,
};
use std::{cell::Cell, fs, path::Path};

pub(super) struct Changed<'a> {
    pub(super) fake: Fake,
    pub(super) target: &'a Path,
    pub(super) changed: Cell<bool>,
}
impl World for Changed<'_> {
    fn available(&self, path: &Path) -> std::io::Result<u64> {
        self.fake.available(path)
    }
    fn mounts(&self, path: &Path) -> Vec<Mount> {
        self.fake.mounts(path)
    }
    fn atime(&self, path: &Path) -> i128 {
        self.fake.atime(path)
    }
    fn size(&self, path: &Path) -> u64 {
        self.fake.size(path)
    }
    fn valuate(&self, module: &Path, path: &Path, config: &Config) -> Raw {
        self.fake.valuate(module, path, config)
    }
    fn bin_bytes(&self, path: &Path) -> u64 {
        if path == self.target && !self.changed.replace(true) {
            fs::rename(path, path.with_file_name("old-item")).unwrap();
            fs::write(path, b"replacement").unwrap();
        }
        self.fake.bin_bytes(path)
    }
}
