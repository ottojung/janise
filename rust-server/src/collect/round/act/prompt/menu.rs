use super::{Path, encode};

pub fn show(path: &Path, registration: Option<&Path>, parent: Option<&Path>, action: &str) {
    println!("Janise selected {:?} for {action}.", encode(path));
    let verb = if action == "moving to the bin" {
        "move to the bin"
    } else {
        "delete"
    };
    println!("  1. Yes, {verb} the selected path");
    match registration {
        Some(scope) => println!("  2. No, skip registration {:?}", encode(scope)),
        None => println!("  2. No, skip this unregistered path"),
    }
    match parent {
        Some(path) => println!(
            "  3. No, {verb} the whole parent path {:?} instead",
            encode(path)
        ),
        None => println!("  3. Whole parent path unavailable"),
    }
    println!("  4. No, stop without changing this item");
}
