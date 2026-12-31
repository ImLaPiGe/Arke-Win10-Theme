<p align="center"><img src="crates/app/assets/brand/arke.svg" width="88" alt="Arke-Win10-Theme logo"></p>

<h1 align="center">Arke-Win10-Theme</h1>

<p align="center"><b>给 Arke 换上 Windows 10 文件资源管理器的外观</b><br>
社区 Fork，基于 <a href="https://github.com/Koimsurai/Arke">Koimsurai/Arke</a> 0.15.1（<code>cbfdc017</code>）开发，不是原版 Arke</p>

<p align="center">
  <a href="https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.15.1-win10.1"><img src="https://img.shields.io/badge/%E4%B8%8B%E8%BD%BD-Arke--Win10--Theme.exe-c2410c" alt="下载 Arke-Win10-Theme.exe"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0">
</p>

<p align="center"><b>简体中文</b> · <a href="#english">English</a> · <a href="https://github.com/Koimsurai/Arke">上游原版 Arke</a></p>

## 界面预览

![Win10 风格浏览页与侧边栏](docs/screenshot-main.png)

*Win10 风格浏览页：平面纸面、浅灰列头、紧凑行高、整行蓝色选中*

![下载文件夹按日期分组显示](docs/screenshot-downloads-grouped.png)

*下载文件夹按修改日期分组（按文件夹单独开启，默认不分组）*

> 截图为 0.13 时期界面；0.15.1 保留 Win10 主题并适配上游新版侧边栏与收藏夹布局。

## 下载

**[⬇ Arke-Win10-Theme.exe](https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.15.1-win10.1)**（0.15.1，约 56 MB，59,189,703 字节，单文件绿色版）

双击即可运行，不依赖 Rust 环境。首次运行会在 `%APPDATA%\Arke` 生成配置，和原版 Arke 是同一个目录，如同时使用建议先备份。

## 和原版 Arke 的区别

| 分类 | 对比项 | Arke | Arke-Win10-Theme | 说明 |
| :--- | :--- | :---: | :---: | :--- |
| 视觉 | 原版 Arke 界面 | ✓ | ✗ | 保留 Arke 原版视觉与橙色强调色 |
| 视觉 | Windows 10 资源管理器外观 | ✗ | ✓ | 平面纸面底色、24px 浅灰列头、紧凑行高、整行方形蓝色选中、Win10 蓝悬停；预览窗格和状态条同步扁平化；明暗主题自适应 |
| 视觉 | 默认 Win10 蓝强调色 | ✗ | ✓ | 默认强调色 `#0078D4`，选中、按钮、提示色统一（上游默认 Arke 橙） |
| 视觉 | 默认紧凑密度 | ✗ | ✓ | 首次启动即紧凑模式：侧栏行高与文件列表一致（21px）、行距 0，侧栏行与文件行等高 |
| 侧栏 | 收藏夹默认布局 | ✗ | ✓ | 默认改为紧凑列表行，仍可手动切回磁贴 / 分组 |
| 侧栏 | 回收站位置 | ✗ | ✓ | 回收站作为带图标和文字的列表行放在收藏夹下方，底部仅保留 Shelf |
| 侧栏 | 分组标题样式 | ✗ | ✓ | 侧栏分组标题为浅灰底条 + 粗体；文件列表分组标题为 `今天 (6)` 写法 |
| 侧栏 | 网络与标签页分隔线 | ✗ | ✓ | 去掉网络与「标签页」之间的静止分隔线，悬停 / 拖动时仍显示 |
| 侧栏 | 磁盘容量默认显示 / 右键开关 | ✗ | ✓ | 上游 Arke 常驻显示容量；本 Fork 默认纯文本，右键磁盘行可开启剩余 / 总容量 + 整行全宽用量条，快满时变红，关闭后信息保留在悬停提示 |
| 文件列表 | Windows 10 分组标题格式 | ✗ | ✓ | 数量放在括号内、同字号、常规字重；折叠箭头默认隐藏，悬停或折叠时显示 |
| 文件列表 | 排序列头样式 | ✗ | ✓ | 排序列头不加粗 |
| 图标 | 默认启用 Windows 系统图标 | ✗ | ✓ | 文件、文件夹、磁盘、快捷方式默认使用 Windows Shell 原生图标（含 CLSID 位置），有缩略图时优先；可切回 Arke 图标 |
| 预览 | 系统图标模式下的文件夹预览 | ✗ | ✓ | 默认系统图标模式下，把照片缩略图或文件类型图标合成到 Windows 文件夹图标：按名称顺序取前两个可见文件，文件缩略图失败时回退类型图标，只有子目录时显示 Windows 通用文件夹缩略图 |
| 预览 | 图片格式支持 | ✗ | ✓ | 系统文件夹预览支持 HEIC、AVIF、JPEG XL、JXR（含旧 `.wdp`）与相机 RAW；通用图片预览补充 JPEG XR 系统解码 |
| 分组 | 每文件夹独立分组并记忆 | ✗ | ✓ | 分组开关只影响当前文件夹，状态保存在 `folder_views.json` 并自动记住；未设置的文件夹默认不分组 |
| 分组 | 分组维度扩展 | ✗ | ✓ | 支持按列选择分组依据（Group by）、文件夹单独成组、同时应用到子文件夹 |
| 欢迎页 | 首次引导预览 | ✗ | ✓ | 引导预览窗口套用 Win10 配色与布局：白底列表、灰色导航栏、蓝色选中、横排收藏夹行和回收站行 |
| 回收站 | 列表加载中也能清空 | ✗ | ✓ | 项目数量尚未列完即可直接清空；后台线程自行枚举桶再清理，确认框使用无数量文案，进度与取消保留；侧栏右键清空同样支持 |
| 回收站 | Win 风格空 / 满图标 | ✗ | ✓ | 侧栏、顶部标签、拖拽幽灵和折叠栏统一使用系统原生风格回收站图标，空 / 满状态跟随系统 |
| 回收站 | 腾空间卡死修复 | ✗ | ✓ | 回收站超限清旧项时，连续多项删除失败即放弃本批次腾空间（`MAX_FAILED_STREAK = 8`）；点取消立即停止，不再为每个失败项等待重试 |
| 回收站 | 部分失败计数 / 权限筛选后台化 | ✗ | ✓ | 永久删除部分失败时的计数和「以管理员身份继续」筛选移出 UI 线程，并优化路径匹配；大回收站不再卡住窗口 |
| 构建 | windowed 调试版不弹命令行 | ✗ | ✓ | `windowed` feature 下调试构建也使用 Windows 子系统，双击启动无控制台窗口 |
| 构建 | 移动构建目录后仍能找到着色器 | ✗ | ✓ | 调试构建先查原 `CARGO_MANIFEST_DIR`，再沿可执行文件所在目录树回退查找 `shaders.hlsl` |
| 继承 | 标签 / 工作区 / 收藏夹分组 / Shelf / 自定义右键命令 / 欢迎页 / 压缩包当文件夹 / 便携设备 / FTP / 列视图 | ✓ | ✓ | 继承上游 Arke 0.15.x 能力 |

- **Win10 风格浏览页与侧边栏**：平面纸面底色、24px 浅灰列头、紧凑行高、整行蓝色选中、方形圆角与 Win10 蓝悬停；明暗主题自适应，新侧边栏同样适配。
- **默认使用 Windows 系统图标**：文件、文件夹、磁盘和快捷方式默认取自 Windows Shell 原生图标，有缩略图时缩略图优先；可在设置「外观 › 文件图标」切回 Arke 图标。
- **按文件夹分组显示**：分组开关只影响当前文件夹并自动记住，默认不分组；支持选择分组依据列、文件夹独立成组以及「同时应用到子文件夹」。
- **回收站响应修复**：部分删除失败时的计数和「以管理员身份继续」筛选都在后台线程完成，大目录下不再卡住窗口。
- **调试构建**：`windowed` 调试版不弹出命令行窗口。
- **系统文件夹预览**：默认的系统图标模式下，文件夹图标直接显示照片缩略图或文件类型图标，支持 HEIC、AVIF、JPEG XL、JXR 与相机 RAW。
- **继承上游 0.15.1 的新能力**：标签、工作区、收藏夹分组/Shelf、自定义右键命令、欢迎页、压缩包当文件夹、便携设备/FTP 等。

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

**A community fork of [Arke](https://github.com/Koimsurai/Arke) that gives it the look and feel of Windows 10 File Explorer — not the original Arke.** Based on upstream Arke 0.15.1 (`cbfdc017`).

[⬇ Download Arke-Win10-Theme.exe](https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.15.1-win10.1) (0.15.1, about 56 MB, 59,189,703 bytes, single portable exe, no Rust needed).

## What changed

| Category | Feature | Arke | Arke-Win10-Theme | Notes |
| :--- | :--- | :---: | :---: | :--- |
| Visuals | Original Arke look | ✓ | ✗ | Keeps the original Arke visuals and orange accent |
| Visuals | Windows 10 Explorer look | ✗ | ✓ | Flat paper surface, 24px light-grey column headers, compact rows, full-row square blue selection, Win10 blue hover; flattened preview pane and status chip; light/dark aware |
| Visuals | Win10 blue accent by default | ✗ | ✓ | Default accent `#0078D4`; selection, buttons and hints follow it (upstream defaults to Arke orange) |
| Visuals | Compact density by default | ✗ | ✓ | New installs open in compact density: sidebar rows match the file list (21px), row gap 0, drive rows match other rows |
| Sidebar | Favorites default layout | ✗ | ✓ | Compact list rows by default; can still switch back to tiles/groups |
| Sidebar | Recycle Bin placement | ✗ | ✓ | A labelled row with icon under Favorites; the bottom row keeps only the Shelf |
| Sidebar | Section header style | ✗ | ✓ | Sidebar headers are a light-grey band with bold text; file-list group headers use the `Today (6)` style |
| Sidebar | Network/Tabs divider | ✗ | ✓ | Removes the static divider between Network and Tabs; still appears on hover/drag |
| Sidebar | Disk usage default / right-click toggle | ✗ | ✓ | Upstream Arke always shows capacity; this fork is text-only by default and toggles free/total capacity plus a full-width usage bar from the drive row's context menu; turns red when nearly full; when off, details stay in the tooltip |
| File list | Windows 10 group heading style | ✗ | ✓ | Count in parentheses, same size, regular weight; collapse arrow hidden until hover or folded |
| File list | Sorted column header style | ✗ | ✓ | Sorted column headers are not bold |
| Icons | Native Windows system icons by default | ✗ | ✓ | Files, folders, drives and shortcuts use Windows Shell icons by default (including CLSID places); thumbnails take priority; switch back to Arke icons in settings |
| Previews | Folder previews in System icons mode | ✗ | ✓ | In the default System icons mode, folder icons show photo thumbnails or file-type icons: first two visible files in Explorer name order, type-icon fallback when a thumbnail fails, Windows generic folder thumbnail for subfolder-only folders |
| Previews | Image format support | ✗ | ✓ | System folder previews support HEIC, AVIF, JPEG XL, JXR (including legacy `.wdp`) and camera RAW; general previews add JPEG XR via the Windows decoder |
| Grouping | Per-folder grouping with memory | ✗ | ✓ | The grouping switch affects only the current folder; state is stored in `folder_views.json`; unset folders stay ungrouped by default |
| Grouping | Extended grouping options | ✗ | ✓ | Choose the grouping column (Group by), keep folders in their own group, and apply grouping to subfolders |
| Welcome page | First-run preview | ✗ | ✓ | Welcome preview uses the Win10 palette and layout: white list, grey navigation pane, blue selection, list-row favorites and Recycle Bin row |
| Recycle Bin | Empty while the list is still loading | ✗ | ✓ | Can empty before the item count finishes loading; a background thread enumerates the bin then clears it; no-count confirmation; progress/cancel preserved; sidebar right-click empty works too |
| Recycle Bin | Windows-style empty/full icon | ✗ | ✓ | Sidebar, top tabs, drag ghost and collapsed rail all use the native-style Recycle Bin icon, following the empty/full state |
| Recycle Bin | Purge room-making hang fix | ✗ | ✓ | When the bin exceeds its limit, consecutive failed deletions abort the batch (`MAX_FAILED_STREAK = 8`); cancel stops immediately; no per-item retry delay |
| Recycle Bin | Partial-failure tally / admin filter off UI thread | ✗ | ✓ | Counting partly failed permanent deletes and the "continue as administrator" filter run off the UI thread with faster path matching; large bins no longer freeze the window |
| Build | No console in windowed debug builds | ✗ | ✓ | The `windowed` feature also uses the Windows subsystem for debug builds, so double-clicking opens no console |
| Build | Shader lookup after moving the build tree | ✗ | ✓ | Debug builds try `CARGO_MANIFEST_DIR` first, then search executable-relative trees for `shaders.hlsl` |
| Inherited | Tags / workspaces / favorite groups / Shelf / custom context-menu commands / welcome page / archives as folders / portable devices / FTP / column view | ✓ | ✓ | Inherited from upstream Arke 0.15.x |

- **Win10-style browse pane and sidebar**: flat paper surface, 24px light-grey column headers, compact rows, full-row blue selection, square corners and Win10 blue hover; light/dark aware and adapted to the new sidebar.
- **Native Windows icons by default**: files, folders, drives and shortcuts use Windows Shell icons with thumbnails taking priority; switch back to Arke icons in Settings › Appearance › File icons.
- **Per-folder grouping**: the grouping switch applies only to the current folder and is remembered; off by default. Choose the grouping column, keep folders in their own group, and apply it to subfolders.
- **Recycle Bin responsiveness**: the partly-failed purge tally and the "continue as administrator" filter run off the UI thread.
- **Debug builds**: `windowed` debug builds open no console window.
- **System folder previews**: in the default System icons mode, Windows folder icons show photo thumbnails or a file-type icon, including HEIC, AVIF, JPEG XL, JXR and camera RAW.
- **Inherits upstream 0.15.1 features**: tags, workspaces, favorite groups and the Shelf, custom context-menu commands, the welcome page, archives as folders, portable devices/FTP and more.

## Build from source

```powershell
cargo build -p arke-app --features windowed --release
```

## License

Derivative work of [Koimsurai/Arke](https://github.com/Koimsurai/Arke), licensed under **AGPL-3.0-only**. Unofficial release; please report issues in this repository.
