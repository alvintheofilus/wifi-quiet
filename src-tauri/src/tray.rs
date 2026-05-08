use std::sync::Mutex;

use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager,
};

use crate::{wifi, AppState};

/// Initialises the tray icon, menu, and registers app state. Call once from setup.
pub fn setup(app: &tauri::App) -> tauri::Result<()> {
    let enabled = wifi::get_autoconfig_state().unwrap_or(false);

    let tray = TrayIconBuilder::with_id("main")
        .icon(state_icon(enabled))
        .tooltip(state_tooltip(enabled))
        .menu(&build_menu(app, enabled)?)
        .show_menu_on_left_click(false)
        .on_menu_event(on_menu_event)
        .build(app)?;

    app.manage(AppState {
        enabled: Mutex::new(enabled),
        tray: Mutex::new(tray),
    });

    Ok(())
}

fn on_menu_event(app: &AppHandle, event: tauri::menu::MenuEvent) {
    match event.id.as_ref() {
        "toggle" => do_toggle(app),
        "quit" => app.exit(0),
        _ => {}
    }
}

fn do_toggle(app: &AppHandle) {
    let state = app.state::<AppState>();

    let Ok(mut enabled) = state.enabled.lock() else {
        return;
    };
    let new_enabled = !*enabled;

    if let Err(e) = wifi::set_autoconfig(new_enabled) {
        eprintln!("autoconfig toggle failed: {e}");
        return;
    }

    *enabled = new_enabled;
    drop(enabled);

    let Ok(tray) = state.tray.lock() else {
        return;
    };
    let _ = tray.set_icon(Some(state_icon(new_enabled)));
    let _ = tray.set_tooltip(Some(state_tooltip(new_enabled)));
    if let Ok(menu) = build_menu(app, new_enabled) {
        let _ = tray.set_menu(Some(menu));
    }
}

fn build_menu(manager: &impl Manager<tauri::Wry>, enabled: bool) -> tauri::Result<Menu<tauri::Wry>> {
    let toggle = MenuItem::with_id(manager, "toggle", toggle_label(enabled), true, None::<&str>)?;
    let quit = MenuItem::with_id(manager, "quit", "Quit", true, None::<&str>)?;
    Menu::with_items(manager, &[&toggle, &quit])
}

fn toggle_label(enabled: bool) -> &'static str {
    if enabled {
        "Disable autoconfig"
    } else {
        "Enable autoconfig"
    }
}

fn state_tooltip(enabled: bool) -> &'static str {
    if enabled {
        "wifi-quiet: autoconfig enabled"
    } else {
        "wifi-quiet: autoconfig disabled"
    }
}

pub fn state_icon(enabled: bool) -> Image<'static> {
    let (r, g, b): (u8, u8, u8) = if enabled { (80, 200, 80) } else { (220, 60, 60) };
    let mut rgba = Vec::with_capacity(32 * 32 * 4);
    for _ in 0..(32 * 32) {
        rgba.extend_from_slice(&[r, g, b, 255]);
    }
    Image::new_owned(rgba, 32, 32)
}
