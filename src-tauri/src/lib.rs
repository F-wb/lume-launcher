mod model;
mod scanner;
mod storage;

use model::{AppConfig, AppItem};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

struct AppState {
    apps: Mutex<Vec<AppItem>>,
    scanning: AtomicBool,
}

fn spawn_background_scan(app: AppHandle) {
    let Some(st) = app.try_state::<AppState>() else {
        return;
    };
    // 防重入：同一时间只允许一个扫描线程运行，绝不抢写临时文件
    if st.scanning.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let fresh = scanner::scan_all_apps();
        if !fresh.is_empty() {
            storage::save_apps_cache(&fresh);
            if let Some(state) = app.try_state::<AppState>() {
                if let Ok(mut g) = state.apps.lock() {
                    *g = fresh.clone();
                }
            }
            let _ = app.emit("apps-updated", &fresh);
        }
        if let Some(state) = app.try_state::<AppState>() {
            state.scanning.store(false, Ordering::SeqCst);
        }
    });
}

fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        let focused = window.is_focused().unwrap_or(false);
        // 只有「已显示且处于前台焦点」时按 Alt+D 才收起；其他任何情况一律强制弹出并聚焦
        if visible && focused {
            let _ = window.hide();
        } else {
            let _ = window.unminimize();
            let _ = window.center();
            let _ = window.set_always_on_top(true);
            let _ = window.show();
            let _ = window.set_focus();
            let _ = window.emit("lume-shown", ());
        }
    }
}

#[tauri::command]
fn get_platform() -> &'static str {
    if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "linux") {
        "linux"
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
fn rescan_apps(app: AppHandle) {
    spawn_background_scan(app);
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
            scanning: AtomicBool::new(false),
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
                        "rescan" => spawn_background_scan(app.clone()),
                        "quit" => app.exit(0),
                        _ => {}
                    })
                    .build(app);
            }

            // 后台线程静默扫描全应用，完成后通过 `apps-updated` 事件通知前端无感刷新
            spawn_background_scan(app.handle().clone());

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
