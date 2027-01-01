# Arke-Win10-Theme 0.15.2-win10.2 发布说明

基于 `v0.15.2-win10.1`，包含 Windows 原生 Win10 右键菜单、与 Arke 菜单分离的原生菜单配置与拖拽编辑，以及 Win10 直角搜索面板与默认搜索范围设置。本版本同时包含 `0.15.2-win10.1` 已同步的上游 Arke 0.15.2 与多任务并行传输等更新。

> English version: [release-notes-win10-theme-0.15.2-win10.2.en.md](release-notes-win10-theme-0.15.2-win10.2.en.md)

## Windows 原生 Win10 右键菜单

- 在文件或空白处点击右键时，直接弹出 Windows 10 传统原生菜单，包含 WinRAR、7-Zip 等 Shell 扩展。
- 使用 Windows 原生菜单外观：`#F3F3F3` 平底、白底悬停、黑字与 ClearType；字体、字号、行高可在设置中调整（默认 Segoe UI / 12 px / 20 px 行高）。
- 覆盖文件列表、侧栏、路径栏、Home、列视图等资源管理器相关入口；Shift 扩展菜单保持 Windows 原生样式。

## 原生菜单独立配置与拖拽编辑

- Windows 原生菜单配置与 Arke 自绘菜单配置完全分离，互不影响；关闭原生菜单后仍使用 Arke 自绘菜单。
- 设置页采用 Win10 风格级联预览，预览与真实菜单共用同一套规则。
- 支持整行拖拽排序、把行拖到下方「不显示的项目」隐藏、从隐藏区拖回恢复；行后可用 `＋` / `－` 增删分隔线，并支持恢复默认与撤销。
- 预览行标出 `Win原生` 与 `Arke` 来源；也可开启「把 Arke 菜单放进主菜单」，将 Arke 菜单项直接嵌入主菜单并自动去重，关闭时保留 `Arke` 二级菜单。

## Win10 直角搜索面板

- 搜索选项面板、搜索范围分段控件、快捷键键帽与筛选下拉菜单统一为 Win10 直角风格。
- 新增「设置 → 搜索 → 搜索框默认范围」，可选择当前文件夹、含子文件夹或整台电脑；空搜索框会从所选范围开始。

## 下载与升级

- 下载附件：`Arke-Win10-Theme.exe`（单文件绿色版，59,766,784 字节，约 57 MB）。
- 与上游共用 `%APPDATA%\Arke` 配置目录，已有配置可直接继续使用。
- SHA-256：`92268919bbf912a2367093e199e66e143328a93fc7997e4a586eba79442369d7`

## 许可证与致谢

- 基于 [Koimsurai/Arke](https://github.com/Koimsurai/Arke) 0.15.2 开发，沿用 AGPL-3.0-only 许可证。
- 非官方 Fork，与原作者无关；问题请提交到 [ImLaPiGe/Arke-Win10-Theme Issues](https://github.com/ImLaPiGe/Arke-Win10-Theme/issues)。
