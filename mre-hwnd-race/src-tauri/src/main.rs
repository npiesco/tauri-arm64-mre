#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    mre_hwnd_race::run();
}
