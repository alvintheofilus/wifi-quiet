use std::sync::Mutex;

use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager,
};
use tauri_plugin_notification::NotificationExt;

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
        let _ = app
            .notification()
            .builder()
            .title("wifi-quiet")
            .body(&format!("Toggle failed: {e}"))
            .show();
        return;
    }

    *enabled = new_enabled;
    drop(enabled);

    let label = if new_enabled { "enabled" } else { "disabled" };
    let _ = app
        .notification()
        .builder()
        .title("wifi-quiet")
        .body(&format!("Autoconfig {label}"))
        .show();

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

/// Builds a 32×32 RGBA tray icon: WiFi arcs in green (enabled) or red (disabled).
pub fn state_icon(enabled: bool) -> Image<'static> {
    let (r, g, b): (u8, u8, u8) = if enabled { (80, 210, 80) } else { (230, 60, 60) };
    const W: u32 = 32;
    const H: u32 = 32;
    let mut rgba = vec![0u8; (W * H * 4) as usize];
    let cx = W as f32 / 2.0;
    let cy = H as f32 - 6.0;
    draw_disc(&mut rgba, W, H, cx, cy, 2.0, r, g, b);
    draw_arc(&mut rgba, W, H, cx, cy, 6.5, 2.0, r, g, b);
    draw_arc(&mut rgba, W, H, cx, cy, 11.5, 2.0, r, g, b);
    draw_arc(&mut rgba, W, H, cx, cy, 16.5, 2.0, r, g, b);
    Image::new_owned(rgba, W, H)
}

fn set_pixel(rgba: &mut [u8], w: u32, h: u32, px: i32, py: i32, r: u8, g: u8, b: u8, alpha: u8) {
    if px < 0 || py < 0 || px >= w as i32 || py >= h as i32 {
        return;
    }
    let i = (py as usize * w as usize + px as usize) * 4;
    if alpha > rgba[i + 3] {
        rgba[i] = r;
        rgba[i + 1] = g;
        rgba[i + 2] = b;
        rgba[i + 3] = alpha;
    }
}

fn draw_disc(rgba: &mut [u8], w: u32, h: u32, cx: f32, cy: f32, radius: f32, r: u8, g: u8, b: u8) {
    let (x0, x1) = ((cx - radius - 1.0) as i32, (cx + radius + 1.0) as i32);
    let (y0, y1) = ((cy - radius - 1.0) as i32, (cy + radius + 1.0) as i32);
    for py in y0..=y1 {
        for px in x0..=x1 {
            let dist = ((px as f32 - cx).powi(2) + (py as f32 - cy).powi(2)).sqrt();
            let alpha = ((radius + 0.5 - dist) * 255.0).clamp(0.0, 255.0) as u8;
            set_pixel(rgba, w, h, px, py, r, g, b, alpha);
        }
    }
}

// Draws an arc spanning 30°–150° (standard-math angles, so the arc fans upward).
// -dy converts screen-y to math-y for the atan2 call.
fn draw_arc(rgba: &mut [u8], w: u32, h: u32, cx: f32, cy: f32, radius: f32, thickness: f32, r: u8, g: u8, b: u8) {
    let half_t = thickness / 2.0 + 1.0;
    let (x0, x1) = ((cx - radius - 2.0) as i32, (cx + radius + 2.0) as i32);
    let (y0, y1) = ((cy - radius - 2.0) as i32, (cy + radius + 2.0) as i32);
    for py in y0..=y1 {
        for px in x0..=x1 {
            let (dx, dy) = (px as f32 - cx, py as f32 - cy);
            let dist = (dx * dx + dy * dy).sqrt();
            let dist_from_ring = (dist - radius).abs();
            if dist_from_ring >= half_t {
                continue;
            }
            if !(30.0..=150.0).contains(&f32::atan2(-dy, dx).to_degrees()) {
                continue;
            }
            let alpha = ((half_t - dist_from_ring) * 255.0).clamp(0.0, 255.0) as u8;
            set_pixel(rgba, w, h, px, py, r, g, b, alpha);
        }
    }
}
