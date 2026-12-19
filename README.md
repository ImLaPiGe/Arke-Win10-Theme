<p align="center"><img src="crates/app/assets/brand/arke.svg" width="88" alt="Arke-Win10-Theme logo"></p>

<h1 align="center">Arke-Win10-Theme</h1>

<p align="center"><b>给 Arke 换上 Windows 10 文件资源管理器的外观</b><br>
社区 Fork，基于 <a href="https://github.com/Koimsurai/Arke">Koimsurai/Arke</a> 提交 <code>3f40e8d</code>，不是原版 Arke</p>

<p align="center">
  <a href="https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.13.0-win10.1"><img src="https://img.shields.io/badge/%E4%B8%8B%E8%BD%BD-Arke--Win10--Theme.exe-c2410c" alt="下载 Arke-Win10-Theme.exe"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 and 11">
  <img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0">
</p>

<p align="center"><b>简体中文</b> · <a href="#english">English</a> · <a href="https://github.com/Koimsurai/Arke">上游原版 Arke</a></p>

## 界面预览

![Win10 风格浏览页、侧边栏与横排收藏夹](docs/screenshot-main.png)

*Win10 风格浏览页：平面纸面、浅灰列头、紧凑行高、整行蓝色选中；侧边栏为 Windows 系统图标，收藏夹横排显示*

![下载文件夹按日期分组显示](docs/screenshot-downloads-grouped.png)

*下载文件夹按修改日期分组（分组按文件夹单独开启，默认不分组）*

## 下载

**[⬇ Arke-Win10-Theme.exe](https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.13.0-win10.1)**（约 45 MB，单文件绿色版）

双击即可运行，不依赖 Rust 环境。首次运行会在 `%APPDATA%\Arke` 生成配置，和原版 Arke 是同一个目录，如同时使用建议先备份。

## 和原版 Arke 的区别

- **Win10 风格浏览页与侧边栏**：平面纸面底色、24px 浅灰列头、紧凑行高、整行蓝色选中；明暗主题自适应。
- **Windows 系统图标**：文件、文件夹、磁盘使用 Windows Shell 原生图标；收藏夹和回收站也使用对应系统图标，有缩略图时缩略图优先。
- **横排收藏夹**：图标在左、名称在右的紧凑单行，拖拽插入改为上下方向。
- **按文件夹选择分组显示**：在视图选项浮层里点「分组显示」只对当前文件夹生效并记住，默认不分组；设置里旧的全局分组开关已移除。
- **顺带修复**：
  - 回收站部分文件删除失败时不再卡住窗口（路径前缀匹配从 UI 线程移到后台线程）
  - 移动构建目录后能找到 `shaders.hlsl`，不再报「没有注册类」
  - 调试版以 `windowed` 构建时不再弹出命令行窗口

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

**A community fork of [Arke](https://github.com/Koimsurai/Arke) that gives it the look and feel of Windows 10 File Explorer — not the original Arke.** Based on upstream commit `3f40e8d`.

[⬇ Download Arke-Win10-Theme.exe](https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.13.0-win10.1) (about 45 MB, single portable exe, no Rust needed).

## What changed

- **Win10-style browse pane and sidebar**: flat paper surface, 24px light-grey column headers, compact rows, full-row blue selection, light/dark aware.
- **System icons**: files, folders and drives use native Windows Shell icons; favorites and the recycle bin use the matching shell icons too, and thumbnails still win where available.
- **Horizontal favorites**: icon on the left, name on the right in a compact single row; drag-to-insert now works vertically.
- **Per-folder grouping**: the "Group items" switch in the view options flyout applies only to the current folder and is remembered; off by default. The old global grouping setting in Settings is removed.
- **Fixes**: a partly failed recycle-bin purge no longer freezes the window; `shaders.hlsl` is found after the build tree is moved; windowed debug builds open no console.

## Build from source

```powershell
cargo build -p arke-app --features windowed --release
```

## License

Derivative work of [Koimsurai/Arke](https://github.com/Koimsurai/Arke), licensed under **AGPL-3.0-only**. Unofficial release; please report issues in this repository.
