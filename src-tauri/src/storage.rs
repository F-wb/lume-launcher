use crate::model::{AppConfig, AppItem};
use std::fs;
use std::path::PathBuf;

pub fn app_data_dir() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("Lume");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn icons_cache_dir() -> PathBuf {
    let dir = dirs::cache_dir()
        .unwrap_or_else(app_data_dir)
        .join("Lume")
        .join("icons");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn config_path() -> PathBuf {
    app_data_dir().join("config.json")
}

fn apps_cache_path() -> PathBuf {
    app_data_dir().join("apps_cache.json")
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_path();
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&tmp, json).map_err(|e| e.to_string())?;
    fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn load_apps_cache() -> Option<Vec<AppItem>> {
    let text = fs::read_to_string(apps_cache_path()).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_apps_cache(items: &[AppItem]) {
    if let Ok(json) = serde_json::to_string(items) {
        let _ = fs::write(apps_cache_path(), json);
    }
}
