use super::{Env, Fake, wasm};
use std::path::{Path, PathBuf};

mod cli;
mod emergency;
mod estimate;
mod simulated;
use cli::{dry, run};
mod light;

/// The root, registry and stores: everything a dry run must leave alone.
fn state(env: &Env) -> Vec<(PathBuf, Vec<u8>)> {
    [snapshot(&env.root), snapshot(&env.paths.data)].concat()
}

/// Every entry under `path`, with each file's contents.
fn snapshot(path: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let meta = std::fs::symlink_metadata(path).unwrap();
    let mut entries = vec![];
    if meta.is_dir() {
        entries.push((path.to_path_buf(), b"directory".to_vec()));
        let mut children: Vec<PathBuf> = std::fs::read_dir(path)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        children.sort();
        children.iter().for_each(|c| entries.extend(snapshot(c)));
    } else {
        entries.push((path.to_path_buf(), std::fs::read(path).unwrap()));
    }
    entries
}
