# Arke-Win10-Theme 0.15.1-win10.1 Release Notes

Syncs upstream **Arke 0.15.1** (101 commits, 72 fixes) and adds **system folder previews**: in the default System icons mode, Windows folder icons now show photo thumbnails or a file-type icon for their contents.

> 中文说明：[release-notes-win10-theme-0.15.1.md](release-notes-win10-theme-0.15.1.md)

## New: system folder previews

- With the default "System icons" mode, Windows folder icons are no longer blank: folders with photos show a thumbnail collage, while folders with documents or archives show the matching file-type icon.
- Supports HEIC, AVIF, JPEG XL, JXR (including legacy `.wdp`) and camera RAW images, and any format with a Windows thumbnail handler.
- Follows the rule observed in Windows 10 File Explorer: the first two visible files in name order are used for the preview.
- Arke's own icons are still available in Settings › Appearance › File icons; the preview cache is shared with the file grid.

## Upstream Arke 0.15.1

All 101 upstream commits (including 72 fixes) are merged. Highlights:

- **Tabs & windows**: pinned Home and Recycle Bin tabs no longer turn back into folders after reopening; child-folder tabs no longer get stuck on "This folder is empty" after a parent is deleted; personal folders keep their own tab icon.
- **Views, icons & appearance**: columns in split view get their own context menu and keyboard shortcuts; the "Folders" header appears once when folders and files are mixed; each folder remembers its view; folder icons show JPEG XL, HEIC, AVIF and camera RAW images.
- **Context menu**: "More options" no longer shows "No other options" when expanded inline; pinned commands no longer rename themselves after opening; dark themes can see black Windows icons such as Share; Cut is added to the Recycle Bin menu.
- **Preview**: in icon view, Space preview navigates item by item with Up/Down; Space preview works with full-width IME mode; small images are shown at native size in the preview pane; spreadsheet preview row numbers stay aligned after scrolling.
- **Sidebar**: network locations without drive letters show an icon when collapsed; "Expand to current folder" also scrolls network-drive folders into view; folder names update immediately after a language switch.
- **Search**: external drives can be safely ejected while included in whole-PC search; the index no longer rebuilds repeatedly on busy disks.
- **File operations & archives**: files copied from phones or servers keep their modified dates; wrong-password RAR prompts no longer repeat endlessly; a partly-finished cut can be resumed by pasting again; F2 works after Ctrl+A without a prior click; archives can be deleted or moved right after use; Home, Settings and Recycle Bin pages also show transfer progress and pause/cancel controls.
- See the upstream 0.15.1 changelog for the full list.

## Kept from the Win10 theme

- Compact rows, Windows blue selection and hover, list-style favourites, and the Recycle Bin system-icon row.
- All existing fork defaults stay: per-folder grouping, Win10-style browse pane, system icons on by default.

## Download & upgrade

- Download `Arke-Win10-Theme.exe` (about 56 MB (59,189,703 bytes)) from the release assets and run it directly.
- Settings still live in `%APPDATA%\Arke`; existing configuration carries over.

## License & credits

- Upstream: [Koimsurai/Arke](https://github.com/Koimsurai/Arke) by Koimsurai.
- This is a derivative work under **AGPL-3.0-only**; source lives on the `win10-explorer-theme` branch.
- Unofficial release, not affiliated with the original author; please file issues in this fork.
- SHA-256: `d03c65dc48b88e3b5f4f0104df5452a5b3e1aff0e4f6fe7bef6337393d639db9`