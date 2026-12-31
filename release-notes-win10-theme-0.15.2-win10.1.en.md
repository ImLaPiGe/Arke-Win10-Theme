# Arke-Win10-Theme 0.15.2-win10.1 Release Notes

Built on `v0.15.1-win10.1`, this release syncs upstream Arke 0.15.2 and brings together the accumulated Win10 theme and experience fixes: parallel multi-task transfers, operation-center throughput graph, right-click toggle for sidebar drive space, emptying the Recycle Bin while it is still loading, Windows-style Recycle Bin icons, and folder-preview stability fixes.

> 中文发布说明：[release-notes-win10-theme-0.15.2-win10.1.md](release-notes-win10-theme-0.15.2-win10.1.md)

## Synced upstream Arke 0.15.2

- Merged upstream Arke 0.15.2 features and fixes (everything after upstream 0.15.1).
- **Recycle Bin behaves more like a folder**: a press selects at once, arrow keys with Shift or Ctrl select a range or only move, and Ctrl+drag flips the selection; double-click a column divider to fit it and Ctrl+numpad plus to fit all columns; follows folder settings for check boxes, row density, hidden extensions, and pointing selection, and highlights searched words; tooltips show type, size, deletion time, and original location; very large bins sort in the background; typing letters to jump, Ctrl+D, and custom delete shortcuts work in the bin.
- **Tags and views**: "List all" in tags searches the whole computer and reports items that cannot be found right now; the Type column moves into horizontal scrolling in narrow split panes instead of disappearing; the collapsed sidebar reopens from anywhere on it (with an option to keep this to the left window edge); folders with many subfolders show all of them in the sidebar.
- **Tabs and windows**: every closed tab can be reopened; fixed pinned tabs being lost before a window closed, pinned-tab text size, the place preview when dragging a tab over the preview pane or the other side, and the mouse wheel not scrolling tabs when the pointer is just above or below them.
- **Context menus**: Recycle Bin item menus match folder menus; commands pinned from app submenus (such as Bandizip) run; clicking an open group or "More options" while customizing closes it; native Windows commands such as "Delete permanently" work instead of reporting "Not implemented".
- **Preview and search**: long Markdown files preview fully with all pictures; long text previews inside archives no longer stop partway; DNG photos converted from other camera formats show thumbnails and previews; transparent JPEG XL backgrounds no longer turn black; search covers big text files, big documents, and the last pages of long PDFs, finds text in more PDF fonts, and the Code type filter covers more source and script files.
- **File operations and network**: Undo reaches back to the first operation since startup; very large copy, move, delete, and undo operations start without a long wait; sync status shows for every file in very large cloud folders; fixed occasional "path not found" failures when another operation starts at the same time; very large FTP folders list whole; network folders refresh changes made elsewhere; mapped network drives show a red cross when disconnected.
- **Settings and updates**: Spanish texts were corrected by a native speaker; an update blocked halfway rolls back to the previous version and restores it automatically.

## Upstream 0.15.2 with fork defaults kept

- Preserved the fork defaults: Win10 theme, system-icon folder previews, compact sidebar, Recycle Bin responsiveness fixes, and more.

## Parallel transfers and throughput graph

- Copies and moves on the same drive now run in parallel by default instead of waiting in a queue. You can re-enable "One task at a time on the same drive" (`queue_same_drive`) in Settings.
- Existing configuration files are migrated once to set `queue_same_drive` to `false` on first upgrade; manually setting it back to `true` afterward is preserved.
- Small-operation priority rules are kept: deletes, Recycle Bin operations, renames, same-drive moves, and copies of at most 64 MB and 2000 items do not wait behind large same-drive jobs; same-path conflicts still wait.
- The operation center now has a 30-second rolling throughput graph with grid, filled area and stroked line, plus the combined speed of all running jobs in the bottom-right corner.
- When multiple jobs are running, the top-bar speed and the bottom summary toast show the combined speed and overall progress of all running jobs; single-job details remain unchanged.

## Sidebar drive space and right-click toggle

- Sidebar drive rows stay text-only by default to match the Win10 look; hover tooltips still show capacity details.
- Added the right-click item "Show drive space and usage bar" to drive rows, sidebar empty space, and section headers; the choice is persisted.
- When enabled, a single line shows `free / total` capacity and a full-width usage bar beneath the label, turning to the warning color when nearly full. Row height is aligned with upstream compact layout.

## Recycle Bin updates

- The Recycle Bin can now be emptied before the item list finishes loading. The confirmation has no item count, and the whole bin is enumerated and purged on a background thread with operation-center progress and cancel support.
- When emptying from the sidebar menu before the list finishes, the app first checks whether the bin holds anything, then uses the count-free confirmation and background purge.
- Recycle Bin tab icons now use Windows system-style icons that follow the empty/full state across the sidebar, tabs, drag ghost, and collapsed rail.
- Kept the Recycle Bin responsiveness fixes: partial-failure tally and admin filtering run off the UI thread, a batch ends after 8 consecutive failures, and cancel stops immediately.

## Folder previews and stability fixes

- System-icon folder previews now scan the full directory and then take the first two visible files in Explorer name order, preventing files returned late by enumeration from being missed.
- Fixed the second preview sheet's top-left corner being incorrectly clipped or skipped in two-picture compositions.
- Hardened thumbnail input validation: side length is limited to 16–4096 pixels and size arithmetic checks for overflow, preventing out-of-bounds reads or crashes from malformed images.

## Download and upgrade

- Release asset: `Arke-Win10-Theme.exe` (single portable executable, 59,203,200 bytes, about 56 MB).
- Shares `%APPDATA%\Arke` with upstream Arke; the configuration migration above runs automatically on first launch.
- SHA-256: `53336bb4a4be6e2eb13b113d82b1d3ad6ac39e0ea5bd287cc1fbe5693fa6616e`

## License and credits

- Based on [Koimsurai/Arke](https://github.com/Koimsurai/Arke) 0.15.2, licensed under AGPL-3.0-only.
- Unofficial fork, not affiliated with the original author. Please report issues at [ImLaPiGe/Arke-Win10-Theme Issues](https://github.com/ImLaPiGe/Arke-Win10-Theme/issues).
