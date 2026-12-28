# Lume — 跨平台极轻量桌面与全局应用启动器

> 基于 **Tauri v2 + Rust**，一套代码同时适配 **Windows（`.exe` / `.msi`）** 与 **macOS（`.app` / `.dmg`）**。

## 已实现功能

- **全局热键唤起/收起**：Windows **`Alt+D`** / macOS **`⌥D`**，常驻系统托盘（支持打开、重新扫描、退出）。
- **跨平台全应用扫描 + 智能去重**：
  - **Windows**：用户/公共桌面 + 开始菜单 + `shell:AppsFolder`（UWP / 微软商店 / 系统应用）+ 经典系统工具（控制面板、设备管理器、任务管理器、服务、注册表等）+ 原生高清 PNG 图标缓存。
  - **macOS**：`/Applications` + `/System/Applications` + `Utilities` + `~/Applications` + `~/Desktop`，通过系统 `sips` 提取 `.icns` 高清透明 PNG。
- **4 套动态主题 × 4 种图标风格（16 种自由搭配）**：
  - 动态主题：`极光液态` / `曜石流金` / `冰晶霜白` / `棱镜霓虹`
  - 图标风格：`原生高清` / `Fluent 3D` / `macOS 拟物` / `3D 浮雕`
- **高刷微动画与光学等大**：Fluent Reveal 光标聚光、磁吸弹簧焦点框、错峰弹性入场、光学视觉面积配平。
- **自定义排版与持久化**：列数、图标大小、横向/纵向间距、圆角、毛玻璃浓度、`1/2` 行标题、拖拽排序、置顶/隐藏，自动保存至本地 `config.json`。
- **双模式前端**：真机运行自动调用 Rust 原生接口扫描本机应用；直接双击 `ui/index.html` 或 `prototype/index.html` 也可在浏览器里完整预览交互。

## 目录结构

```text
.
├── package.json                  # Tauri CLI 配置
├── ui/index.html                 # 生产级前端（自动适配 Tauri 真机与浏览器预览）
├── prototype/index.html          # 定稿交互原型（独立保留）
├── src-tauri/
│   ├── Cargo.toml                # Rust 依赖与 Release 瘦身优化（LTO + strip）
│   ├── tauri.conf.json           # 窗口、托盘、Windows NSIS & macOS DMG 打包配置
│   ├── icons/                    # icon.png / icon.ico
│   └── src/
│       ├── main.rs / lib.rs      # 入口、全局热键、托盘、命令路由
│       ├── model.rs / storage.rs # 数据模型与本地 JSON 原子保存
│       └── scanner/
│           ├── mod.rs            # 拼音索引与去重
│           ├── windows.rs        # Windows 扫描、图标提取与启动
│           └── macos.rs          # macOS 扫描、图标提取与启动
└── .github/workflows/build.yml   # GitHub Actions 双平台自动构建
```

## 构建 Windows `.exe`（本地）

当前环境已安装 `Node.js` 与 `Git`，只需补装 **Rust** 即可编译：

```powershell
# 1. 安装 Rust（安装完成后重启终端）
winget install Rustlang.Rustup

# 2. 安装 Tauri CLI
npm install

# 3. 本地开发运行
npm run dev

# 4. 打包 Windows .exe / 安装包（产物在 src-tauri/target/release/）
npm run build
```

> 首次编译 Rust 需要安装 **Visual Studio Build Tools**（勾选「使用 C++ 的桌面开发」）。

## 构建 macOS `.app` / `.dmg`

- **有 Mac 电脑**：拉取仓库后执行 `npm install && npm run build`，产物在 `src-tauri/target/release/bundle/dmg/`。
- **没有 Mac 电脑（推荐）**：把本仓库推送到 GitHub，`.github/workflows/build.yml` 会自动在 **`windows-latest`** 和 **`macos-latest`** 双平台并发编译，完成后在 GitHub Releases 草稿里直接下载 **Windows `.exe` 和 macOS `.dmg`**。
