use super::{Bins, Config, Item, Session, Valuation, World, valuation};
use std::path::Path;

/// Run the same registered valuation and subpath guard as collection,
/// without removing a failed module or invoking any hooks.
pub fn inspect_registered(
    world: &dyn World,
    config: &Config,
    registry: &Path,
    items: &[Item],
    index: usize,
) -> Result<Valuation, String> {
    let mut bins = Bins::load(registry)?;
    let item = &items[index];
    let raw = world.valuate(&item.valuation_module(), &item.path, config);
    valuation::interpret(raw, config)
        .map(|value| Session::new(world, config, items, None, &mut bins).guard(index, value))
}
