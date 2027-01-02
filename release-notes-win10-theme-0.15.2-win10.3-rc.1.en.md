# Arke-Win10-Theme 0.15.2-win10.3-rc.1 Release Notes (Pre-release)

Built on `v0.15.2-win10.2`, this pre-release focuses on the right-click menu experience: choose the menu style from the welcome tour, automatic fallback to the Arke menu when the native menu fails, plus a settings guide and drag-and-drop editing fixes. It also includes search grouping and settings polish.

> This is a pre-release for early testing and feedback. For daily use, stay on the stable `v0.15.2-win10.2`.
>
> 中文发布说明：[release-notes-win10-theme-0.15.2-win10.3-rc.1.md](release-notes-win10-theme-0.15.2-win10.3-rc.1.md)

## Choose the context menu style in the welcome tour

- The first-run welcome tour now includes a "Context menu" step where you choose between the Arke-drawn menu and the Windows native menu; the choice is saved immediately.
- A live preview on the right updates with the selection, and a three-step guide below explains how to change and customize it later.
- The welcome steps are now: Habits → Look → Context menu → Open folder → Meet Arke.

## Automatic fallback when the native menu fails

- When the Windows native context menu fails or is unavailable, both the file list and sidebar entries automatically fall back to the Arke-drawn menu and show a notice: "The Windows native context menu is temporarily unavailable; switched to the Arke menu." No more clicks that do nothing.
- In normal mode the Windows 10 native menu is still preferred, with Shell extensions such as WinRAR and 7-Zip intact; existing font, size, row height and order settings continue to work.

## Settings guide and drag editing fixes

- "Settings → Context menu" adds a "How to change the context menu" guide card summarizing the three steps: switch the style, drag to reorder, hide items.
- Fixed drag-and-drop in "Customize Windows menu order" where rows were hard to grab or drop: rows now have explicit drag handles, a blue drop indicator while dragging, reordering across main-menu and Arke-submenu rows, drag to the hidden tray and back, and `＋` / `－` to add or remove separators.
- Reordering and hiding follow the same rules, with `Ctrl+Z` undo and reset to defaults.

## Search and settings polish

- When the default search scope is This PC, results from the current folder and its subfolders are shown first, followed by whole-PC results, clearly separated by a divider row.
- Search scope adds an independent "Include subfolders" toggle that can be controlled separately from the current folder.
- Related settings options and guide entries share the square Win10 layout.

## Download and upgrade

- Release asset: `Arke-Win10-Theme.exe` (single portable executable, 59,892,736 bytes, about 57 MB).
- Shares `%APPDATA%\Arke` with upstream Arke; existing configurations continue to work. To roll back, re-download the stable `v0.15.2-win10.2`.
- SHA-256: `9ea0b5dcd8b595d9a73261e649ec1b7e37e8b4ea9fb28af911c9281af8e18b5d`

## License and credits

- Based on [Koimsurai/Arke](https://github.com/Koimsurai/Arke) 0.15.2, licensed under AGPL-3.0-only.
- Unofficial fork, not affiliated with the original author. Please report issues at [ImLaPiGe/Arke-Win10-Theme Issues](https://github.com/ImLaPiGe/Arke-Win10-Theme/issues).
