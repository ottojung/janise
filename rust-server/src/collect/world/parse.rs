use super::Mount;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

pub fn parse(line: &[u8]) -> Option<Mount> {
    let mut fields = line.split(|b| *b == b' ');
    fields.next()?;
    fields.next()?;
    let (major, minor) = std::str::from_utf8(fields.next()?).ok()?.split_once(':')?;
    let source = PathBuf::from(OsString::from_vec(unescape(fields.next()?)?));
    let point = PathBuf::from(OsString::from_vec(unescape(fields.next()?)?));
    let options = fields.next()?;
    let read_only = options.split(|b| *b == b',').any(|o| o == b"ro")
        || std::fs::metadata(&point).is_ok_and(|m| !m.is_dir());
    Some(Mount {
        point,
        source,
        pool: libc::makedev(major.parse().ok()?, minor.parse().ok()?) as u64,
        read_only,
    })
}

fn unescape(mut bytes: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(bytes.len());
    while let Some((&first, rest)) = bytes.split_first() {
        if first == b'\\' {
            let digits = std::str::from_utf8(rest.get(..3)?).ok()?;
            out.push(u8::from_str_radix(digits, 8).ok()?);
            bytes = &rest[3..];
        } else {
            out.push(first);
            bytes = rest;
        }
    }
    Some(out)
}

#[test]
fn mount_paths_keep_raw_bytes_and_escaped_spaces() {
    use std::os::unix::ffi::OsStrExt;
    let m = parse(b"5 2 8:1 / /raw\xff\\040name rw - ext4 /dev/a rw").unwrap();
    assert_eq!(m.point.as_os_str().as_bytes(), b"/raw\xff name");
}
