#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(windows)]
    raptiye::win::calistir();
    #[cfg(not(windows))]
    println!("Raptiye Windows sürümü yalnızca Windows'ta çalışır.");
}
