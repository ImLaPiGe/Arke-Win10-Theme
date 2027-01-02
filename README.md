<p align="center"><img src="crates/app/assets/brand/arke.svg" width="72" alt="Arke-Win10-Theme logo"></p>

<h1 align="center">Arke-Win10-Theme</h1>

<p align="center">给 Arke 换上 Windows 10 文件资源管理器的外观<br>
基于 <a href="https://github.com/Koimsurai/Arke">Koimsurai/Arke</a> 0.15.2 的社区分支，不是原版 Arke</p>

<p align="center"><b>简体中文</b> · <a href="#english">English</a></p>

## 一眼看懂

- **像 Win10 资源管理器**：直角蓝白界面、紧凑列表、系统图标和文件夹预览。
- **右键菜单可选**：首次启动的欢迎页可直接选 Windows 10 原版菜单或 Arke 自绘菜单；原版菜单字体、字号、行高可调，配置页支持拖拽排序、隐藏恢复、分隔线增删，打不开时会自动回退到 Arke 菜单。
- **直角搜索面板**：搜索选项面板统一为 Win10 直角样式，默认搜索范围可在设置中选择。
- **同盘并行传输**：同一磁盘的多个复制 / 移动默认同时进行，操作中心显示 30 秒吞吐曲线。

## 下载

**推荐直接下载 `0.15.2-win10.2`**：Windows 10 / 11 单文件绿色版，约 57 MB，双击运行，不需要安装 Rust。

**[下载 Arke-Win10-Theme.exe](https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.15.2-win10.2)** · [更新日志](release-notes-win10-theme-0.15.2-win10.2.md)

- 配置目录与原版共用 `%APPDATA%\Arke`；如同时使用，建议先备份。
- 这是最新正式版，已包含 `0.15.2-win10.1` 的全部内容。

## 界面预览

![Win10 风格浏览页与侧边栏](docs/screenshot-main-win10.png)

![下载文件夹按日期分组显示](docs/screenshot-grouped-win10.png)

<details>
<summary>更多界面截图（右键菜单与搜索设置）</summary>

![Windows 原生菜单设置](docs/screenshot-native-menu-settings.png)

![自定义 Windows 菜单顺序](docs/screenshot-native-menu-editor.png)

![搜索设置](docs/screenshot-search-settings.png)

</details>

## 和原版 Arke 的区别

核心功能与上游一致，主要差别在默认外观和交互；下面这些都可以在设置里按自己的习惯调整。

| 你看到的地方 | 这个分支的默认做法 | 想改回去？ |
| :--- | :--- | :--- |
| 界面 | Win10 直角蓝白、紧凑行高、整行蓝选 | 设置里可换主题、强调色和密度 |
| 右键菜单 | 欢迎页选择 Windows 原版或 Arke 自绘，原版菜单可拖拽配置 | 设置 › 右键菜单随时切换 |

## 右键菜单怎么改

1. 打开 **设置 › 右键菜单**：打开或关闭“使用 Windows 10 原版右键菜单”，即可在 Windows 原版菜单和 Arke 自绘菜单之间切换。
2. 使用原版菜单时，点 **自定义 Windows 菜单顺序** 右侧的“编辑…”：拖动行调整顺序，行内 `＋` / `－` 增删分隔线，把不常用的项目拖到“隐藏项目”即可收起。
3. 改乱了按 `Ctrl+Z` 撤销，或点“重置”恢复默认。原版菜单打不开时会自动回退到 Arke 菜单并给出提示；想体验回退，可用环境变量 `ARKE_FORCE_NATIVE_MENU_FAIL=1` 启动 Arke。
| 搜索面板 | Win10 直角浮层，可设默认搜索范围 | 默认范围可选当前文件夹 / 含子文件夹 / 整台电脑 |
| 侧栏 | 收藏夹为紧凑列表，回收站放在收藏夹下方 | 可切回磁贴 / 分组 |
| 磁盘容量 | 默认只显示盘符，悬停看容量 | 右键磁盘或侧栏空白开启容量文字与用量条 |
| 图标与预览 | Windows 系统图标、文件夹双图预览 | 可切回 Arke 图标 |
| 传输 | 同盘多任务并行，带吞吐曲线 | 可恢复同盘一次一个任务 |
| 分组 | 按文件夹记忆，默认不分组 | 可在文件列表开启分组 |

## 从源码构建

```powershell
cargo build -p arke-app --features windowed --release
```

本地调试或预览可用 `cargo build --profile release-fast -p arke-app` 加快编译（不用于发布）。发布版着色器需要 Windows SDK 的 `fxc.exe`，或用 `GPUI_FXC_PATH` 指定兼容编译器。

## 许可证与致谢

基于 [Koimsurai/Arke](https://github.com/Koimsurai/Arke) 开发，沿用 **AGPL-3.0-only** 许可证；非官方发布，与原作者无关。问题请提交到 [Issues](https://github.com/ImLaPiGe/Arke-Win10-Theme/issues)。

---

<a id="english"></a>

# Arke-Win10-Theme (English)

**A community fork of [Arke](https://github.com/Koimsurai/Arke) that gives it the look and feel of Windows 10 File Explorer — not the original Arke.** Based on upstream Arke 0.15.2.

## At a glance

- **Win10 Explorer look**: square blue-and-white interface, compact rows, system icons and folder previews.
- **Context menu of your choice**: pick the classic Windows 10 menu or Arke's own on the welcome page; the classic menu has adjustable font, size and row height, drag-to-reorder editing, and falls back to Arke's menu automatically if Windows can't show it.
- **Square search panel**: Win10-style square search options; the default search scope is selectable in Settings.
- **Parallel transfers**: multiple copies or moves on the same drive run together by default, with a 30-second throughput graph.

## Download

**Recommended: `0.15.2-win10.2`** — single portable exe for Windows 10 / 11, about 57 MB, no Rust needed.

**[Download Arke-Win10-Theme.exe](https://github.com/ImLaPiGe/Arke-Win10-Theme/releases/tag/v0.15.2-win10.2)** · [Release notes](release-notes-win10-theme-0.15.2-win10.2.en.md)

- Shares `%APPDATA%\Arke` with upstream Arke; back it up first if you use both.
- Latest stable release; includes everything from `0.15.2-win10.1`.

## How it differs from Arke

Core features match upstream; defaults for look and interaction differ. Each can be changed back in Settings.

| Where | Default in this fork | To change it back |
| :--- | :--- | :--- |
| Look | Square Win10 blue/white UI, compact rows, full-row blue selection | Change theme, accent color or density in Settings |
| Context menu | Pick classic Windows or Arke's own on the welcome page; the classic one is drag-configurable | Switch anytime in Settings › Context menu |

## How to change the right-click menu

1. Open **Settings › Context menu** and turn **Use the Windows 10 native context menu** on or off to switch between the classic Windows menu and Arke's own.
2. With the classic menu on, click **Edit…** next to **Customize Windows menu order**: drag rows to reorder, use `+` / `-` to add or remove separators, and drag unused items to **Hidden items**.
3. Press `Ctrl+Z` to undo, or **Reset** to restore the defaults. If Windows can't show its menu, Arke falls back automatically and shows a notice; start Arke with `ARKE_FORCE_NATIVE_MENU_FAIL=1` to try the fallback.
| Search panel | Square Win10 flyout with configurable default scope | Default scope: This folder / Subfolders / This PC |
| Sidebar | Compact Favorites list, Recycle Bin below Favorites | Switch back to tiles / groups |
| Drive space | Text-only drive labels; hover for details | Right-click a drive or sidebar empty space for capacity text and usage bar |
| Icons and previews | Windows system icons and two-photo folder previews | Switch back to Arke icons |
| Transfers | Parallel same-drive jobs with a throughput graph | Restore one-at-a-time same-drive transfers |
| Grouping | Remembered per folder, off by default | Turn grouping on in the file list |

## Build from source

```powershell
cargo build -p arke-app --features windowed --release
```

For local debugging or preview only, `cargo build --profile release-fast -p arke-app` is faster (not for releases). Release shaders need `fxc.exe` from the Windows SDK, or set `GPUI_FXC_PATH` to a compatible compiler.

## License

Derivative work of [Koimsurai/Arke](https://github.com/Koimsurai/Arke), licensed under **AGPL-3.0-only**. Unofficial release; please report issues in this repository.
