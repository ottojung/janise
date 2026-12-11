use super::unregister::{absolute, remove_store};
use super::{Item, Options, Paths, registry};
use std::ffi::OsString;
use std::path::Path;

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

/// Copy the module and scripts into a fresh private store and record the
/// path, replacing any earlier registration of the same path.
pub fn register(paths: &Paths, args: &[OsString]) -> Result<(), String> {
    let options = Options::parse(args, &OPTIONS)?;
    let path = absolute(options.require("path")?)?;
    options.require("valuation")?;
    let _lock = registry::exclusive(&paths.registry_lock())?;
    let mut items = registry::read(&paths.registry())?;
    let store = registry::store::create(&paths.store())?;
    let item = Item {
        path,
        store: store.clone(),
        notification_script: options.get("notification-script").is_some(),
        warning_script: options.get("warning-script").is_some(),
        metadata: options.get("metadata").map(|m| m.to_string_lossy().into()),
    };
    let replaced = items.iter().position(|i| i.path == item.path);
    let replaced = replaced.map(|index| items.remove(index));
    items.push(item);
    items.sort_by(|a, b| a.path.cmp(&b.path));
    let written = copy(&options, &store).and_then(|()| registry::write(&paths.registry(), &items));
    if let Err(e) = written {
        let _ = std::fs::remove_dir_all(&store);
        return Err(e);
    }
    replaced.map_or(Ok(()), |old| remove_store(&old))
}

fn copy(options: &Options, store: &Path) -> Result<(), String> {
    for (option, name) in COPIES {
        if let Some(original) = options.get(option) {
            registry::store::copy(Path::new(original), store, name)?;
        }
    }
    Ok(())
}
