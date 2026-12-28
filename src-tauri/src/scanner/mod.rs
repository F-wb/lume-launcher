use crate::model::AppItem;
use pinyin::ToPinyin;
use std::collections::HashSet;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "linux")]
mod linux;

/// 生成中文全拼与首字母索引，支持 `wx` / `weixin` / `jsq` 秒搜
pub fn build_pinyin(name: &str) -> String {
    let mut full = String::new();
    let mut initials = String::new();
    for ch in name.chars() {
        if let Some(py) = ch.to_pinyin() {
            let p = py.plain();
            full.push_str(p);
            if let Some(first) = p.chars().next() {
                initials.push(first);
            }
        } else if ch.is_alphanumeric() {
            let lc = ch.to_lowercase().to_string();
            full.push_str(&lc);
            initials.push_str(&lc);
        }
    }
    format!("{} {}", full, initials).trim().to_string()
}

pub fn scan_all_apps() -> Vec<AppItem> {
    #[cfg(target_os = "windows")]
    let raw = windows::scan();

    #[cfg(target_os = "macos")]
    let raw = macos::scan();

    #[cfg(target_os = "linux")]
    let raw = linux::scan();

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    let raw: Vec<AppItem> = Vec::new();

    // 智能去重：优先按 id / target 去重，避免桌面与开始菜单重复展示
    let mut seen = HashSet::new();
    let mut deduped = Vec::with_capacity(raw.len());
    for item in raw {
        let key = item.id.to_lowercase();
        if seen.insert(key) {
            deduped.push(item);
        }
    }
    deduped
}

pub fn launch(target: &str, launch_kind: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    return windows::launch(target, launch_kind);

    #[cfg(target_os = "macos")]
    return macos::launch(target, launch_kind);

    #[cfg(target_os = "linux")]
    return linux::launch(target, launch_kind);

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = (target, launch_kind);
        Err("当前平台暂不支持启动".to_string())
    }
}

pub fn open_location(target: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    return windows::open_location(target);

    #[cfg(target_os = "macos")]
    return macos::open_location(target);

    #[cfg(target_os = "linux")]
    return linux::open_location(target);

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = target;
        Err("当前平台暂不支持打开所在位置".to_string())
    }
}
