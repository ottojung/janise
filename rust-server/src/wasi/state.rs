use super::errno::{BADF, NOTDIR};
use std::fs::File;
use std::path::PathBuf;
use std::time::Instant;

/// An open WASI descriptor. Files are only ever opened for reading.
pub enum Handle {
    Stdout,
    Stderr,
    Dir(PathBuf),
    File(File),
}

pub struct State {
    pub args: Vec<Vec<u8>>,
    pub root: PathBuf,
    pub fds: Vec<Option<Handle>>,
    pub stdout: Vec<u8>,
    pub start: Instant,
}

impl State {
    /// Stdin is closed; descriptor 3 is the root, preopened read-only.
    pub fn new(args: Vec<Vec<u8>>, root: PathBuf) -> State {
        let fds = vec![
            None,
            Some(Handle::Stdout),
            Some(Handle::Stderr),
            Some(Handle::Dir(root.clone())),
        ];
        let start = Instant::now();
        State {
            args,
            root,
            fds,
            stdout: Vec::new(),
            start,
        }
    }
    pub fn handle(&mut self, fd: i32) -> Result<&mut Handle, i32> {
        let slot = usize::try_from(fd).ok().and_then(|fd| self.fds.get_mut(fd));
        slot.and_then(Option::as_mut).ok_or(BADF)
    }
    pub fn dir(&mut self, fd: i32) -> Result<PathBuf, i32> {
        match self.handle(fd)? {
            Handle::Dir(path) => Ok(path.clone()),
            _ => Err(NOTDIR),
        }
    }
    pub fn insert(&mut self, handle: Handle) -> i32 {
        self.fds.push(Some(handle));
        self.fds.len() as i32 - 1
    }
}
