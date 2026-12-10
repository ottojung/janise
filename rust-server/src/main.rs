use std::process::ExitCode;

fn main() -> ExitCode {
    match std::env::args().nth(1).as_deref() {
        Some("--version") => {
            println!("coexecutive {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--help") | Some("-h") => {
            println!("Coexecutive: remote execution service (scaffold)");
            println!("Options: --help, --version");
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("Remote execution is not implemented yet. Use --help.");
            ExitCode::FAILURE
        }
    }
}
