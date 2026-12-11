use super::{Paths, registry};

pub fn list(paths: &Paths) -> Result<(), String> {
    for item in registry::read(&paths.registry())? {
        println!("{}", item.path.display());
        println!("  store: {}", item.store.display());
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
