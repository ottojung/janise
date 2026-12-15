mod args;
mod daemon;
mod help;
mod init;
mod inspect;
mod limits;
mod register;
mod unregister;
mod valuate;

use super::collect::{
    Mode, RunOptions, System, World, history_snapshot, inspect_registered, run_wake,
};
use super::config::{self, Paths, normalize};
use super::hooks;
use super::registry::{self, Item};
use super::valuation::{self, EXHAUSTED_EXIT};
use super::wasi::{self, Exit};
use args::Options;
use help::{HELP, print};
use std::ffi::OsString;
use std::process::ExitCode;

pub fn main(args: Vec<OsString>) -> ExitCode {
    let command = args.first().map(|a| a.to_string_lossy().into_owned());
    let rest = args.get(1..).unwrap_or_default();
    let paths = || Paths::from_env();
    let result = match command.as_deref() {
        Some("--version") => print(&format!("janise {}", env!("CARGO_PKG_VERSION"))),
        Some("--help") | Some("-h") => print(HELP),
        Some("_valuate") => return valuate::worker(rest),
        Some("valuate") => paths().and_then(|p| valuate::valuate(&p, rest)),
        Some("init") if rest.is_empty() => paths().and_then(|p| init::init(&p)),
        Some("register") => paths().and_then(|p| register::register(&p, rest)),
        Some("unregister") => paths().and_then(|p| unregister::unregister(&p, rest)),
        Some("list") if rest.is_empty() => paths().and_then(|p| inspect::list(&p)),
        Some("whereis") => paths().and_then(|p| inspect::whereis(&p, rest)),
        Some("run") => paths().and_then(|p| daemon::run(&p, rest)),
        _ => Err(format!("unknown command\n\n{HELP}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("janise: {e}");
            ExitCode::FAILURE
        }
    }
}
