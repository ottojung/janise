pub const HELP: &str = "Janise: native filesystem janitor

Usage:
  janise init
  janise register --path PATH --valuation MODULE [--notification-script SCRIPT]
                  [--warning-script SCRIPT] [--metadata TEXT]
  janise unregister --path PATH
  janise list
  janise run [--daemon] [--dry]
  janise --version | --help";

pub fn print(text: &str) -> Result<(), String> {
    println!("{text}");
    Ok(())
}
