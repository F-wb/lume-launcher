use crate::model::AppItem;
use crate::scanner::build_pinyin;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn read_icon_data_url(icon_name: &str) -> Option<String> {
    if icon_name.is_empty() {
        return None;
    }
    let path = if Path::new(icon_name).is_absolute() {
        let p = PathBuf::from(icon_name);
        if p.exists() {
            Some(p)
        } else {
            None
        }
    } else {
        let candidates = [
            format!("/usr/share/icons/hicolor/128x128/apps/{}.png", icon_name),
            format!("/usr/share/icons/hicolor/256x256/apps/{}.png", icon_name),
            format!("/usr/share/icons/hicolor/64x64/apps/{}.png", icon_name),
            format!("/usr/share/icons/hicolor/scalable/apps/{}.svg", icon_name),
            format!("/usr/share/pixmaps/{}.png", icon_name),
            format!("/usr/share/pixmaps/{}.svg", icon_name),
        ];
        candidates
            .iter()
            .map(PathBuf::from)
            .find(|p| p.exists())
    }?;

    let bytes = fs::read(&path).ok()?;
    if bytes.is_empty() {
        return None;
    }
    let mime = if path.extension().and_then(|e| e.to_str()) == Some("svg") {
        "image/svg+xml"
    } else {
        "image/png"
    };
    Some(format!("data:{};base64,{}", mime, BASE64.encode(bytes)))
}

fn parse_desktop_file(path: &Path, source: &str, tab: &str) -> Option<AppItem> {
    let text = fs::read_to_string(path).ok()?;
    let mut in_entry = false;
    let mut name = String::new();
    let mut exec = String::new();
    let mut icon = String::new();
    let mut no_display = false;
    let mut hidden = false;
    let mut entry_type = String::new();

    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let key = k.trim();
        let val = v.trim();
        match key {
            "Name" if name.is_empty() => name = val.to_string(),
            "Name[zh_CN]" => name = val.to_string(),
            "Exec" if exec.is_empty() => exec = val.to_string(),
            "Icon" if icon.is_empty() => icon = val.to_string(),
            "Type" => entry_type = val.to_string(),
            "NoDisplay" => no_display = val.eq_ignore_ascii_case("true"),
            "Hidden" => hidden = val.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }

    if no_display || hidden || (!entry_type.is_empty() && entry_type != "Application") {
        return None;
    }
    if name.is_empty() || exec.is_empty() {
        return None;
    }

    // 清理 .desktop Exec 字段占位符 (%u %U %f %F 等)
    let clean_exec = exec
        .split_whitespace()
        .filter(|tok| !tok.starts_with('%'))
        .collect::<Vec<_>>()
        .join(" ");
    if clean_exec.is_empty() {
        return None;
    }

    let id_key = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(&name)
        .to_lowercase();

    Some(AppItem {
        id: format!("linux:{}", id_key),
        name: name.clone(),
        target: clean_exec,
        source: source.to_string(),
        tabs: vec![tab.to_string()],
        pinyin: build_pinyin(&name),
        launch_kind: "linux_exec".to_string(),
        icon_data: read_icon_data_url(&icon),
    })
}

fn scan_dir(dir: &Path, source: &str, tab: &str, seen: &mut HashSet<String>, out: &mut Vec<AppItem>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
            continue;
        }
        if let Some(item) = parse_desktop_file(&path, source, tab) {
            if seen.insert(item.name.to_lowercase()) {
                out.push(item);
            }
        }
    }
}

pub fn scan() -> Vec<AppItem> {
    let mut items = Vec::new();
    let mut seen = HashSet::new();

    if let Some(home) = dirs::home_dir() {
        scan_dir(&home.join("Desktop"), "desktop", "desktop", &mut seen, &mut items);
        scan_dir(
            &home.join(".local/share/applications"),
            "start",
            "tool",
            &mut seen,
            &mut items,
        );
    }
    scan_dir(
        Path::new("/usr/share/applications"),
        "system",
        "system",
        &mut seen,
        &mut items,
    );
    scan_dir(
        Path::new("/var/lib/snapd/desktop/applications"),
        "system",
        "tool",
        &mut seen,
        &mut items,
    );
    scan_dir(
        Path::new("/var/lib/flatpak/exports/share/applications"),
        "system",
        "tool",
        &mut seen,
        &mut items,
    );
    items
}

pub fn launch(target: &str, _launch_kind: &str) -> Result<(), String> {
    Command::new("sh")
        .args(["-c", &format!("nohup {} >/dev/null 2>&1 &", target)])
        .spawn()
        .map_err(|e| format!("启动失败: {}", e))?;
    Ok(())
}

pub fn open_location(target: &str) -> Result<(), String> {
    let first = target.split_whitespace().next().unwrap_or(target);
    Command::new("xdg-open")
        .arg(first)
        .spawn()
        .map_err(|e| format!("打开位置失败: {}", e))?;
    Ok(())
}
