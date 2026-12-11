use super::errno::{NOSYS, ROFS};
use super::{MODULE, State};
use wasmi::{Error, FuncType, Linker, Val, ValType};

/// Every remaining WASI preview 1 call. Calls that could modify the
/// filesystem fail with ROFS; the rest are unsupported.
const DENIED: [(&str, &str, i32); 24] = [
    ("fd_advise", "iIIi", NOSYS),
    ("fd_allocate", "iII", ROFS),
    ("fd_datasync", "i", NOSYS),
    ("fd_fdstat_set_flags", "ii", NOSYS),
    ("fd_fdstat_set_rights", "iII", NOSYS),
    ("fd_filestat_set_size", "iI", ROFS),
    ("fd_filestat_set_times", "iIIi", ROFS),
    ("fd_pread", "iiiIi", NOSYS),
    ("fd_pwrite", "iiiIi", ROFS),
    ("fd_renumber", "ii", NOSYS),
    ("fd_sync", "i", NOSYS),
    ("path_create_directory", "iii", ROFS),
    ("path_filestat_set_times", "iiiiIIi", ROFS),
    ("path_link", "iiiiiii", ROFS),
    ("path_remove_directory", "iii", ROFS),
    ("path_rename", "iiiiii", ROFS),
    ("path_symlink", "iiiii", ROFS),
    ("path_unlink_file", "iii", ROFS),
    ("poll_oneoff", "iiii", NOSYS),
    ("proc_raise", "i", NOSYS),
    ("sock_accept", "iii", NOSYS),
    ("sock_recv", "iiiiii", NOSYS),
    ("sock_send", "iiiii", NOSYS),
    ("sock_shutdown", "ii", NOSYS),
];

pub fn link(linker: &mut Linker<State>) -> Result<(), Error> {
    for (name, params, errno) in DENIED {
        let params: Vec<_> = params
            .chars()
            .map(|p| if p == 'I' { ValType::I64 } else { ValType::I32 })
            .collect();
        let ty = FuncType::new(params, [ValType::I32]);
        linker.func_new(MODULE, name, ty, move |_, _, results| {
            results[0] = Val::I32(errno);
            Ok(())
        })?;
    }
    Ok(())
}
