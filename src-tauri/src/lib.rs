mod model;
mod scanner;
mod storage;

use model::{AppConfig, AppItem, UpdateInfo};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

struct AppState {
    apps: Mutex<Vec<AppItem>>,
    scanning: AtomicBool,
    hide_on_blur: AtomicBool,
}

fn spawn_background_scan(app: AppHandle) {
    let Some(st) = app.try_state::<AppState>() else {
        return;
    };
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

fn show_and_focus(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.center();
        let _ = window.set_always_on_top(true);
        let _ = window.show();
        let _ = window.set_focus();
        let _ = window.emit("lume-shown", ());
    }
}

fn toggle_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let visible = window.is_visible().unwrap_or(false);
        let focused = window.is_focused().unwrap_or(false);
        // 只有「已显示且处于前台焦点」时按 Alt+D 才收起；其他任何情况一律强制弹出并聚焦
        if visible && focused {
            let _ = window.hide();
        } else {
            show_and_focus(app);
        }
    }
}

fn parse_ver(v: &str) -> Vec<u32> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split('.')
        .filter_map(|p| p.parse::<u32>().ok())
        .collect()
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    let a = parse_ver(latest);
    let b = parse_ver(current);
    for i in 0..a.len().max(b.len()) {
        let av = *a.get(i).unwrap_or(&0);
        let bv = *b.get(i).unwrap_or(&0);
        if av != bv {
            return av > bv;
        }
    }
    false
}

fn fetch_latest_release() -> Result<UpdateInfo, String> {
    let current = env!("CARGO_PKG_VERSION").to_string();
    let api = "https://api.github.com/repos/F-wb/lume-launcher/releases/latest";

    #[cfg(target_os = "windows")]
    let out = {
        use std::os::windows::process::CommandExt;
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!(
                    "$r = Invoke-RestMethod -Uri '{}' -Headers @{{'User-Agent'='Lume'}} -TimeoutSec 8; $r | Select-Object tag_name, html_url | ConvertTo-Json -Compress",
                    api
                ),
            ])
            .creation_flags(0x08000000)
            .output()
            .map_err(|e| e.to_string())?
    };

    #[cfg(not(target_os = "windows"))]
    let out = Command::new("curl")
        .args(["-sL", "--max-time", "8", "-H", "User-Agent: Lume", api])
        .output()
        .map_err(|e| e.to_string())?;

    let text = String::from_utf8_lossy(&out.stdout);
    let val: serde_json::Value =
        serde_json::from_str(text.trim()).map_err(|e| format!("解析更新信息失败: {}", e))?;
    let latest = val
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let url = val
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("https://github.com/F-wb/lume-launcher/releases/latest")
        .to_string();
    if latest.is_empty() {
        return Err("未获取到最新版本信息".to_string());
    }
    Ok(UpdateInfo {
        has_update: is_newer_version(&latest, &current),
        current,
        latest,
        url,
    })
}

fn apply_autostart(enabled: bool) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
        if enabled {
            let val = format!("\"{}\"", exe.to_string_lossy());
            Command::new("reg")
                .args(["add", key, "/v", "Lume", "/t", "REG_SZ", "/d", &val, "/f"])
                .creation_flags(0x08000000)
                .output()
                .map_err(|e| e.to_string())?;
        } else {
            let _ = Command::new("reg")
                .args(["delete", key, "/v", "Lume", "/f"])
                .creation_flags(0x08000000)
                .output();
        }
        return Ok(());
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = enabled;
        Ok(())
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
fn save_config(state: State<'_, AppState>, config: AppConfig) -> Result<(), String> {
    state
        .hide_on_blur
        .store(config.hide_on_blur, Ordering::SeqCst);
    let _ = apply_autostart(config.autostart);
    storage::save_config(&config)
}

#[tauri::command]
fn get_app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
fn check_update(app: AppHandle) {
    std::thread::spawn(move || {
        if let Ok(info) = fetch_latest_release() {
            let _ = app.emit("update-checked", &info);
        }
    });
}

#[tauri::command]
fn open_url(url: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        Command::new("cmd")
            .args(["/C", "start", "", &url])
            .creation_flags(0x08000000)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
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
    let init_cfg = storage::load_config();

    tauri::Builder::default()
        // 单实例锁：借鉴 Arke / Argus，重复启动自动唤起并聚焦已有窗口，绝不多开进程锁死文件
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_and_focus(app);
        }))
        .manage(AppState {
            apps: Mutex::new(cached),
            scanning: AtomicBool::new(false),
            hide_on_blur: AtomicBool::new(init_cfg.hide_on_blur),
        })
        .on_window_event(|window, event| {
            if let WindowEvent::Focused(false) = event {
                if let Some(st) = window.app_handle().try_state::<AppState>() {
                    if st.hide_on_blur.load(Ordering::SeqCst) {
                        let _ = window.hide();
                    }
                }
            }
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
        .setup(move |app| {
            let hotkey = Shortcut::new(Some(Modifiers::ALT), Code::KeyD);
            let _ = app.global_shortcut().register(hotkey);

            let show_item = MenuItem::with_id(app, "show", "打开 Lume", true, None::<&str>)?;
            let rescan_item = MenuItem::with_id(app, "rescan", "重新扫描应用", true, None::<&str>)?;
            let update_item = MenuItem::with_id(app, "update", "检查更新", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &rescan_item, &update_item, &quit_item])?;

            if let Some(icon) = app.default_window_icon().cloned() {
                let _ = TrayIconBuilder::new()
                    .icon(icon)
                    .menu(&menu)
                    .on_menu_event(|app, event| match event.id.as_ref() {
                        "show" => toggle_main_window(app),
                        "rescan" => spawn_background_scan(app.clone()),
                        "update" => {
                            let handle = app.clone();
                            std::thread::spawn(move || {
                                if let Ok(info) = fetch_latest_release() {
                                    let _ = handle.emit("update-checked", &info);
                                    if info.has_update {
                                        show_and_focus(&handle);
                                    }
                                }
                            });
                        }
                        "quit" => app.exit(0),
                        _ => {}
                    })
                    .build(app);
            }

            spawn_background_scan(app.handle().clone());

            if init_cfg.check_update_on_start {
                let handle = app.handle().clone();
                std::thread::spawn(move || {
                    if let Ok(info) = fetch_latest_release() {
                        if info.has_update {
                            let _ = handle.emit("update-checked", &info);
                        }
                    }
                });
            }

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
            hide_window,
            get_app_version,
            check_update,
            open_url
        ])
        .run(tauri::generate_context!())
        .expect("启动 Lume 失败");
}
