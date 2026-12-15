pub const VALUATE_USAGE: &str = "  janise valuate (PATH | --path PATH) [--module MODULE [--raw]]
                 [--instructions N] [--memory SIZE] [--root ROOT]
                 [--output SIZE] [--target-free SIZE] [--timeout-ms N]
  janise valuate (-h | --help)";

pub fn help() -> String {
    format!(
        "Janise: native filesystem janitor

Usage:
  janise init
  janise register --path PATH --valuation MODULE [--notification-script SCRIPT]
  janise unregister --path PATH
  janise list
{VALUATE_USAGE}
  janise whereis PATH
  janise run [--daemon | --interactive] [--dry] [--one]
             [--mode (auto | light | critical)] [--with-agent | --without-agent]
  janise (--version | -h | --help)"
    )
}

pub fn print(text: &str) -> Result<(), String> {
    println!("{text}");
    Ok(())
}
