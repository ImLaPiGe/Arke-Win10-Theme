<p align="center"><img src="crates/app/assets/brand/arke.svg" width="88" alt="Arke-Win10-Theme logo"></p>

<h1 align="center">Arke-Win10-Theme</h1>

<p align="center"><b>给 Arke 换上 Windows 10 文件资源管理器的外观</b><br>
社区 Fork，基于 <a href="https://github.com/Koimsurai/Arke">Koimsurai/Arke</a> 0.15.2（<code>a49b6f81</code>）开发，不是原版 Arke</p>

Arke-Win10-Theme 是一个把 [Arke](https://github.com/Koimsurai/Arke) 改造成 Windows 10 文件资源管理器观感的社区分支：保留 Arke 的标签页、工作区、搜索、预览、云与网络位置能力，同时提供 Win10 风格的平面界面、紧凑布局、系统图标和更贴近资源管理器的默认交互。`win10-explorer-theme` 分支还加入了可自定义的 Windows 原生 Win10 右键菜单与 Win10 直角风格搜索选项面板。

<p align="center">
  <a href="https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.15.2-win10.2"><img src="https://img.shields.io/badge/%E4%B8%8B%E8%BD%BD-Arke--Win10--Theme.exe-c2410c" alt="下载 Arke-Win10-Theme.exe"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0">
</p>

<p align="center"><b>简体中文</b> · <a href="#english">English</a> · <a href="https://github.com/Koimsurai/Arke">上游原版 Arke</a></p>

## 界面预览

![Win10 风格浏览页与侧边栏](docs/screenshot-main.png)

*Win10 风格浏览页：平面纸面、浅灰列头、紧凑行高、整行蓝色选中*

![下载文件夹按日期分组显示](docs/screenshot-downloads-grouped.png)

*下载文件夹按修改日期分组（按文件夹单独开启，默认不分组）*

> 前两张为 0.13 时期界面；下面三张为当前正式版的 Windows 原生右键菜单与 Win10 直角搜索设置页。

![Windows 原生菜单设置](docs/screenshot-native-menu-settings.png)

*设置 → 右键菜单：原生 Win10 右键菜单开关、字体、字号、行高与独立菜单编辑入口*

![自定义 Windows 菜单顺序](docs/screenshot-native-menu-editor.png)

*自定义 Windows 菜单顺序：Win10 级联预览、Win原生 / Arke 来源标记、拖动排序、拖到下方隐藏区与拖回恢复*

![搜索设置](docs/screenshot-search-settings.png)

*设置 → 搜索：搜索框默认范围与整台电脑索引开关*

## 下载

**当前版本：`0.15.2-win10.2`** · [更新日志](release-notes-win10-theme-0.15.2-win10.2.md) · [English release notes](release-notes-win10-theme-0.15.2-win10.2.en.md)

**[⬇ Arke-Win10-Theme.exe](https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.15.2-win10.2)**（0.15.2-win10.2，约 57 MB，59,766,784 字节，单文件绿色版）

支持 Windows 10 / 11，双击即可运行，不依赖 Rust 环境。首次运行会在 `%APPDATA%\Arke` 生成配置，和原版 Arke 是同一个目录，如同时使用建议先备份。

## 0.15.2-win10.2 更新亮点

- **Windows 原生 Win10 右键菜单**：真正使用 Windows 原生菜单外观（`#F3F3F3` 平底、白底悬停、黑字、ClearType），底色、字体、字号和行高可调；覆盖文件列表、侧栏、路径栏、Home 与列视图等入口。
- **原生菜单独立配置与拖拽编辑**：与 Arke 自绘菜单配置完全分离；Win10 风格配置页预览与真实菜单一致，支持整行拖拽排序、拖到隐藏区隐藏并拖回恢复、行后增删分隔线、恢复默认与撤销；预览会标出 `Win原生` / `Arke` 来源，也可以把 Arke 菜单项直接嵌入主菜单并自动去重（或保留 `Arke` 二级菜单）。
- **Win10 直角搜索面板**：搜索选项面板、搜索范围分段控件、快捷键键帽与筛选下拉菜单统一为 Win10 直角风格；默认搜索范围可在「设置 → 搜索 → 搜索框默认范围」中选择。

## 继承自 0.15.2-win10.1 的亮点

- **同步上游 Arke 0.15.2**：合入回收站、搜索、预览、标签页、右键菜单与网络位置等上游改进。
- **多任务并行传输**：同一磁盘的复制 / 移动默认并行执行；操作中心新增 30 秒吞吐曲线，顶栏与底部消息泡显示合计速度和综合进度。
- **侧栏磁盘容量右键切换**：默认保持纯文本盘符，右键可开启「剩余 / 总容量」文字与整行全宽用量条。
- **回收站与文件夹预览修复**：支持列表加载中清空回收站、Win 风格空 / 满图标；修复文件夹预览顺序、双图裁剪与异常尺寸校验问题。

## 和原版 Arke 的区别

Arke 和本分支共享同一套核心功能与大部分上游能力；下表只整理默认外观和交互上的差异，方便按个人偏好选择，没有优劣之分。

| 分类 | 项目 | Arke | Arke-Win10-Theme | 说明 |
| :--- | :--- | :--- | :--- | :--- |
| 定位 | 项目定位 | 原版 Arke | 社区主题分支 | 基于上游 Arke 的 Windows 10 资源管理器风格主题，核心功能仍来自上游 |
| 视觉 | 默认主题 | Arke 原版配色 | Windows 10 资源管理器风格 | 平面纸面底色、24px 浅灰列头、紧凑行高、整行方形选中；明暗主题均适配 |
| 视觉 | 默认强调色 | Arke 橙 | Win10 蓝 `#0078D4` | 可在设置中调整 |
| 视觉 | 默认密度 | 标准密度 | 紧凑密度 | 紧凑模式下侧栏行与文件列表同高（21px）、行距 0，可切换 |
| 右键菜单 | 菜单样式 | Arke 自绘菜单 | Windows 原生 Win10 菜单 | `#F3F3F3` 平底、白底悬停、黑字与 ClearType；字体、字号、行高可调；覆盖文件列表、侧栏、路径栏、Home 与列视图 |
| 右键菜单 | 菜单自定义 | Arke 菜单配置 | Windows 原生菜单独立配置 | Win10 风格预览与真实菜单一致；支持拖拽排序、隐藏 / 恢复、分隔线增删、撤销，预览标记 `Win原生` / `Arke`；可将 Arke 项嵌入主菜单并自动去重，或保留 `Arke` 子菜单 |
| 搜索 | 选项面板 | Arke 圆角浮层 | Win10 直角浮层 | 面板、范围分段、快捷键键帽、筛选下拉统一直角；默认搜索范围在设置中选择（当前文件夹 / 含子文件夹 / 整台电脑） |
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

## 主要特性

- **Win10 风格界面**：平面纸面底色、24px 浅灰列头、紧凑行高（侧栏 21px）、整行蓝色选中与 Win10 蓝悬停，明暗主题自适应。
- **Windows 原生 Win10 右键菜单**：使用 Windows 原生菜单渲染 Win10 外观，支持字体、字号、行高调节；覆盖文件列表、侧栏、路径栏、Home 与列视图等入口。右键菜单配置与 Arke 菜单配置独立，支持 Win10 风格预览、拖拽排序、隐藏 / 恢复、分隔线增删、撤销，并可将 Arke 专属项嵌入 Windows 主菜单自动去重。
- **Win10 直角搜索面板**：搜索选项面板及其分段控件、键帽、筛选菜单全部采用 Win10 直角风格；「设置 → 搜索 → 搜索框默认范围」可选择当前文件夹、含子文件夹或整台电脑。
- **多任务并行传输**：默认允许同一磁盘上的多个复制 / 移动同时运行；操作中心显示最近 30 秒吞吐曲线，顶栏与底部消息泡汇总所有运行中任务的合计速度和综合进度。可在设置中恢复「同一个磁盘一次只做一项任务」。
- **侧栏磁盘容量**：磁盘行默认保持纯文本；在磁盘行、侧栏空白或分组标题右键选择「显示磁盘可用空间和用量条」后，显示「剩余 / 总容量」单行文字与整行全宽用量条。
- **系统图标与文件夹预览**：默认使用 Windows Shell 图标，支持缩略图优先与 CLSID 位置；系统图标模式下文件夹预览直接显示照片或类型图标，支持 HEIC、AVIF、JPEG XL、JXR（含 `.wdp`）和相机 RAW。
- **回收站体验**：列表尚未统计完成时也可清空回收站（后台枚举并清理，保留进度和取消）；回收站图标跟随系统空 / 满状态；部分删除失败统计与管理员筛选不阻塞界面，连续失败 8 项结束本批，取消立即停止。
- **按文件夹分组**：分组开关只影响当前文件夹并自动记住，默认不分组；支持选择分组依据列、文件夹独立成组和「同时应用到子文件夹」。
- **继承上游 0.15.2 能力**：标签页、工作区、收藏夹分组 / Shelf、自定义右键命令、欢迎页、压缩包当文件夹、便携设备 / FTP，以及上游 0.15.2 对回收站、搜索、预览、右键菜单和网络位置的改进。

## 从源码构建

```powershell
cargo build -p arke-app --features windowed --release
```

需要 Rust 工具链（已在 `rustc 1.100.0` 验证）。发布版着色器由 Windows SDK 的 `fxc.exe` 编译；如未安装 SDK，可设置 `GPUI_FXC_PATH` 指向兼容的着色器编译器。仅本地调试或预览时可用 `cargo build --profile release-fast -p arke-app` 加快编译（不用于正式发布）。

## 许可证与致谢

- 原始项目：[Koimsurai/Arke](https://github.com/Koimsurai/Arke)，作者 Koimsurai。
- 本项目是其衍生作品，沿用 **AGPL-3.0-only** 许可证，完整源码见本仓库 `win10-explorer-theme` 分支。
- 非官方发布，与原作者无关；问题请提到本仓库的 [Issues](https://github.com/ImLaPiGe/Arke-Win10-Theme/issues)。

---

<a id="english"></a>

# Arke-Win10-Theme (English)

**A community fork of [Arke](https://github.com/Koimsurai/Arke) that gives it the look and feel of Windows 10 File Explorer — not the original Arke.** Based on upstream Arke 0.15.2 (`a49b6f81`).

Arke-Win10-Theme is a community fork that gives [Arke](https://github.com/Koimsurai/Arke) the look and feel of Windows 10 File Explorer. It keeps Arke's tabs, workspaces, search, previews, cloud and network locations, while providing a flat Win10-style interface, compact layout, native system icons, and Explorer-like default interactions. The `win10-explorer-theme` branch also adds a customizable native Windows 10 right-click menu and a square Win10-style search options panel.

## Download

**Current release: `0.15.2-win10.2`** · [Release notes](release-notes-win10-theme-0.15.2-win10.2.en.md) · [中文发布说明](release-notes-win10-theme-0.15.2-win10.2.md)

[⬇ Download Arke-Win10-Theme.exe](https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.15.2-win10.2) (0.15.2-win10.2, about 57 MB, 59,766,784 bytes, single portable exe, no Rust needed).

Supports Windows 10 / 11. Double-click to run; no Rust toolchain is required. Configuration is stored in `%APPDATA%\Arke`, the same directory used by upstream Arke, so back it up first if you plan to use both.

## Highlights in 0.15.2-win10.2

- **Native Windows 10 context menu**: uses the real native Windows menu look (`#F3F3F3` flat background, white hover, black text, ClearType) with adjustable font, font size and row height; covers the file list, sidebar, path bar, Home and column views.
- **Separate native menu configuration with drag editing**: fully separate from Arke's own menu settings. A Win10-style preview matches the real menu and supports row drag-and-drop reordering, drag to hide and drag back to restore, separator add/remove, reset and undo; rows are tagged `Win原生` / `Arke`, and Arke items can be embedded directly into the main menu with automatic deduplication (or kept in an `Arke` submenu).
- **Square Win10 search panel**: the search options panel, scope segmented control, shortcut keycaps and filter dropdowns share a square Win10 style; the default search scope is selectable in Settings → Search → Default search scope.

## Included from 0.15.2-win10.1

- **Synced upstream Arke 0.15.2**: brings upstream improvements across the Recycle Bin, search, previews, tabs, context menus, and network locations.
- **Parallel multi-task transfers**: copies and moves on the same drive run in parallel by default; the operation center adds a 30-second throughput graph, while the top bar and bottom toast show combined speed and overall progress.
- **Right-click toggle for sidebar drive space**: drive rows stay text-only by default; right-click to enable a single-line free/total capacity label with a full-width usage bar.
- **Recycle Bin and folder-preview fixes**: empty the bin while its list is still loading, system-style empty/full icons, plus fixes for folder-preview ordering, two-sheet clipping, and bounds validation.

## Main features

- **Win10-style interface**: flat paper surface, 24px light-grey column headers, compact rows (21px sidebar rows), full-row blue selection and Win10 blue hover; light/dark aware.
- **Native Windows 10 context menu**: draws the Win10 look through the native Windows menu, with adjustable font, font size and row height across the file list, sidebar, path bar, Home and column views. Its configuration is independent from Arke's menu settings and offers a Win10-style preview, drag reordering, hide/restore, separator add/remove, undo, and optional embedding of Arke-only items into the main menu with automatic deduplication.
- **Square Win10 search panel**: the search options panel, segmented scope control, keycaps and filter dropdowns use square Win10 corners; Settings → Search → Default search scope chooses This folder, Subfolders or This PC.
- **Parallel multi-task transfers**: multiple copies or moves on the same drive can run at the same time by default; the operation center shows a 30-second rolling throughput graph, and the top bar and bottom toast summarize combined speed and overall progress. Re-enable "One task at a time on the same drive" in Settings if preferred.
- **Sidebar drive space**: drive rows stay text-only by default; choose "Show drive space and usage bar" from the right-click menu on a drive row, sidebar empty space, or section header to show single-line free/total capacity and a full-width usage bar.
- **Native system icons and folder previews**: Windows Shell icons are used by default, with thumbnail priority and CLSID places; in System icons mode, folder previews show photos or file-type icons, including HEIC, AVIF, JPEG XL, JXR (including `.wdp`) and camera RAW.
- **Recycle Bin experience**: the bin can be emptied before its list finishes loading (background enumeration and purge with progress and cancel); empty/full icons follow the system state; partial-failure tally and admin filtering do not block the UI, a batch ends after 8 consecutive failures, and cancel stops immediately.
- **Per-folder grouping**: the grouping switch applies only to the current folder and is remembered, off by default; choose the grouping column, keep folders in their own group, and apply to subfolders.
- **Inherits upstream 0.15.2 capabilities**: tabs, workspaces, favorite groups / Shelf, custom context-menu commands, the welcome page, archives as folders, portable devices / FTP, plus upstream 0.15.2 improvements to the Recycle Bin, search, previews, context menus, and network locations.

## What changed

Arke and this fork share the same core features and most upstream capabilities. The table below only lists differences in default appearance and interaction to help you choose by preference; neither is presented as better.

| Category | Item | Arke | Arke-Win10-Theme | Notes |
| :--- | :--- | :--- | :--- | :--- |
| Positioning | Project | Original Arke | Community theme fork | A Windows 10 File Explorer-themed fork of upstream Arke; core functionality still comes from upstream |
| Visuals | Default theme | Original Arke palette | Windows 10 File Explorer style | Flat paper surface, 24px light-grey column headers, compact rows, full-row square selection; light/dark aware |
| Visuals | Default accent | Arke orange | Win10 blue `#0078D4` | Adjustable in settings |
| Visuals | Default density | Standard | Compact | Sidebar rows match the file list (21px) with row gap 0; switchable |
| Context menu | Menu style | Arke-drawn menu | Native Win10 menu | `#F3F3F3` flat background, white hover, black text and ClearType; font, font size and row height adjustable; covers the file list, sidebar, path bar, Home and column views |
| Context menu | Customization | Arke menu editor | Separate native menu editor | Win10-style preview matches the real menu; drag reorder, hide/restore, separator add/remove, undo, and `Win原生` / `Arke` source tags; Arke items can be embedded into the main menu with auto-deduplication or kept in an `Arke` submenu |
| Search | Options panel | Arke rounded flyout | Square Win10 flyout | Panel, scope segments, shortcut keycaps and filter dropdowns share square corners; default scope selectable in Settings (This folder / Subfolders / This PC) |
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

## Build from source

```powershell
cargo build -p arke-app --features windowed --release
```

Requires the Rust toolchain (verified with `rustc 1.100.0`). Release shaders are compiled by `fxc.exe` from the Windows SDK; set `GPUI_FXC_PATH` to a compatible shader compiler if the SDK is not installed. For local debugging or preview only, `cargo build --profile release-fast -p arke-app` builds faster (not for releases).

## License

Derivative work of [Koimsurai/Arke](https://github.com/Koimsurai/Arke), licensed under **AGPL-3.0-only**. Unofficial release; please report issues in this repository.
