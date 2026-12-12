use super::encode;
use std::{path::Path, time::Instant};

pub struct Progress {
    action: &'static str,
    path: String,
    start: Instant,
}

pub fn start(action: &'static str, path: &Path) -> Progress {
    let path = encode(path);
    eprintln!("janise: {action} {path}");
    Progress {
        action,
        path,
        start: Instant::now(),
    }
}

impl Drop for Progress {
    fn drop(&mut self) {
        eprintln!(
            "janise: {} {} finished in {} ms",
            self.action,
            self.path,
            self.start.elapsed().as_millis()
        );
    }
}
