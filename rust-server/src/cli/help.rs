pub const HELP: &str = "Janise: native filesystem janitor

Usage:
  janise init
  janise register --path PATH --valuation MODULE [--notification-script SCRIPT]
                  [--warning-script SCRIPT]
  janise unregister --path PATH
  janise list
  janise run [--daemon] [--dry] [--one] [--interactive]
             [--mode auto|warning|light|critical] [--with-agent | --without-agent]
  janise --version | --help";

pub fn print(text: &str) -> Result<(), String> {
    println!("{text}");
    Ok(())
}
