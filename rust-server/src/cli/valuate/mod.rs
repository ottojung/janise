mod options;
mod positive;
mod registered;
mod report;
mod worker;

use super::{
    EXHAUSTED_EXIT, Exit, Paths, System, config, inspect_registered,
    limits::{limit_memory, number},
    registry,
    unregister::absolute,
    valuation, wasi,
};
use options::Arguments;
use std::{ffi::OsString, path::Path};
use valuation::Valuation;
pub use worker::worker;

const HELP: &str =
    "Usage: janise valuate PATH [--module MODULE] [--instructions INSTRUCTIONS] [--memory MEMORY]
       janise valuate --path PATH [same options]

Inspect a path's nearest registered valuation without modifying Janise's state.
--module MODULE          Run this WASM file on PATH instead of a registered module
--instructions INTEGER   Override the configured WebAssembly instruction limit
--memory BYTES|SIZE      Override the memory limit (e.g. 64000000 or 64MB)
Output is JSON. A failed valuation reports UNKNOWN and exits unsuccessfully.";

pub fn valuate(paths: &Paths, args: &[OsString]) -> Result<(), String> {
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let arguments = Arguments::parse(args)?;
    let mut config = config::load(&paths.config_file())?;
    arguments.limits(&mut config)?;
    if !arguments.path.starts_with(&config.root) {
        return Err("valuation path must be beneath the configured root".into());
    }
    if let Some(module) = arguments.module {
        let result = valuation::check(&module, &arguments.path, &config);
        return report::print(
            &arguments.path,
            None,
            Some(&module),
            Some(&arguments.path),
            result,
        );
    }
    registered::run(paths, &config, &arguments.path)
}
