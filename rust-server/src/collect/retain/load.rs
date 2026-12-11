use super::{Dry, Item, Paths, registry};

pub fn load(paths: &Paths, dry: Option<&Dry>) -> Option<Vec<Item>> {
    let read = match dry {
        None => registry::load(&paths.registry()),
        Some(dry) => registry::open_read_only(&paths.registry())
            .and_then(|db| registry::read(&db))
            .map(|mut items| {
                items.retain(|item| !dry.expired(&item.store));
                items
            }),
    };
    read.map_err(|e| eprintln!("janise: {e}; skipping collection"))
        .ok()
}
