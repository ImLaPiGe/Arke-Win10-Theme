# Arke-Win10-Theme 0.15.0-win10.2 Release Notes

Built on `v0.15.0-win10.1` (synced with upstream Arke 0.15.0), this release polishes the Windows 10 look and default experience, and fixes a Recycle Bin hang.

> 中文版：[release-notes-win10-theme-0.15.2.md](release-notes-win10-theme-0.15.2.md)

## A closer Windows 10 File Explorer look by default

- **Compact density by default**: the app starts compact, with sidebar rows at the file list's compact height (21) and no gap between rows.
- **Windows blue accent by default**: the default accent is now Windows 10 blue (`#0078D4`), applied to selection, buttons and highlights.
- **Favorites as list rows by default**: the default favorites are compact list rows instead of framed tiles (tiles/grouping are still one click away).
- **Recycle Bin back under Favorites**: it is a labelled row with an icon instead of being hidden in the bottom icon bar; the bottom bar keeps only Shelf.
- **System Recycle Bin icon**: the empty/full Windows Recycle Bin icons are used and switch with the bin's state (when system icons are on).
- **Sidebar**: group headings use the light gray band with bold text; Home keeps Arke's original outline house icon in orange; drive rows no longer show the usage bar or free-space text (still in the tooltip) and match the other rows' height; the resting divider line between Network and Tabs is gone.
- **File list**: group headings use the Windows 10 style `Today (6)` (count in brackets, same size, regular weight) with the collapse chevron hidden until hover/collapse; sorted column headers are no longer bold.
- **Welcome preview**: the first-run preview window now uses the Win10 palette too (white list, gray navigation pane, blue selection, compact favorite rows and a Recycle Bin row).

## Fixes

- **Deleting files no longer hangs on "Move to Recycle Bin: cancelled"**: when the bin is over its limit and old items cannot be deleted (in use or access denied), the app used to retry each item and ignore cancellation, keeping the delete stuck and the background busy. Now a run of failures gives up on making room for that batch, cancellation stops at once, and failed items no longer cost a retry wait each.
- Counting partial purge failures and filtering permission-denied items still happen off the UI thread, so the window stays responsive.

## Download and upgrade

- Download `Arke-Win10-Theme.exe` (0.15.0, about 62 MB) from the release assets and run it.
- A first run starts fresh from the welcome page with these defaults; existing users who want the new defaults can remove `%APPDATA%\Arke` and reopen.
- Config still lives in `%APPDATA%\Arke`, shared with upstream Arke; back it up first if you use both.

## License and credits

- Upstream: [Koimsurai/Arke](https://github.com/Koimsurai/Arke) by Koimsurai.
- This is a derivative work under **AGPL-3.0-only**; source lives on the `win10-explorer-theme` branch of this repository.
- Unofficial release, not affiliated with the author; please report issues in this fork.
