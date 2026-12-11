use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

pub fn mount_id(path: &Path) -> std::io::Result<u64> {
    let path = CString::new(path.as_os_str().as_bytes())?;
    // SAFETY: statx writes only to this initialized statx buffer and reads the C string.
    let mut info: libc::statx = unsafe { std::mem::zeroed() };
    let result = unsafe {
        libc::statx(
            libc::AT_FDCWD,
            path.as_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
            libc::STATX_MNT_ID,
            &mut info,
        )
    };
    if result != 0 {
        return Err(std::io::Error::last_os_error());
    }
    if info.stx_mask & libc::STATX_MNT_ID == 0 {
        return Err(std::io::Error::other("mount identity unavailable"));
    }
    Ok(info.stx_mnt_id)
}
