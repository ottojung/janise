use super::encode;
use std::{
    io::{self, Write},
    path::Path,
};

pub enum Choice {
    Yes,
    Skip,
    Parent,
    Stop,
}

pub fn ask(path: &Path, registration: Option<&Path>, parent: Option<&Path>) -> Choice {
    println!("Janise selected {:?} for deletion.", encode(path));
    println!("  1. Yes, delete the selected path");
    match registration {
        Some(scope) => println!("  2. No, skip registration {:?}", encode(scope)),
        None => println!("  2. No, skip this unregistered path"),
    }
    match parent {
        Some(path) => println!(
            "  3. No, delete the whole parent path {:?} instead",
            encode(path)
        ),
        None => println!("  3. Whole parent path unavailable"),
    }
    println!("  4. No, stop without deleting this item");
    loop {
        print!("Choice [1-4]: ");
        let mut input = String::new();
        if io::stdout().flush().is_err()
            || !matches!(io::stdin().read_line(&mut input), Ok(n) if n > 0)
        {
            return Choice::Stop;
        }
        match input.trim().to_ascii_lowercase().as_str() {
            "1" | "yes" | "y" => return Choice::Yes,
            "2" => return Choice::Skip,
            "3" if parent.is_some() => return Choice::Parent,
            "4" => return Choice::Stop,
            _ => println!("Choose one of the available options."),
        }
    }
}
