use std::ffi::{OsStr, OsString};

/// A limit given on the command line.
pub fn number(text: &OsString) -> Result<u64, Option<String>> {
    let parsed = text.to_str().and_then(|text| text.parse().ok());
    parsed.ok_or_else(|| Some(format!("invalid limit {:?}", OsStr::new(text))))
}

/// Bound this process's whole address space, the module's memory included.
pub fn limit_memory(bytes: u64) -> Result<(), String> {
    let limit = libc::rlimit {
        rlim_cur: bytes,
        rlim_max: bytes,
    };
    // SAFETY: setrlimit only reads the limit we pass.
    match unsafe { libc::setrlimit(libc::RLIMIT_AS, &limit) } {
        0 => Ok(()),
        _ => Err(format!(
            "cannot limit memory: {}",
            std::io::Error::last_os_error()
        )),
    }
}
