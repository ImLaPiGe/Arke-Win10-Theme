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
