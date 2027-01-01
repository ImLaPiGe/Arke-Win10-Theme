# Arke-Win10-Theme 0.15.2-win10.2 Release Notes

Built on `v0.15.2-win10.1`, this release adds the Windows native Win10 context menu, a separate native-menu editor with drag-and-drop editing, and a square Win10 search panel with a default search scope setting. It also includes the upstream Arke 0.15.2 sync and parallel multi-task transfers from `0.15.2-win10.1`.

> 中文发布说明：[release-notes-win10-theme-0.15.2-win10.2.md](release-notes-win10-theme-0.15.2-win10.2.md)

## Native Windows 10 context menu

- Right-clicking a file or empty space opens the real classic Windows 10 native menu, including Shell extensions such as WinRAR and 7-Zip.
- Uses the native Windows menu look: `#F3F3F3` flat background, white hover, black text and ClearType; font, font size and row height are adjustable in Settings (defaults: Segoe UI / 12 px / 20 px row height).
- Covers the file list, sidebar, path bar, Home, column views and other Explorer surfaces; the Shift extended menu keeps the native Windows style.

## Separate native menu configuration and drag editing

- Native Windows menu settings are fully separate from Arke's own menu settings; turning the native menu off falls back to the Arke-drawn menu.
- The settings page uses a Win10-style cascading preview that shares the same rules as the real menu.
- Supports whole-row drag-and-drop reordering, dragging a row into the "Hidden items" tray below to hide it, dragging back to restore, `＋` / `－` to add or remove separators, reset and undo.
- Rows are tagged `Win原生` / `Arke`; optional "Put Arke menu in the main menu" embeds Arke items into the main menu with automatic deduplication, while turning it off keeps the `Arke` submenu.

## Square Win10 search panel

- The search options panel, scope segmented control, shortcut keycaps and filter dropdowns share square Win10 corners.
- "Settings → Search → Default search scope" selects This folder, Subfolders or This PC; an empty search box starts in the chosen scope.

## Download and upgrade

- Release asset: `Arke-Win10-Theme.exe` (single portable executable, 59,766,784 bytes, about 57 MB).
- Shares `%APPDATA%\Arke` with upstream Arke; existing configurations continue to work.
- SHA-256: `92268919bbf912a2367093e199e66e143328a93fc7997e4a586eba79442369d7`

## License and credits

- Based on [Koimsurai/Arke](https://github.com/Koimsurai/Arke) 0.15.2, licensed under AGPL-3.0-only.
- Unofficial fork, not affiliated with the original author. Please report issues at [ImLaPiGe/Arke-Win10-Theme Issues](https://github.com/ImLaPiGe/Arke-Win10-Theme/issues).
