#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::command;
use tauri_binary_runner_lib::{get_platform as lib_get_platform, run_binary as lib_run_binary};

#[command]
fn get_platform() -> String {
    lib_get_platform()
}

#[command]
fn run_binary() -> Result<String, String> {
    lib_run_binary()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![get_platform, run_binary])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
