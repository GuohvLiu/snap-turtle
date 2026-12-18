use serde::Serialize;
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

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

fn tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let region = MenuItem::with_id(app, "capture_region", "区域", true, Some("Ctrl+Shift+A"))?;
    let window_shot = MenuItem::with_id(app, "capture_window", "窗口", true, Some("Ctrl+Shift+W"))?;
    let full = MenuItem::with_id(app, "capture_full", "整屏", true, Some("F1"))?;
    let scroll = MenuItem::with_id(app, "capture_scroll", "长截图", true, Some("Ctrl+Shift+S"))?;
    let record = MenuItem::with_id(app, "capture_record", "录屏", true, Some("Ctrl+Shift+R"))?;
    let capture = Submenu::with_items(
        app,
        "截图",
        true,
        &[&region, &window_shot, &full, &scroll, &record],
    )?;

    let pin = MenuItem::with_id(app, "pin", "剪贴板贴图", true, Some("Ctrl+D"))?;
    let album = MenuItem::with_id(app, "album", "相册", true, Some("Ctrl+L"))?;
    let models = MenuItem::with_id(app, "models", "模型", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "设置", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[&capture, &pin, &album, &models, &settings, &separator, &quit],
    )?;

    TrayIconBuilder::with_id("turtle")
        .icon(tauri::include_image!("icons/32x32.png"))
        .tooltip("鳄龟截图 Turtle")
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
    let region = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyA);
    app.global_shortcut().register(region)?;

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    let region =
                        Shortcut::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyA);
                    if event.state() == ShortcutState::Pressed && *shortcut == region {
                        show_bar(app);
                    }
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![app_info])
        .setup(|app| {
            let handle = app.handle().clone();
            tray(&handle)?;
            hotkey(&handle)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Tauri 启动失败");
}