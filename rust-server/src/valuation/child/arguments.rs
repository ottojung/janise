use super::{Execution, Path};
use std::ffi::OsString;

pub fn args(module: &Path, path: &Path, config: &Execution) -> Vec<OsString> {
    let mut args = vec![
        "valuate".into(),
        "--raw".into(),
        "--module".into(),
        module.into(),
        "--path".into(),
        path.into(),
        "--root".into(),
        config.root.clone().into(),
    ];
    for (flag, value) in [
        ("--instructions", config.instructions),
        ("--memory", config.memory),
        ("--output", config.output),
        ("--target-free", config.target_free),
        (
            "--timeout-ms",
            config.timeout.as_millis().min(u64::MAX as u128) as u64,
        ),
    ] {
        args.extend([flag.into(), value.to_string().into()]);
    }
    args
}
