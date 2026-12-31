<p align="center"><img src="crates/app/assets/brand/arke.svg" width="88" alt="Arke-Win10-Theme logo"></p>

<h1 align="center">Arke-Win10-Theme</h1>

<p align="center"><b>给 Arke 换上 Windows 10 文件资源管理器的外观</b><br>
社区 Fork，基于 <a href="https://github.com/Koimsurai/Arke">Koimsurai/Arke</a> 0.15.2（<code>a49b6f81</code>）开发，不是原版 Arke</p>

<p align="center">
  <a href="https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.15.2-win10.1"><img src="https://img.shields.io/badge/%E4%B8%8B%E8%BD%BD-Arke--Win10--Theme.exe-c2410c" alt="下载 Arke-Win10-Theme.exe"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0">
</p>

<p align="center"><b>简体中文</b> · <a href="#english">English</a> · <a href="https://github.com/Koimsurai/Arke">上游原版 Arke</a></p>

## 界面预览

![Win10 风格浏览页与侧边栏](docs/screenshot-main.png)

*Win10 风格浏览页：平面纸面、浅灰列头、紧凑行高、整行蓝色选中*

![下载文件夹按日期分组显示](docs/screenshot-downloads-grouped.png)

*下载文件夹按修改日期分组（按文件夹单独开启，默认不分组）*

> 截图为 0.13 时期界面；0.15.2 保留 Win10 主题并适配上游新版侧边栏、收藏夹布局与并行传输。

## 下载

**[⬇ Arke-Win10-Theme.exe](https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.15.2-win10.1)**（0.15.2-win10.1，约 56 MB，59,203,200 字节，单文件绿色版）

双击即可运行，不依赖 Rust 环境。首次运行会在 `%APPDATA%\Arke` 生成配置，和原版 Arke 是同一个目录，如同时使用建议先备份。

## 和原版 Arke 的区别

Arke 和本分支共享同一套核心功能与大部分上游能力；下表只整理默认外观和交互上的差异，方便按个人偏好选择，没有优劣之分。

| 分类 | 项目 | Arke | Arke-Win10-Theme | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| 定位 | 项目定位 | 原版 Arke | 社区主题分支 | 基于上游 Arke 的 Windows 10 资源管理器风格主题，核心功能仍来自上游 |
| 视觉 | 默认主题 | Arke 原版配色 | Windows 10 资源管理器风格 | 平面纸面底色、24px 浅灰列头、紧凑行高、整行方形选中；明暗主题均适配 |
| 视觉 | 默认强调色 | Arke 橙 | Win10 蓝 `#0078D4` | 可在设置中调整 |
| 视觉 | 默认密度 | 标准密度 | 紧凑密度 | 紧凑模式下侧栏行与文件列表同高（21px）、行距 0，可切换 |
| 侧栏 | 收藏夹默认布局 | 磁贴 / 分组卡片 | 紧凑列表行 | 可切回磁贴 / 分组 |
| 侧栏 | 回收站入口 | 侧栏底部栏 | 收藏夹下方列表行 | 带图标和文字，底部栏保留 Shelf |
| 侧栏 | 分组标题 | Arke 风格 | 浅灰底条 + 粗体 | 文件列表分组标题采用 `今天 (6)` 格式 |
| 侧栏 | 网络与标签页分隔线 | 静态显示 | 静止时隐藏 | 悬停 / 拖动时显示 |
| 侧栏 | 磁盘容量 | 默认显示容量文字与用量条 | 默认纯文本，右键可开启 | 开启后显示剩余 / 总容量和整行用量条，快满时变红；关闭时信息保留在悬停提示 |
| 传输 | 多任务与进度 | 同盘大型传输默认排队；无吞吐曲线 | 默认并行传输，操作中心显示 30 秒吞吐曲线 | 多任务时顶栏与底部消息泡显示合计速度与综合进度；可在设置恢复同盘排队 |
| 文件列表 | 列头 | 30px | 24px 浅灰列头 | 排序列头不加粗 |
| 图标 | 默认文件图标 | Arke 图标（可切系统图标） | Windows 系统图标（可切 Arke 图标） | 支持缩略图优先、Shell 原生图标与 CLSID 位置 |
| 预览 | 文件夹预览 | 使用 Arke 图标 | 系统图标模式下显示照片 / 类型预览 | 按名称顺序取前两个可见文件；缩略图失败回退类型图标；支持 HEIC、AVIF、JPEG XL、JXR（含 `.wdp`）与相机 RAW |
| 预览 | JPEG XR 预览 | 原有格式支持 | 额外支持系统 JPEG XR 解码 | 适用于 `.jxr` / `.wdp` |
| 分组 | 分组显示 | 由原有选项控制 | 按文件夹记忆，默认不分组 | 沿用上游 Group by、文件夹独立成组与应用到子文件夹；状态保存在 `folder_views.json`，开关只影响当前文件夹 |
| 欢迎页 | 首次引导预览 | Arke 原版风格 | Win10 配色与布局 | 白底列表、灰色导航、蓝色选中、列表行收藏夹和回收站 |
| 回收站 | 列表加载中清空 | 等待数量统计完成 | 数量统计完成前即可清空 | 后台枚举后清理，确认框使用无数量文案，保留进度和取消 |
| 回收站 | 空 / 满图标 | Arke 图标 | Windows 系统风格图标 | 侧栏、标签、拖拽幽灵和折叠栏一致，状态跟随系统 |
| 回收站 | 永久删除失败处理 | 原有逐项处理 | 连续失败达 8 项结束本批，取消立即停止 | 失败计数与管理员筛选在后台线程完成 |
| 构建 | 调试版控制台 | 显示 | `windowed` 调试版不显示 | 使用 Windows 子系统 |
| 构建 | 着色器查找 | `CARGO_MANIFEST_DIR` | 额外回退到可执行文件所在目录树 | 移动构建目录后仍能加载 `shaders.hlsl` |

- **Win10 风格浏览页与侧边栏**：平面纸面底色、24px 浅灰列头、紧凑行高、整行蓝色选中、方形圆角与 Win10 蓝悬停；明暗主题自适应，新侧边栏同样适配。
- **多任务并行传输**：默认允许同一磁盘的多个复制 / 移动同时进行，操作中心显示最近 30 秒吞吐曲线，顶栏与底部消息泡显示合计速度和综合进度；可在设置恢复「同一个磁盘一次只做一项任务」。
- **侧栏磁盘容量右键切换**：磁盘行默认纯文本；在磁盘行、侧栏空白或分组标题右键开启后，显示「剩余 / 总容量」单行文字与整行全宽用量条。
- **默认使用 Windows 系统图标**：文件、文件夹、磁盘和快捷方式默认取自 Windows Shell 原生图标，有缩略图时缩略图优先；可在设置「外观 › 文件图标」切回 Arke 图标。
- **按文件夹分组显示**：分组开关只影响当前文件夹并自动记住，默认不分组；支持选择分组依据列、文件夹独立成组以及「同时应用到子文件夹」。
- **回收站响应修复**：部分删除失败时的计数和「以管理员身份继续」筛选都在后台线程完成，大目录下不再卡住窗口。
- **调试构建**：`windowed` 调试版不弹出命令行窗口。
- **系统文件夹预览**：默认的系统图标模式下，文件夹图标直接显示照片缩略图或文件类型图标，支持 HEIC、AVIF、JPEG XL、JXR 与相机 RAW。
- **继承上游 0.15.2 的新能力**：标签、工作区、收藏夹分组/Shelf、自定义右键命令、欢迎页、压缩包当文件夹、便携设备/FTP 等。

## 从源码构建

```powershell
cargo build -p arke-app --features windowed --release
```

需要 Rust 工具链（已在 `rustc 1.100.0` 验证）。发布版着色器由 Windows SDK 的 `fxc.exe` 编译；如未安装 SDK，可设置 `GPUI_FXC_PATH` 指向兼容的着色器编译器。

## 许可证与致谢

- 原始项目：[Koimsurai/Arke](https://github.com/Koimsurai/Arke)，作者 Koimsurai。
- 本项目是其衍生作品，沿用 **AGPL-3.0-only** 许可证，完整源码见本仓库 `win10-explorer-theme` 分支。
- 非官方发布，与原作者无关；问题请提到本仓库的 [Issues](https://github.com/ImLaPiGe/Arke-Win10-Theme/issues)。

---

<a id="english"></a>

# Arke-Win10-Theme (English)

**A community fork of [Arke](https://github.com/Koimsurai/Arke) that gives it the look and feel of Windows 10 File Explorer — not the original Arke.** Based on upstream Arke 0.15.2 (`a49b6f81`).

[⬇ Download Arke-Win10-Theme.exe](https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.15.2-win10.1) (0.15.2-win10.1, about 56 MB, 59,203,200 bytes, single portable exe, no Rust needed).

## What changed

Arke and this fork share the same core features and most upstream capabilities. The table below only lists differences in default appearance and interaction to help you choose by preference; neither is presented as better.

| Category | Item | Arke | Arke-Win10-Theme | Notes |
| :--- | :--- | :--- | :--- | :--- |
| Positioning | Project | Original Arke | Community theme fork | A Windows 10 File Explorer-themed fork of upstream Arke; core functionality still comes from upstream |
| Visuals | Default theme | Original Arke palette | Windows 10 File Explorer style | Flat paper surface, 24px light-grey column headers, compact rows, full-row square selection; light/dark aware |
| Visuals | Default accent | Arke orange | Win10 blue `#0078D4` | Adjustable in settings |
| Visuals | Default density | Standard | Compact | Sidebar rows match the file list (21px) with row gap 0; switchable |
| Sidebar | Favorites default layout | Tiles / grouped cards | Compact list rows | Can switch back to tiles / groups |
| Sidebar | Recycle Bin entry | Sidebar bottom bar | List row under Favorites | Labelled row with icon; the bottom bar keeps the Shelf |
| Sidebar | Section headers | Arke style | Light-grey band + bold text | File-list group headings use the `Today (6)` format |
| Sidebar | Network/Tabs divider | Always shown | Hidden at rest | Appears on hover/drag |
| Sidebar | Disk usage | Capacity text and usage bar shown by default | Text-only by default; right-click to enable | When enabled, shows free/total capacity and a full-width usage bar, turning red when nearly full; when hidden, details remain in the tooltip |
| Transfers | Multi-task progress | Large same-drive transfers queue by default; no throughput graph | Parallel by default with a 30-second throughput graph in the operation center | Top bar and bottom toast show combined speed and overall progress for multiple jobs; same-drive queuing can be restored in Settings |
| File list | Column header | 30px | 24px light-grey header | Sorted column header is not bold |
| Icons | Default file icons | Arke icons (system icons optional) | Windows system icons (Arke icons optional) | Thumbnail priority, native Shell icons and CLSID places supported |
| Previews | Folder previews | Uses Arke folder icons | Photo/file-type previews in System icons mode | First two visible files in name order; type-icon fallback when a thumbnail fails; HEIC, AVIF, JPEG XL, JXR (including `.wdp`) and camera RAW supported |
| Previews | JPEG XR previews | Existing format support | Additional system JPEG XR decoding | For `.jxr` / `.wdp` |
| Grouping | Grouping | Controlled by the existing grouping options | Remembered per folder, off by default | Uses upstream Group by, folder-only group and apply-to-subfolders; state stored in `folder_views.json`; the switch affects only the current folder |
| Welcome page | First-run preview | Original Arke style | Win10 palette and layout | White list, grey navigation, blue selection, list-row Favorites and Recycle Bin |
| Recycle Bin | Empty while loading | Waits for the item count to finish | Can empty before the count finishes | Background enumeration then purge; no-count confirmation; progress and cancel preserved |
| Recycle Bin | Empty/full icon | Arke icon | Windows system-style icon | Consistent across sidebar, tabs, drag ghost and collapsed rail; follows the system state |
| Recycle Bin | Permanent-delete failure handling | Existing per-item handling | Ends the batch after 8 consecutive failures; cancel stops immediately | Failure tally and admin filter run on a background thread |
| Build | Debug console | Shown | Hidden in `windowed` debug builds | Uses the Windows subsystem |
| Build | Shader lookup | `CARGO_MANIFEST_DIR` | Also falls back to the executable-relative tree | Still finds `shaders.hlsl` after moving the build tree |

- **Win10-style browse pane and sidebar**: flat paper surface, 24px light-grey column headers, compact rows, full-row blue selection, square corners and Win10 blue hover; light/dark aware and adapted to the new sidebar.
- **Parallel multi-task transfers**: copies and moves on the same drive can run at the same time by default; the operation center shows a 30-second throughput graph, and the top bar and bottom toast show combined speed and overall progress. Re-enable "One task at a time on the same drive" in Settings if preferred.
- **Sidebar drive space right-click toggle**: drive rows stay text-only by default; right-click a drive row, sidebar empty space, or section header to enable a single-line free/total capacity label with a full-width usage bar.
- **Native Windows icons by default**: files, folders, drives and shortcuts use Windows Shell icons with thumbnails taking priority; switch back to Arke icons in Settings › Appearance › File icons.
- **Per-folder grouping**: the grouping switch applies only to the current folder and is remembered; off by default. Choose the grouping column, keep folders in their own group, and apply it to subfolders.
- **Recycle Bin responsiveness**: the partly-failed purge tally and the "continue as administrator" filter run off the UI thread.
- **Debug builds**: `windowed` debug builds open no console window.
- **System folder previews**: in the default System icons mode, Windows folder icons show photo thumbnails or a file-type icon, including HEIC, AVIF, JPEG XL, JXR and camera RAW.
- **Inherits upstream 0.15.2 features**: tags, workspaces, favorite groups and the Shelf, custom context-menu commands, the welcome page, archives as folders, portable devices/FTP and more.

## Build from source

```powershell
cargo build -p arke-app --features windowed --release
```

## License

Derivative work of [Koimsurai/Arke](https://github.com/Koimsurai/Arke), licensed under **AGPL-3.0-only**. Unofficial release; please report issues in this repository.
