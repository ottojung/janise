use super::{Paths, hooks, registry};
use registry::{encode, retention};

/// Print every registration, with the retention clock of a deleted path.
pub fn list(paths: &Paths) -> Result<(), String> {
    let path = paths.registry();
    let database = registry::open(&path)?;
    let read = registry::read(&database).and_then(|items| {
        let clocks = retention::running(&database)?;
        Ok((items, clocks))
    });
    let (items, clocks) = read.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    for item in items {
        println!("{}", encode(&item.path));
        println!("  store: {}", encode(&item.store));
        if item.notification_script {
            println!("  notification script: yes");
        }
        if item.warning_script {
            println!("  warning script: yes");
        }
        if let Some(metadata) = &item.metadata {
            println!("  metadata: {metadata}");
        }
        if let Some((_, _, since)) = clocks.iter().find(|clock| clock.0 == item.path) {
            println!("  deleted, idle since: {}", hooks::utc(*since));
        }
    }
    Ok(())
}
