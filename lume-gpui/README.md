# Lume GPUI（极客纯原生 GPU 版蓝图）

> 对标 **[Koimsurai/Arke](https://github.com/Koimsurai/Arke)**（29k ★）与 **[Ray-lea/Argus](https://github.com/Ray-lea/Argus)**（40k ★）的 **纯 Rust + GPUI** 路线。

## 为什么单独保留 `lume-gpui/`？

| 维度 | `Lume` 主线（Tauri v2，`v0.4.0`） | `Lume GPUI`（纯原生 GPU 极客版） |
| :--- | :--- | :--- |
| **渲染引擎** | 系统 WebView2 / WKWebView / WebKitGTK | **GPUI（Direct3D 11 / Metal / Vulkan）** |
| **安装包体积** | **`1.37 MB`**（极轻量） | `~35–65 MB`（内置 GPU 渲染器与字体） |
| **高刷与锐利度** | 跟随 VSync（60~320Hz） | **原生显卡直绘，1K 屏字形/图标刀割般锐利** |
| **外部 DLL** | 需要 `WebView2Loader.dll` | **零外部依赖，真·单文件 EXE** |
| **开发迭代速度** | 极快（HTML/CSS 16 种主题秒改） | 偏慢（全部 UI 用 Rust 写，编译需较久） |

## 借鉴自 Arke & Argus 的核心设计

1. **永不阻塞 UI 线程**（Arke）：文件扫描、图标解码、缩略图生成、排序全部在后台线程池完成，UI 线程只渲染最新快照。
2. **原生 `windows` crate 替代外部进程**（Arke / Argus）：直接调用 `SHCreateItemFromParsingName` + `IShellItemImageFactory` + `GetDIBits` 提取 32-bit ARGB 高清图标，全量扫描压至 **< 200ms**。
3. **独立 `update` 模块 + 签名校验**（Argus `crates/argus-update`）：检查 GitHub Releases 最新版本、下载校验签名、无缝替换并重启。
4. **单实例 + 覆盖升级免卸载**（Arke / Argus）：启动时获取系统命名互斥锁，重复启动直接唤起已有窗口；安装器升级前自动关闭旧进程。
5. **推荐借鉴的高级设置项**：
   - `appearance`: 主题、图标风格、圆角、毛玻璃浓度、来源圆点开关
   - `behavior`: 开机自启动、失焦自动收起、全屏游戏免打扰、多显示器跟随鼠标
   - `updates`: 自动检查更新、更新通道（Stable / Beta）、一键检查与回滚
   - `storage`: 一键打开配置目录、导出/导入 `config.json`、清空图标缓存重扫
   - `hotkey`: 自定义唤起热键录制（默认 `Alt+D` / `⌥D`）

## 下一步启用 GPUI 构建

由于 `gpui`（`gpui-pre`）在 Windows 上依赖完整的 **MSVC + Windows SDK** 编译 `d3d11` 着色器，请在具备 `VS Build Tools (C++ 桌面开发)` 的环境下取消 `Cargo.toml` 中的依赖注释并执行 `cargo run --release`。
