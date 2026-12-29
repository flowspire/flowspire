#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod application;

fn main() {
    if let Err(error) = application::run() {
        eprintln!("Flowspire failed: {error}");
        std::process::exit(1);
    }
}
