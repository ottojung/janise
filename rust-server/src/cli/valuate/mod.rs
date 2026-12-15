mod explicit;
mod flags;
use flags::allowed;
mod options;
mod positive;
mod registered;
mod report;
mod settings;

use super::{
    Paths, System, config, inspect_registered, limits::limit_memory, registry,
    unregister::absolute, valuation,
};
use options::Arguments;
use std::{ffi::OsString, path::Path};
use valuation::Valuation;

const HELP: &str =
    "Usage: janise valuate PATH [--module MODULE] [--instructions INSTRUCTIONS] [--memory MEMORY]
       janise valuate --path PATH [same options]

Inspect a path's nearest registered valuation without modifying Janise's state.
--module MODULE          Run this WASM file on PATH instead of a registered module
--instructions INTEGER   Override the configured WebAssembly instruction limit
--memory BYTES|SIZE      Override the memory limit (e.g. 64000000 or 64MB)
--root PATH              Override the preopened filesystem root
--output BYTES|SIZE      Override the maximum module stdout bytes
--target-free BYTES|SIZE Override the valuation pressure target
--timeout-ms INTEGER     Override the wall-clock timeout in milliseconds
--raw                    With --module, print the module stdout without formatting
Output is JSON by default. A failed valuation reports UNKNOWN and exits unsuccessfully.";

pub fn valuate(paths: &Paths, args: &[OsString]) -> Result<(), String> {
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let arguments = Arguments::parse(args)?;
    if let Some(module) = &arguments.module {
        return explicit::run(paths, &arguments, module);
    }
    let mut config = config::load(&paths.config_file())?;
    arguments.configure(&mut config)?;
    if !arguments.path.starts_with(&config.root) {
        return Err("valuation path must be beneath the configured root".into());
    }
    registered::run(paths, &config, &arguments.path)
}
