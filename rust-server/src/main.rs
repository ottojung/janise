fn main() -> std::process::ExitCode {
    janise::cli::main(std::env::args_os().skip(1).collect())
}
