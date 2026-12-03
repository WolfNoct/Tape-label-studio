#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod printer;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    if let Err(error) = desktop::run() {
        win::message(win::null(), "Tape Label Studio", &error.to_string(), 0x10);
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Tape Label Studio requires Windows.");
}
