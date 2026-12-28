<div align="center">

# ✦ Lume

**极致轻量、满帧丝滑的跨平台桌面与全局应用启动器**

按下 **`Alt + D`**（macOS **`⌥ + D`**）瞬间唤起，一屏聚合桌面、开始菜单、UWP 商店与系统工具

<p>
  <a href="https://github.com/F-wb/lume-launcher/releases/latest"><b>立即下载安装包（推荐）</b></a> ·
  <a href="#核心性能指标">性能指标</a> ·
  <a href="#视觉与主题搭配">主题搭配</a> ·
  <a href="#跨平台支持">跨平台支持</a>
</p>

![Platform](https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-5eead4?style=flat-square)
![Installer](https://img.shields.io/badge/Windows%20Setup-1.37%20MB-818cf8?style=flat-square)
![Refresh Rate](https://img.shields.io/badge/Refresh%20Rate-60~320Hz%20VSync-38bdf8?style=flat-square)
![Engine](https://img.shields.io/badge/Engine-Tauri%20v2%20%2B%20Rust-f59e0b?style=flat-square)

</div>

---

## 为什么选择 Lume？

受够了传统启动器动辄 100~300 MB 内存、扫描漏应用、图标发虚、高刷屏掉帧？**Lume** 为极致效率与视觉质感而生：

### 核心性能指标

| 指标 | Lume（Rust + Tauri v2） | 传统 Electron 启动器 |
| :--- | :--- | :--- |
| **安装包体积** | **`1.37 MB`**（Windows NSIS） | 80 ~ 150 MB |
| **常驻内存占用** | **~35–45 MB**（含系统 WebView） | 180 ~ 350 MB |
| **后台闲置 CPU** | **`0%`**（事件驱动，无轮询空转） | 1% ~ 5% |
| **刷新率上限** | **原生跟随屏幕 VSync（60 / 120 / 144 / 240 / 300 / 320 Hz）** | 常受重绘卡顿影响 |
| **应用图标精度** | **`128×128` / `256×256` 原生 ARGB 高清透明图** | 常见 32×32 模糊图标 |
| **唤起响应** | **常驻托盘 + 本地缓存秒开，自动聚焦搜索框** | 冷启动明显延迟 |

---

## 推荐安装方式（开箱即用）

> **强烈推荐普通用户直接从 [GitHub Releases](https://github.com/F-wb/lume-launcher/releases/latest) 下载对应系统的安装包一键安装，无需配置任何开发环境。**

| 系统 | 推荐下载 | 说明 |
| :--- | :--- | :--- |
| **Windows 10 / 11 (x64)** | **`Lume_x64-setup.exe`**（仅 `1.37 MB`） | 推荐安装器，自动配置依赖与快捷方式；也提供绿色免安装版 `Lume.exe` + `WebView2Loader.dll` |
| **macOS (Apple Silicon)** | **`Lume_aarch64.dmg`** | 拖入 Applications 即可使用，快捷键 **`⌥ + D`** |
| **Linux (x64)** | **`Lume_amd64.deb`** / **`.AppImage`** | 兼容 Ubuntu / Debian / Arch 等主流发行版 |

---

## 视觉与主题搭配（16 种自由组合）

打开右下角 **「自定义排版」**，即可实时切换并自动保存：

- **4 套动态主题**
  - **极光液态（Aurora Glass）**：深空曜石底 + 缓缓流动的青蓝/靛紫极光
  - **曜石流金（Obsidian Ember）**：黑曜石底 + 克制的琥珀香槟金呼吸光晕
  - **冰晶霜白（Crystal Frost）**：通透浅色毛玻璃，白天办公清爽锐利
  - **棱镜霓虹（Prism Mesh）**：深海紫青 + 玫红棱镜流光
- **4 种图标风格**
  - **原生高清**：无额外底框，100% 还原透明轮廓
  - **Fluent 3D**：微软立体黏土质感，饱满圆润
  - **macOS 拟物**：超椭圆（Squircle）微立体玻璃徽章
  - **3D 浮雕**：深透底座 + 随主题色散发的彩色背光折射
- **高刷微动画**：Fluent Reveal 光标聚光、磁吸弹簧焦点框、错峰弹性入场、底部实时屏幕刷新率（`Hz`）显示。

---

## 跨平台全应用扫描

- **Windows**：用户桌面 + 公共桌面 + 开始菜单 + **`shell:AppsFolder`（UWP / 微软商店 / 系统工具）** + Chrome/Edge Web 应用（自动解析 `IconLocation` 还原真实高清图标）+ 经典系统工具（控制面板、设备管理器、任务管理器、服务、注册表等）。
- **macOS**：`/Applications` + `/System/Applications` + `Utilities` + `~/Applications` + `~/Desktop`，自动提取 `.icns` 高清透明图标。
- **Linux**：`~/Desktop` + `~/.local/share/applications` + `/usr/share/applications` + Snap + Flatpak `.desktop` 应用与 PNG/SVG 图标。
- **极速搜索**：支持英文模糊匹配 + **中文全拼 / 拼音首字母秒搜**（如 `wx` → 微信、`jsq` → 计算器、`zd` → 终端），`↑↓←→` 磁吸选择、`Enter` 一键启动。

---

## 开发者本地构建（可选）

```bash
npm install
npm run dev     # 开发调试
npm run build   # 构建当前平台安装包
```
