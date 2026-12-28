mod model;
mod scanner;
mod storage;

use model::{AppConfig, AppItem};
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

struct AppState {
    apps: Mutex<Vec<AppItem>>,
}

fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        if visible {
            let _ = window.hide();
        } else {
            let _ = window.center();
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

#[tauri::command]
fn get_platform() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else {
        "other"
    }
}

#[tauri::command]
fn list_apps(state: State<'_, AppState>) -> Vec<AppItem> {
    state.apps.lock().map(|g| g.clone()).unwrap_or_default()
}

#[tauri::command]
fn rescan_apps(state: State<'_, AppState>) -> Vec<AppItem> {
    let fresh = scanner::scan_all_apps();
    storage::save_apps_cache(&fresh);
    if let Ok(mut guard) = state.apps.lock() {
        *guard = fresh.clone();
    }
    fresh
}

#[tauri::command]
fn launch_app(app: AppHandle, target: String, launch_kind: String) -> Result<(), String> {
    scanner::launch(&target, &launch_kind)?;
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    Ok(())
}

#[tauri::command]
fn open_location(target: String) -> Result<(), String> {
    scanner::open_location(&target)
}

#[tauri::command]
fn load_config() -> AppConfig {
    storage::load_config()
}

#[tauri::command]
fn save_config(config: AppConfig) -> Result<(), String> {
    storage::save_config(&config)
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let cached = storage::load_apps_cache().unwrap_or_default();

    tauri::Builder::default()
        .manage(AppState {
            apps: Mutex::new(cached),
        })
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed
                        && shortcut.matches(Modifiers::ALT, Code::KeyD)
                    {
                        toggle_main_window(app);
                    }
                })
                .build(),
        )
        .setup(|app| {
            // 注册全局热键：Windows 为 Alt+D，macOS 为 Option+D
            let hotkey = Shortcut::new(Some(Modifiers::ALT), Code::KeyD);
            let _ = app.global_shortcut().register(hotkey);

            // 系统托盘图标与菜单
            let show_item = MenuItem::with_id(app, "show", "打开 Lume", true, None::<&str>)?;
            let rescan_item = MenuItem::with_id(app, "rescan", "重新扫描应用", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &rescan_item, &quit_item])?;

            if let Some(icon) = app.default_window_icon().cloned() {
                let _ = TrayIconBuilder::new()
                    .icon(icon)
                    .menu(&menu)
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "show" => toggle_main_window(app),
                        "rescan" => {
                            let handle = app.clone();
                            std::thread::spawn(move || {
                                let fresh = scanner::scan_all_apps();
                                storage::save_apps_cache(&fresh);
                                if let Some(st) = handle.try_state::<AppState>() {
                                    if let Ok(mut g) = st.apps.lock() {
                                        *g = fresh;
                                    }
                                }
                            });
                        }
                        "quit" => app.exit(0),
                        _ => {}
                    })
                    .build(app);
            }

            // 后台线程静默扫描全应用，不阻塞首帧唤起
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let fresh = scanner::scan_all_apps();
                if !fresh.is_empty() {
                    storage::save_apps_cache(&fresh);
                    if let Some(st) = handle.try_state::<AppState>() {
                        if let Ok(mut g) = st.apps.lock() {
                            *g = fresh;
                        }
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_platform,
            list_apps,
            rescan_apps,
            launch_app,
            open_location,
            load_config,
            save_config,
            hide_window
        ])
        .run(tauri::generate_context!())
        .expect("启动 Lume 失败");
}
