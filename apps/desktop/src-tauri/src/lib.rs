mod hotkeys;
mod locale;

use serde::Serialize;
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    product: String,
    version: String,
    platform: &'static str,
    arch: &'static str,
}

#[tauri::command]
fn app_info(app: AppHandle) -> AppInfo {
    let pkg = app.package_info();

    AppInfo {
        product: pkg.name.clone(),
        version: pkg.version.to_string(),
        platform: std::env::consts::OS,
        arch: std::env::consts::ARCH,
    }
}

fn show_bar(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn tray(app: &AppHandle, text: &locale::Tray) -> Result<(), Box<dyn std::error::Error>> {
    let region = MenuItem::with_id(app, "capture_region", text.region.as_str(), true, Some(hotkeys::REGION))?;
    let window_shot = MenuItem::with_id(app, "capture_window", text.window.as_str(), true, Some(hotkeys::WINDOW))?;
    let full = MenuItem::with_id(app, "capture_full", text.full.as_str(), true, Some(hotkeys::FULL))?;
    let scroll = MenuItem::with_id(app, "capture_scroll", text.scroll.as_str(), true, Some(hotkeys::SCROLL))?;
    let record = MenuItem::with_id(app, "capture_record", text.record.as_str(), true, Some(hotkeys::RECORD))?;
    let capture = Submenu::with_items(
        app,
        text.capture.as_str(),
        true,
        &[&region, &window_shot, &full, &scroll, &record],
    )?;

    let pin = MenuItem::with_id(app, "pin", text.pin.as_str(), true, Some(hotkeys::PIN))?;
    let album = MenuItem::with_id(app, "album", text.album.as_str(), true, Some(hotkeys::ALBUM))?;
    let models = MenuItem::with_id(app, "models", text.models.as_str(), true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", text.settings.as_str(), true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", text.quit.as_str(), true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[&capture, &pin, &album, &models, &settings, &separator, &quit],
    )?;

    TrayIconBuilder::with_id("turtle")
        .icon(tauri::include_image!("assets/tray-32.png"))
        .tooltip(text.tooltip.as_str())
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "quit" => app.exit(0),
            _ => show_bar(app),
        })
        .on_tray_icon_event(|icon, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_bar(icon.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

fn hotkey(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let region: Shortcut = hotkeys::REGION.parse()?;
    app.global_shortcut().register(region)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    let region: Option<Shortcut> = hotkeys::REGION.parse().ok();
                    if event.state() == ShortcutState::Pressed && Some(*shortcut) == region {
                        show_bar(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![app_info])
        .setup(|app| {
            let handle = app.handle().clone();
            let text = locale::tray();
            tray(&handle, &text)?;
            hotkey(&handle)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("tauri failed to start");
}