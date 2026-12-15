mod raw;
mod timeout;
use super::{Arguments, Path, Paths, config, limit_memory, report, valuation};

pub fn run(paths: &Paths, args: &Arguments, module: &Path) -> Result<(), String> {
    let execution = match args.execution(None) {
        Ok(e) => e,
        Err(_) => args.execution(Some(&config::load(&paths.config_file())?))?,
    };
    if !args.path.starts_with(&execution.root) {
        return Err("valuation path must be beneath the configured root".into());
    }
    if args.raw {
        return raw::run(&execution, module, &args.path);
    }
    let janise = std::env::current_exe().map_err(|e| e.to_string())?;
    let raw = valuation::run_with_settings(&janise, module, &args.path, &execution);
    let result = valuation::interpret_with_limit(raw, execution.instructions);
    report::print(&args.path, None, Some(module), Some(&args.path), result)
}
