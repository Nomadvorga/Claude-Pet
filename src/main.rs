// No console window behind the pet.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
fn main() {
    // STUB: the shell goes here.
}

#[cfg(not(windows))]
fn main() {
    eprintln!("clawdpet runs on Windows only.");
}
