use super::{Item, exclusive, read, write};
use std::path::Path;

/// Record an item under the registry lock, returning the record it replaced.
pub fn replace(registry: &Path, lock: &Path, item: Item) -> Result<Option<Item>, String> {
    let _lock = exclusive(lock)?;
    let mut items = read(registry)?;
    let replaced = items.iter().position(|i| i.path == item.path);
    let replaced = replaced.map(|index| items.remove(index));
    items.push(item);
    items.sort_by(|a, b| a.path.cmp(&b.path));
    write(registry, &items)?;
    Ok(replaced)
}
