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

use super::help::VALUATE_USAGE;

const OPTIONS_HELP: &str = "Inspect a registered valuation or run an explicit WASM module.

Options:
  --path PATH         Specify the path instead of a positional argument.
  --module MODULE     Run this module on PATH instead of the registered module.
  --instructions N    Set the WebAssembly instruction limit.
  --memory SIZE       Set the process memory limit.
  --root ROOT         Set the preopened filesystem root.
  --output SIZE       Set the maximum module stdout size.
  --target-free SIZE  Set the valuation pressure target.
  --timeout-ms N      Set the wall-clock timeout in milliseconds.
  --raw               Print module stdout unchanged; requires --module.
  -h, --help          Show this help.

SIZE is a positive byte count or a decimal size (B, KB, MB, GB, TB).
N is a positive integer. Omitted execution settings use the configuration.
Output is JSON unless --raw is used. Failed formatted evaluations report
UNKNOWN and exit unsuccessfully.";

pub fn valuate(paths: &Paths, args: &[OsString]) -> Result<(), String> {
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!("Usage:\n{VALUATE_USAGE}\n\n{OPTIONS_HELP}");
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
