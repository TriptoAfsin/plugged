//! The console `plugged` command (Windows ships it as `bin\plugged.exe`).

fn main() -> std::process::ExitCode {
    std::process::ExitCode::from(plugged_cli::run(std::env::args().skip(1).collect()))
}
