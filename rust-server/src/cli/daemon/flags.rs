use super::{Mode, RunOptions};
use std::ffi::OsString;

pub fn parse(args: &[OsString]) -> Result<(bool, RunOptions), String> {
    let mut options = RunOptions::default();
    let (mut daemon, mut mode_seen) = (false, false);
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--daemon") if !daemon => daemon = true,
            Some("--dry") if !options.dry => options.dry = true,
            Some("--one") if !options.one => options.one = true,
            Some("--interactive") if !options.interactive => options.interactive = true,
            Some("--with-agent") if options.agent.is_none() => options.agent = Some(true),
            Some("--without-agent") if options.agent.is_none() => options.agent = Some(false),
            Some("--with-agent" | "--without-agent") => {
                return Err("use at most one agent override".into());
            }
            Some("--mode") if !mode_seen => {
                mode_seen = true;
                options.mode = match args.next().and_then(|a| a.to_str()) {
                    Some("auto") => Mode::Auto,
                    Some("warning") => Mode::Warning,
                    Some("light") => Mode::Light,
                    Some("critical") => Mode::Critical,
                    _ => return Err("--mode requires auto, warning, light or critical".into()),
                };
            }
            _ => {
                return Err(format!(
                    "unknown or repeated run option: {}",
                    arg.to_string_lossy()
                ));
            }
        }
    }
    if daemon && options.interactive {
        return Err("--interactive cannot be combined with --daemon".into());
    }
    Ok((daemon, options))
}
