#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;
use tauri::tray::TrayIcon;

mod tray;
mod wifi;

pub struct AppState {
    pub enabled: Mutex<bool>,
    pub tray: Mutex<TrayIcon>,
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            tray::setup(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
