use super::unregister::absolute;
use super::{Item, Options, Paths, config, registry, valuation};
use registry::encode;
use std::ffi::OsString;

const OPTIONS: [&str; 5] = [
    "path",
    "valuation",
    "notification-script",
    "warning-script",
    "metadata",
];
const COPIES: [(&str, &str); 3] = [
    ("valuation", "valuation.wasm"),
    ("notification-script", "notify"),
    ("warning-script", "warn"),
];

/// Copy the module and scripts into a fresh private store, run the stored
/// valuation on the path, and only if it succeeds record the path, replacing
/// any earlier registration of the same path. A failure records nothing.
/// Once the record commits, its store is never removed; failing to remove
/// the replaced store is only reported.
pub fn register(paths: &Paths, args: &[OsString]) -> Result<(), String> {
    let options = Options::parse(args, &OPTIONS)?;
    let path = absolute(options.require("path")?)?;
    options.require("valuation")?;
    let config = config::load(&paths.config_file())?;
    let store = registry::store::create(&paths.store())?;
    let item = Item {
        path,
        store: store.clone(),
        notification_script: options.get("notification-script").is_some(),
        warning_script: options.get("warning-script").is_some(),
        metadata: options.get("metadata").map(|m| m.to_string_lossy().into()),
    };
    let module = item.valuation_module();
    let copies = COPIES.map(|(option, name)| (options.get(option).map(|o| o.as_os_str()), name));
    let checked = registry::store::copy_all(&store, &copies).and_then(|()| {
        let failed = |e| format!("the valuation of {} failed: {e}", encode(&item.path));
        valuation::check(&module, &item.path, &config).map_err(failed)
    });
    let replaced = checked.and_then(|_| registry::replace(&paths.registry(), &item));
    let replaced = replaced.inspect_err(|_| drop(std::fs::remove_dir_all(&store)))?;
    if let Some(Err(e)) = replaced.map(|old| registry::store::remove(&old.store)) {
        eprintln!("janise: registered {}, but {e}", encode(&item.path));
    }
    Ok(())
}
