// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(
    all(not(debug_assertions), not(feature = "e2e")),
    windows_subsystem = "windows"
)]

fn main() {
    heldenprogramm_lib::run()
}
