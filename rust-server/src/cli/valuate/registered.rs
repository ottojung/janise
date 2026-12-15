use super::{Path, Paths, System, Valuation, config, inspect_registered, registry, report};

pub fn run(paths: &Paths, config: &config::Config, path: &Path) -> Result<(), String> {
    let items = registry::read(&registry::open_read_only(&paths.registry())?)?;
    let Some((index, item)) = items
        .iter()
        .enumerate()
        .filter(|(_, item)| path.starts_with(&item.path))
        .max_by_key(|(_, item)| item.path.components().count())
    else {
        return report::print(path, None, None, None, Ok(Valuation::unknown()));
    };
    let module = item.valuation_module();
    let world = System {
        janise: std::env::current_exe().map_err(|e| e.to_string())?,
    };
    let result = inspect_registered(&world, config, &paths.registry(), &items, index);
    report::print(
        path,
        Some(&item.path),
        Some(&module),
        Some(&item.path),
        result,
    )
}
