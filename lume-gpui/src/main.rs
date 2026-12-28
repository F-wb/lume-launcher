use serde::{Deserialize, Serialize};

/// 借鉴 Arke & Argus 的完整配置模型（可扩展至 GPUI 原生渲染层）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LumeGpuiConfig {
    pub theme: String,
    pub icon_style: String,
    pub hotkey: String,
    pub autostart: bool,
    pub hide_on_blur: bool,
    pub follow_cursor_monitor: bool,
    pub skip_fullscreen_apps: bool,
    pub update_channel: String,
    pub auto_check_update: bool,
    pub show_source_dots: bool,
}

impl Default for LumeGpuiConfig {
    fn default() -> Self {
        Self {
            theme: "aurora".into(),
            icon_style: "native".into(),
            hotkey: "Alt+D".into(),
            autostart: false,
            hide_on_blur: true,
            follow_cursor_monitor: true,
            skip_fullscreen_apps: true,
            update_channel: "stable".into(),
            auto_check_update: true,
            show_source_dots: false,
        }
    }
}

fn main() {
    let cfg = LumeGpuiConfig::default();
    println!(
        "Lume GPUI scaffold ready. Default config: {}",
        serde_json::to_string_pretty(&cfg).unwrap_or_default()
    );
}
