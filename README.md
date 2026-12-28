<div align="center">

# ✦ Lume

**`1.39 MB` 极致轻量、满帧丝滑的跨平台桌面与全局应用启动器**

按下 **`Alt + D`**（macOS **`⌥ + D`**）瞬间唤起，一屏聚合桌面、开始菜单、Chrome/Edge Web 应用、UWP 商店与系统工具

<p>
  <a href="https://github.com/F-wb/lume-launcher/releases/latest"><b>⬇ 立即下载安装包（推荐）</b></a> ·
  <a href="#界面预览">界面预览</a> ·
  <a href="#功能选项与自定义">功能选项</a> ·
  <a href="#如何使用">如何使用</a> ·
  <a href="#核心性能指标">性能指标</a>
</p>

![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-5eead4?style=flat-square)
![Installer](https://img.shields.io/badge/Windows%20Setup-1.39%20MB-818cf8?style=flat-square)
![Refresh Rate](https://img.shields.io/badge/Refresh%20Rate-60~320Hz%20VSync-38bdf8?style=flat-square)
![Engine](https://img.shields.io/badge/Engine-Tauri%20v2%20%2B%20Rust-f59e0b?style=flat-square)

</div>

---

## 界面预览

> 以下均为 **Windows 真机实拍截图**（203 个本机真实应用 + 128/256px 原生 ARGB 高清透明图标，零占位图、零黑块）。

### 主界面 · 极光液态（Aurora Glass）+ 原生高清
![Lume 极光液态主界面](.github/assets/home-aurora.png)

### 主题搭配对比（4 套动态主题 × 4 种图标风格 = 16 种自由组合）

| 冰晶霜白（Crystal Frost）+ macOS 拟物 | 曜石流金（Obsidian Ember）+ 3D 浮雕 |
| :---: | :---: |
| ![Lume 冰晶霜白主题](.github/assets/home-frost.png) | ![Lume 曜石流金主题](.github/assets/theme-ember.png) |

---

## 功能选项与自定义

点击右下角 **「自定义排版」** 展开侧滑设置面板，所有修改 **实时生效并自动保存**：

![Lume 自定义排版与功能选项面板](.github/assets/settings-panel.png)

- **外观搭配**：`极光液态 / 曜石流金 / 冰晶霜白 / 棱镜霓虹` × `原生高清 / Fluent 3D / macOS 拟物 / 3D 浮雕`
- **自由排版**：每行列数、图标大小、横向/纵向间距、面板圆角、毛玻璃浓度、`1 行 / 2 行` 标题（告别文字截断）
- **排序与整理**：点击 **「编辑排序」** 拖拽调整顺序，悬停图标点击 `★` 置顶到常用或 `✕` 隐藏
- **系统与体验**：
  - **单实例运行**：重复启动自动唤起并聚焦已有窗口，绝不多开进程占内存
  - **开机自启动**：一键开关（Windows 原生注册表）
  - **失焦自动收起**：点击窗口外自动隐藏到系统托盘
  - **自动检查更新**：启动静默 & 托盘/面板一键检查 GitHub Releases 新版
  - **来源角标圆点**：可一键开关右下角来源提示圆点

---

## 推荐安装方式（开箱即用）

> **强烈推荐直接从 [GitHub Releases](https://github.com/F-wb/lume-launcher/releases/latest) 下载安装包一键安装，无需配置任何开发环境。**

| 系统 | 推荐下载 | 说明 |
| :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **`Lume_x64-setup.exe`**（仅 `1.39 MB`） | 推荐安装器，支持直接覆盖升级；也提供绿色版 `Lume.exe` + `WebView2Loader.dll` |
| **macOS (Apple Silicon)** | **`Lume_aarch64.dmg`** | 拖入 Applications 即可使用 |
| **Linux (x64)** | **`Lume_amd64.deb`** / **`.AppImage`** | 兼容 Ubuntu / Debian / Arch 等主流发行版 |

---

## 如何使用

1. **安装并启动**：双击安装包完成安装后运行 Lume，它会常驻在系统托盘。
2. **随时唤起**：在任意界面按下 **`Alt + D`**（macOS 按 **`⌥ + D`**）即可瞬间弹出并自动聚焦搜索框。
3. **搜索与启动**：直接输入应用名、英文模糊词，或 **中文拼音首字母**（如 `wx` → 微信、`jsq` → 计算器、`zd` → 终端），用方向键选择后按 **`Enter`** 启动。

### 快捷键速查

| 快捷键 | 功能 |
| :--- | :--- |
| `Alt + D` / `⌥ + D` | 全局唤起 / 收起 Lume（被其他窗口遮挡时一次必弹） |
| `↑` `↓` `←` `→` | 磁吸弹簧焦点框快速选择应用 |
| `Enter` | 启动当前选中应用并自动收起 |
| `Esc` | 清空搜索词；搜索框为空时隐藏到托盘 |
| 右键系统托盘图标 | 打开 Lume / 重新扫描应用 / 检查更新 / 退出 |

---

## 核心性能指标

| 指标 | Lume（Rust + Tauri v2） | 传统 Electron 启动器 |
| :--- | :--- | :--- |
| **安装包体积** | **`1.39 MB`**（Windows NSIS） | 80 ~ 150 MB |
| **常驻内存占用** | **~35–45 MB**（单实例 + 系统 WebView） | 180 ~ 350 MB |
| **后台闲置 CPU** | **`0%`**（事件驱动，无轮询空转） | 1% ~ 5% |
| **刷新率上限** | **原生跟随屏幕 VSync（60 / 120 / 144 / 240 / 300 / 320 Hz）** | 常受重绘卡顿影响 |
| **应用图标精度** | **`128×128` / `256×256` 原生 32-bit ARGB 高清透明图** | 常见 32×32 模糊图标 |
| **全应用覆盖** | 桌面 + 开始菜单 + Chrome/Edge PWA + `shell:AppsFolder` + 系统工具 | 常见漏扫 UWP/PWA |

---

## 开发者本地构建（可选）

```bash
npm install
npm run dev     # 开发调试
npm run build   # 构建当前平台安装包
```
