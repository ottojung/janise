mod menu;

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

pub fn ask(
    path: &Path,
    registration: Option<&Path>,
    parent: Option<&Path>,
    action: &str,
) -> Choice {
    menu::show(path, registration, parent, action);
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
