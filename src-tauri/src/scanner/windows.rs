use crate::model::AppItem;
use crate::scanner::build_pinyin;
use crate::storage::icons_cache_dir;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use std::collections::HashSet;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x08000000;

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

fn hd_icons_dir() -> PathBuf {
    let dir = icons_cache_dir().join("v4_clean");
    let _ = fs::create_dir_all(&dir);
    dir
}

/// 过滤掉没有自定义 IconFile 的 SDK 文档/网页 `.url` 快捷方式（避免出现默认白纸图标）
fn url_has_icon(path: &Path) -> bool {
    let Ok(text) = fs::read_to_string(path) else {
        return false;
    };
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("IconFile=") {
            return !rest.trim().is_empty();
        }
    }
    false
}

/// 递归扫描目录下的 .lnk / .url / .exe
fn walk_shortcuts(dir: &Path, max_depth: usize, out: &mut Vec<PathBuf>) {
    if max_depth == 0 || !dir.exists() {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_shortcuts(&path, max_depth - 1, out);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            let ext_low = ext.to_lowercase();
            if matches!(ext_low.as_str(), "lnk" | "exe") {
                out.push(path);
            } else if ext_low == "url" && url_has_icon(&path) {
                out.push(path);
            }
        }
    }
}

/// 通过 PowerShell + Shell.Application 枚举 shell:AppsFolder（补全 UWP / 微软商店 / 系统原生应用）
fn scan_apps_folder() -> Vec<AppItem> {
    let ps_script = r#"
$OutputEncoding = [System.Text.Encoding]::UTF8
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$shell = New-Object -ComObject Shell.Application
$folder = $shell.NameSpace('shell:AppsFolder')
$items = @()
foreach ($item in $folder.Items()) {
    $name = $item.Name
    $id = $item.Path
    if ($name -and $id) {
        $items += [PSCustomObject]@{ name = $name; id = $id }
    }
}
$items | ConvertTo-Json -Compress
"#;

    let output = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps_script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();

    let Ok(out) = output else {
        return Vec::new();
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let Ok(val) = serde_json::from_str::<serde_json::Value>(text.trim()) else {
        return Vec::new();
    };

    let arr = match val {
        serde_json::Value::Array(a) => a,
        obj @ serde_json::Value::Object(_) => vec![obj],
        _ => Vec::new(),
    };

    let mut result = Vec::new();
    for entry in arr {
        let name = entry
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let aumid = entry
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        if name.is_empty() || aumid.is_empty() {
            continue;
        }
        let nl = name.to_lowercase();
        if nl.contains("uninstall") || nl.contains("卸载") {
            continue;
        }
        result.push(AppItem {
            id: format!("aumid:{}", aumid.to_lowercase()),
            name: name.to_string(),
            target: aumid.to_string(),
            source: "system".to_string(),
            tabs: vec!["system".to_string()],
            pinyin: build_pinyin(name),
            launch_kind: "aumid".to_string(),
            icon_data: None,
        });
    }
    result
}

/// 高清原生图标批量提取（256x256 级）：
/// - 对 `.lnk` 优先读取 `IconLocation`（彻底修复 Chrome / Edge Web 应用变成默认蓝色窗口图标！）
/// - 对 `.ico` 直接按最大分辨率帧导出（128px/256px，告别 32x32 糊图）
/// - 对 `.exe` / `.dll` 使用 `IShellItemImageFactory::GetImage(128x128)` 提取真高清原图
fn extract_icons_batch(paths: &[PathBuf]) {
    if paths.is_empty() {
        return;
    }
    let cache_dir = hd_icons_dir();
    let mut pairs: Vec<(String, String)> = Vec::new();
    for p in paths {
        let s = p.to_string_lossy().to_string();
        let out_file = cache_dir.join(format!("{}.png", stable_hash(&s)));
        if !out_file.exists() {
            pairs.push((s, out_file.to_string_lossy().to_string()));
        }
    }
    if pairs.is_empty() {
        return;
    }

    let chunk = &pairs[..pairs.len().min(400)];
    let payload = serde_json::to_string(chunk).unwrap_or_default();
    let tmp_json = cache_dir.join(format!("_batch_hd_{}.json", std::process::id()));
    if fs::write(&tmp_json, payload).is_err() {
        return;
    }

    let script = format!(
        r#"
Add-Type -AssemblyName System.Drawing

$code = @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;

public static class ShellIconHD {{
    [StructLayout(LayoutKind.Sequential)]
    public struct SIZE {{ public int cx; public int cy; }}

    [ComImport]
    [Guid("bcc18b79-ba16-442f-80c4-8a59c30c463b")]
    [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IShellItemImageFactory {{
        void GetImage(SIZE size, int flags, out IntPtr phbm);
    }}

    [DllImport("shell32.dll", CharSet = CharSet.Unicode, PreserveSig = false)]
    static extern void SHCreateItemFromParsingName(
        string pszPath,
        IntPtr pbc,
        [MarshalAs(UnmanagedType.LPStruct)] Guid riid,
        out IShellItemImageFactory ppv
    );

    [StructLayout(LayoutKind.Sequential)]
    public struct BITMAP {{
        public int bmType;
        public int bmWidth;
        public int bmHeight;
        public int bmWidthBytes;
        public ushort bmPlanes;
        public ushort bmBitsPixel;
        public IntPtr bmBits;
    }}

    [StructLayout(LayoutKind.Sequential)]
    public struct BITMAPINFOHEADER {{
        public uint biSize;
        public int biWidth;
        public int biHeight;
        public ushort biPlanes;
        public ushort biBitCount;
        public uint biCompression;
        public uint biSizeImage;
        public int biXPelsPerMeter;
        public int biYPelsPerMeter;
        public uint biClrUsed;
        public uint biClrImportant;
    }}

    [DllImport("gdi32.dll")]
    static extern int GetObject(IntPtr hgdiobj, int cbBuffer, out BITMAP lpvObject);

    [DllImport("gdi32.dll")]
    static extern IntPtr CreateCompatibleDC(IntPtr hdc);

    [DllImport("gdi32.dll")]
    static extern bool DeleteDC(IntPtr hdc);

    [DllImport("gdi32.dll")]
    static extern int GetDIBits(IntPtr hdc, IntPtr hbmp, uint uStartScan, uint cScanLines, byte[] lpvBits, ref BITMAPINFOHEADER lpbmi, uint uUsage);

    [DllImport("gdi32.dll")]
    static extern bool DeleteObject(IntPtr hObject);

    public static Bitmap GetHighResBitmap(string path, int size) {{
        try {{
            Guid guid = new Guid("bcc18b79-ba16-442f-80c4-8a59c30c463b");
            IShellItemImageFactory factory;
            SHCreateItemFromParsingName(path, IntPtr.Zero, guid, out factory);
            IntPtr hBitmap;
            factory.GetImage(new SIZE {{ cx = size, cy = size }}, 0x00000004 /* SIIGBF_ICONONLY */, out hBitmap);
            if (hBitmap != IntPtr.Zero) {{
                try {{
                    BITMAP bm;
                    if (GetObject(hBitmap, Marshal.SizeOf(typeof(BITMAP)), out bm) != 0 && bm.bmWidth > 0 && bm.bmHeight != 0) {{
                        int w = bm.bmWidth;
                        int h = Math.Abs(bm.bmHeight);
                        BITMAPINFOHEADER bmi = new BITMAPINFOHEADER();
                        bmi.biSize = (uint)Marshal.SizeOf(typeof(BITMAPINFOHEADER));
                        bmi.biWidth = w;
                        bmi.biHeight = -h; // 强制 top-down BGRA，绝不上下颠倒
                        bmi.biPlanes = 1;
                        bmi.biBitCount = 32;
                        bmi.biCompression = 0;
                        byte[] pixels = new byte[w * h * 4];
                        IntPtr hdc = CreateCompatibleDC(IntPtr.Zero);
                        try {{
                            int copied = GetDIBits(hdc, hBitmap, 0, (uint)h, pixels, ref bmi, 0);
                            if (copied > 0) {{
                                Bitmap argb = new Bitmap(w, h, System.Drawing.Imaging.PixelFormat.Format32bppArgb);
                                var rect = new Rectangle(0, 0, w, h);
                                var data = argb.LockBits(rect, System.Drawing.Imaging.ImageLockMode.WriteOnly, System.Drawing.Imaging.PixelFormat.Format32bppArgb);
                                try {{
                                    Marshal.Copy(pixels, 0, data.Scan0, pixels.Length);
                                }} finally {{
                                    argb.UnlockBits(data);
                                }}
                                return argb;
                            }}
                        }} finally {{
                            DeleteDC(hdc);
                        }}
                    }}
                    return Bitmap.FromHbitmap(hBitmap);
                }} finally {{
                    DeleteObject(hBitmap);
                }}
            }}
        }} catch {{}}
        return null;
    }}
}}
'@

try {{ Add-Type -TypeDefinition $code -ReferencedAssemblies System.Drawing }} catch {{}}

$wsh = New-Object -ComObject WScript.Shell
$pairs = Get-Content -Raw -Encoding UTF8 '{}' | ConvertFrom-Json

foreach ($pair in $pairs) {{
    try {{
        $src = $pair[0]
        $dst = $pair[1]
        $iconPath = $null
        $targetPath = $src

        if ($src.ToLower().EndsWith('.lnk')) {{
            $sc = $wsh.CreateShortcut($src)
            if ($sc.IconLocation) {{
                $rawLoc = $sc.IconLocation.Split(',')[0].Trim().Trim('"')
                $rawLoc = [System.Environment]::ExpandEnvironmentVariables($rawLoc)
                $ext = [System.IO.Path]::GetExtension($rawLoc).ToLower()
                # 忽略 MSI 安装器生成的无扩展名缓存图标（如 ...\Installer\{{...}}\KiriIcon），改为从 TargetPath 提取真高清图标
                $isMsiBlob = ($rawLoc -match '\\Microsoft\\Installer\\') -and ([string]::IsNullOrEmpty($ext))
                if ($rawLoc -and (-not $isMsiBlob) -and (Test-Path $rawLoc)) {{
                    $iconPath = $rawLoc
                }}
            }}
            if ($sc.TargetPath -and (Test-Path $sc.TargetPath)) {{
                $targetPath = $sc.TargetPath
            }}
        }}

        $saved = $false

        # 1. Chrome/Edge PWA 或显式指定 .ico 文件：尝试提取 256x256（失败不中止，继续走步骤 2/3）
        if ($iconPath -and $iconPath.ToLower().EndsWith('.ico')) {{
            try {{
                $ico = New-Object System.Drawing.Icon($iconPath, (New-Object System.Drawing.Size(256, 256)))
                $bmp = $ico.ToBitmap()
                $bmp.Save($dst, [System.Drawing.Imaging.ImageFormat]::Png)
                $bmp.Dispose()
                $ico.Dispose()
                if ((Test-Path $dst) -and ((Get-Item $dst).Length -gt 0)) {{
                    $saved = $true
                }}
            }} catch {{
                $saved = $false
            }}
        }}

        # 0. shell:AppsFolder\... 虚拟项（UWP / 系统应用 / 控制面板 / 文件资源管理器等）：直接用 IShellItemImageFactory
        if (-not $saved -and $src.StartsWith('shell:AppsFolder\', [System.StringComparison]::OrdinalIgnoreCase)) {{
            $bmp = [ShellIconHD]::GetHighResBitmap($src, 128)
            if ($bmp -ne $null) {{
                $bmp.Save($dst, [System.Drawing.Imaging.ImageFormat]::Png)
                $bmp.Dispose()
                $saved = $true
            }}
        }}

        # 2. 尝试 IShellItemImageFactory 抓取 128x128 高清透明原图（先试 iconPath，再试 src，再试 targetPath）
        if (-not $saved) {{
            foreach ($cand in @($iconPath, $src, $targetPath)) {{
                if ($cand -and (Test-Path $cand)) {{
                    $bmp = [ShellIconHD]::GetHighResBitmap($cand, 128)
                    if ($bmp -ne $null) {{
                        $bmp.Save($dst, [System.Drawing.Imaging.ImageFormat]::Png)
                        $bmp.Dispose()
                        $saved = $true
                        break
                    }}
                }}
            }}
        }}

        # 3. 最后兜底：ExtractAssociatedIcon（依次尝试 iconPath、src、targetPath）
        if (-not $saved) {{
            foreach ($fb in @($iconPath, $targetPath, $src)) {{
                if ($fb -and (Test-Path $fb)) {{
                    try {{
                        $icon = [System.Drawing.Icon]::ExtractAssociatedIcon($fb)
                        if ($icon) {{
                            $bmp = $icon.ToBitmap()
                            $bmp.Save($dst, [System.Drawing.Imaging.ImageFormat]::Png)
                            $bmp.Dispose()
                            $icon.Dispose()
                            $saved = $true
                            break
                        }}
                    }} catch {{}}
                }}
            }}
        }}
    }} catch {{}}
}}
"#,
        tmp_json.to_string_lossy().replace('\'', "''")
    );

    let _ = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    let _ = fs::remove_file(&tmp_json);
}

fn builtin_system_tools() -> Vec<AppItem> {
    let defs = [
        ("控制面板", "control.exe"),
        ("设备管理器", "devmgmt.msc"),
        ("任务管理器", "taskmgr.exe"),
        ("系统服务", "services.msc"),
        ("注册表编辑器", "regedit.exe"),
        ("磁盘管理", "diskmgmt.msc"),
        ("网络连接", "ncpa.cpl"),
        ("系统属性", "sysdm.cpl"),
    ];
    defs.iter()
        .map(|(name, cmd)| AppItem {
            id: format!("sys:{}", cmd),
            name: (*name).to_string(),
            target: (*cmd).to_string(),
            source: "system".to_string(),
            tabs: vec!["system".to_string(), "tool".to_string()],
            pinyin: build_pinyin(name),
            launch_kind: "command".to_string(),
            icon_data: None,
        })
        .collect()
}

pub fn scan() -> Vec<AppItem> {
    let mut items = Vec::new();
    let mut seen_names = HashSet::new();
    let cache_dir = hd_icons_dir();

    // 1. 用户桌面 + 公共桌面
    let mut desktop_files = Vec::new();
    if let Some(d) = dirs::desktop_dir() {
        walk_shortcuts(&d, 1, &mut desktop_files);
    }
    let public_desktop = PathBuf::from(r"C:\Users\Public\Desktop");
    walk_shortcuts(&public_desktop, 1, &mut desktop_files);

    // 2. 用户 + 公共开始菜单
    let mut start_files = Vec::new();
    if let Ok(appdata) = std::env::var("APPDATA") {
        walk_shortcuts(
            &PathBuf::from(appdata).join(r"Microsoft\Windows\Start Menu\Programs"),
            3,
            &mut start_files,
        );
    }
    walk_shortcuts(
        &PathBuf::from(r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs"),
        3,
        &mut start_files,
    );

    // 批量提取高清原图（包含 Chrome PWA IconLocation 修正）
    let mut all_paths = Vec::with_capacity(desktop_files.len() + start_files.len());
    all_paths.extend(desktop_files.iter().cloned());
    all_paths.extend(start_files.iter().cloned());
    extract_icons_batch(&all_paths);

    for (files, source, tab) in [
        (desktop_files, "desktop", "desktop"),
        (start_files, "start", "tool"),
    ] {
        for path in files {
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let name = stem.trim();
            if name.is_empty() {
                continue;
            }
            let nl = name.to_lowercase();
            if nl.contains("uninstall") || nl.contains("卸载") {
                continue;
            }
            seen_names.insert(nl.clone());
            let target_str = path.to_string_lossy().to_string();
            let icon_file = cache_dir.join(format!("{}.png", stable_hash(&target_str)));
            items.push(AppItem {
                id: format!("path:{}", nl),
                name: name.to_string(),
                target: target_str,
                source: source.to_string(),
                tabs: vec![tab.to_string()],
                pinyin: build_pinyin(name),
                launch_kind: "path".to_string(),
                icon_data: read_icon_data_url(&icon_file),
            });
        }
    }

    // 3. shell:AppsFolder（UWP / 微软商店 / 系统原生应用）
    let mut apps_folder_items = scan_apps_folder();
    let sys_tool_items = builtin_system_tools();

    // 为 shell:AppsFolder 与内置系统工具批量提取 128x128 原生高清图标
    let mut shell_targets: Vec<PathBuf> = Vec::new();
    let mut seen_for_extract = seen_names.clone();
    for app in &apps_folder_items {
        let nl = app.name.to_lowercase();
        if seen_for_extract.insert(nl) {
            shell_targets.push(PathBuf::from(format!(r"shell:AppsFolder\{}", app.target)));
        }
    }
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    for tool in &sys_tool_items {
        let nl = tool.name.to_lowercase();
        if seen_for_extract.insert(nl) {
            shell_targets.push(PathBuf::from(&sys_root).join("System32").join(&tool.target));
        }
    }
    extract_icons_batch(&shell_targets);

    for mut app in apps_folder_items.drain(..) {
        let nl = app.name.to_lowercase();
        if seen_names.insert(nl) {
            let shell_key = format!(r"shell:AppsFolder\{}", app.target);
            let icon_file = cache_dir.join(format!("{}.png", stable_hash(&shell_key)));
            app.icon_data = read_icon_data_url(&icon_file);
            items.push(app);
        }
    }

    // 4. 经典系统工具兜底
    for mut tool in sys_tool_items {
        let nl = tool.name.to_lowercase();
        if seen_names.insert(nl) {
            let full = PathBuf::from(&sys_root).join("System32").join(&tool.target);
            let key = full.to_string_lossy().to_string();
            let icon_file = cache_dir.join(format!("{}.png", stable_hash(&key)));
            tool.icon_data = read_icon_data_url(&icon_file);
            items.push(tool);
        }
    }

    items
}

pub fn launch(target: &str, launch_kind: &str) -> Result<(), String> {
    let mut cmd = Command::new("cmd");
    match launch_kind {
        "aumid" => {
            let arg = format!(r"shell:AppsFolder\{}", target);
            cmd.args(["/C", "start", "", &arg]);
        }
        _ => {
            cmd.args(["/C", "start", "", target]);
        }
    }
    cmd.creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("启动失败: {}", e))?;
    Ok(())
}

pub fn open_location(target: &str) -> Result<(), String> {
    Command::new("explorer")
        .args(["/select,", target])
        .spawn()
        .map_err(|e| format!("打开位置失败: {}", e))?;
    Ok(())
}
