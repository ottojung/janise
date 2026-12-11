use super::errno::{BADF, NOTDIR};
use std::fs::File;
use std::path::PathBuf;
use std::time::Instant;

/// An open WASI descriptor. Files and directories are only ever opened for
/// reading; directories are descriptors that confine paths beneath them.
pub enum Handle {
    Stdout,
    Stderr,
    Dir(File),
    File(File),
}

pub struct State {
    pub args: Vec<Vec<u8>>,
    pub root: PathBuf,
    pub fds: Vec<Option<Handle>>,
    pub stdout: Vec<u8>,
    pub output: u64,
    pub start: Instant,
}

impl State {
    /// Stdin is closed; descriptor 3 is the root, preopened read-only.
    pub fn new(args: Vec<Vec<u8>>, root: PathBuf, dir: File, output: u64) -> State {
        let fds = vec![
            None,
            Some(Handle::Stdout),
            Some(Handle::Stderr),
            Some(Handle::Dir(dir)),
        ];
        State {
            args,
            root,
            fds,
            stdout: Vec::new(),
            output,
            start: Instant::now(),
        }
    }
    pub fn handle(&mut self, fd: i32) -> Result<&mut Handle, i32> {
        let slot = usize::try_from(fd).ok().and_then(|fd| self.fds.get_mut(fd));
        slot.and_then(Option::as_mut).ok_or(BADF)
    }
    pub fn dir(&mut self, fd: i32) -> Result<&File, i32> {
        match self.handle(fd)? {
            Handle::Dir(dir) => Ok(dir),
            _ => Err(NOTDIR),
        }
    }
    pub fn insert(&mut self, handle: Handle) -> i32 {
        self.fds.push(Some(handle));
        self.fds.len() as i32 - 1
    }
}
