use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppItem {
    pub id: String,
    pub name: String,
    pub target: String,
    /// 来源: "desktop" | "system" | "start"
    pub source: String,
    /// 分类标签: "desktop" | "system" | "tool"
    pub tabs: Vec<String>,
    /// 预计算的拼音全拼与首字母（用于秒搜）
    pub pinyin: String,
    /// 启动类型: "path" | "aumid" | "command" | "mac_app"
    pub launch_kind: String,
    /// base64 PNG 数据 URL（原生高清透明图标），缺失时前端回退内置矢量图标
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_data: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GridSettings {
    pub columns: u32,
    pub icon_size: u32,
    pub gap_x: u32,
    pub gap_y: u32,
    pub radius: u32,
    pub alpha: u32,
    pub label_lines: u32,
}

impl Default for GridSettings {
    fn default() -> Self {
        Self {
            columns: 10,
            icon_size: 52,
            gap_x: 12,
            gap_y: 16,
            radius: 24,
            alpha: 64,
            label_lines: 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub version: u32,
    pub theme: String,
    pub icon_style: String,
    pub grid: GridSettings,
    pub pinned_ids: Vec<String>,
    pub hidden_ids: Vec<String>,
    pub custom_order: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            theme: "aurora".to_string(),
            icon_style: "native".to_string(),
            grid: GridSettings::default(),
            pinned_ids: Vec::new(),
            hidden_ids: Vec::new(),
            custom_order: Vec::new(),
        }
    }
}
