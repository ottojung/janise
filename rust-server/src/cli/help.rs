pub const HELP: &str = "Janise: native filesystem janitor

Usage:
  janise init
  janise register --path PATH --valuation MODULE [--notification-script SCRIPT]
  janise unregister --path PATH
  janise list
  janise valuate PATH [--module MODULE] [--instructions INSTRUCTIONS] [--memory MEMORY]
  janise valuate --path PATH [same options]
  janise whereis PATH
  janise run [--daemon] [--dry] [--one] [--interactive]
             [--mode auto|light|critical] [--with-agent | --without-agent]
  janise --version | --help";

pub fn print(text: &str) -> Result<(), String> {
    println!("{text}");
    Ok(())
}
