use super::{Paths, registry};
use registry::encode;

pub fn list(paths: &Paths) -> Result<(), String> {
    for item in registry::read(&paths.registry())? {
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
    }
    Ok(())
}
