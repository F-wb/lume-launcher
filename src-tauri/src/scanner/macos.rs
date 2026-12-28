use crate::model::AppItem;
use crate::scanner::build_pinyin;
use crate::storage::icons_cache_dir;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn stable_hash(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", h)
}

fn read_icon_data_url(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    if bytes.is_empty() {
        return None;
    }
    Some(format!("data:image/png;base64,{}", BASE64.encode(bytes)))
}

/// 用 macOS 系统自带 `sips` 将 .icns 转换为 128×128 高清透明 PNG
fn extract_icns_to_png(app_path: &Path) -> Option<String> {
    let resources = app_path.join("Contents").join("Resources");
    let icns = fs::read_dir(&resources).ok()?.flatten().find(|e| {
        e.path()
            .extension()
            .and_then(|x| x.to_str())
            .map(|x| x.eq_ignore_ascii_case("icns"))
            .unwrap_or(false)
    })?;

    let key = stable_hash(&app_path.to_string_lossy());
    let out_png = icons_cache_dir().join(format!("{}.png", key));
    if !out_png.exists() {
        let _ = Command::new("sips")
            .args([
                "-s",
                "format",
                "png",
                "-z",
                "128",
                "128",
                &icns.path().to_string_lossy(),
                "--out",
                &out_png.to_string_lossy(),
            ])
            .output();
    }
    read_icon_data_url(&out_png)
}

fn collect_apps(dir: &Path, source: &str, tab: &str, out: &mut Vec<AppItem>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("app") {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let target = path.to_string_lossy().to_string();
        let icon_data = extract_icns_to_png(&path);
        out.push(AppItem {
            id: format!("mac:{}", stem.to_lowercase()),
            name: stem.to_string(),
            target,
            source: source.to_string(),
            tabs: vec![tab.to_string()],
            pinyin: build_pinyin(stem),
            launch_kind: "mac_app".to_string(),
            icon_data,
        });
    }
}

pub fn scan() -> Vec<AppItem> {
    let mut items = Vec::new();
    collect_apps(Path::new("/Applications"), "desktop", "desktop", &mut items);
    collect_apps(
        Path::new("/System/Applications"),
        "system",
        "system",
        &mut items,
    );
    collect_apps(
        Path::new("/System/Applications/Utilities"),
        "system",
        "tool",
        &mut items,
    );
    if let Some(home) = dirs::home_dir() {
        let user_apps: PathBuf = home.join("Applications");
        collect_apps(&user_apps, "start", "tool", &mut items);
        let desktop: PathBuf = home.join("Desktop");
        collect_apps(&desktop, "desktop", "desktop", &mut items);
    }
    items
}

pub fn launch(target: &str, _launch_kind: &str) -> Result<(), String> {
    Command::new("open")
        .args(["-a", target])
        .spawn()
        .map_err(|e| format!("启动失败: {}", e))?;
    Ok(())
}

pub fn open_location(target: &str) -> Result<(), String> {
    Command::new("open")
        .args(["-R", target])
        .spawn()
        .map_err(|e| format!("在 Finder 中显示失败: {}", e))?;
    Ok(())
}
