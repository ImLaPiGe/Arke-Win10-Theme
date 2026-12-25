# Arke-Win10-Theme 0.15.0 Release Notes

Synced with upstream [Koimsurai/Arke](https://github.com/Koimsurai/Arke) **0.15.0** (`b5cf70eb`). This merges **1,587 upstream commits** since the fork's previous upstream base `3f40e8d` (0.13 era) and ports the Win10 theme onto the new UI.

> 中文版本：[release-notes-win10-theme-0.15.md](release-notes-win10-theme-0.15.md)

## Kept and adjusted in this fork

- **Win10 look**
  - The browse pane keeps its flat surface, 24px light-grey column headers, compact rows, full-row square blue selection and light/dark adaptation.
  - The new sidebar (workspaces, favorites, groups) is re-skinned: square corners, Win10 blue selection, light-blue hover and compact grey group headings.
  - The list, status bar, preview pane and sidebar headings follow the 0.15 layout.
- **System icons by default**
  - Files, folders, drives and shortcuts default to native Windows Shell icons (`FileIcons::System`); thumbnails still win. You can switch back to Arke icons in Settings › Appearance › File icons.
  - Upstream 0.15's own system-icon support replaces the old fork patch, which is no longer maintained separately.
- **Recycle Bin freeze fix extended**
  - The partly-failed purge tally still runs on the background thread, and the new "continue as administrator" filter (`admin::refused`) now stays off the UI thread as well.
- **Per-folder grouping now comes from upstream**
  - The "Group" switch in the view-options flyout affects only the current folder and is remembered; off by default.
  - New: choose the grouping column in the Sort panel ("Group by"), keep folders in their own group, and tick "Also apply to subfolders".
  - The old fork's global grouping setting is removed; leftover `group_rows` fields in old `folder_views.json` files are ignored.
- **Favorites layout change**
  - The 0.13 single-line horizontal favorites did not carry over to 0.15; favorites now use the upstream style with groups, collapsing, drag reordering and custom icons.
- **Debug builds**
  - `windowed` debug builds still open without a console window.

## Main additions from upstream 0.15

- **Tags**: tag files and folders, and search with `tag:xxx`.
- **Workspaces**: icons at the bottom of the sidebar switch and remember whole sets of tabs.
- **Favorites and Shelf**: group/collapse favorites; collect files on the Shelf and copy or move them together.
- **Custom context-menu commands**: add programs/scripts, reorder entries, use submenus and limit by file type.
- **Welcome page**: four-step first-run setup with a live preview.
- **View enhancements**: hover details tip, Git/Subversion/cloud status marks, Windows file icons, pure-black dark theme.
- **Archives and devices**: open/edit archives like folders, portable devices, FTP locations, customizable menu order.
- **Columns view**: a column for every path level.
- Plus many fixes and polish; see upstream `CHANGELOG.md` for the full list.

## Download and upgrade

- Local build: `Arke-Win10-Theme.exe` (61.9 MB, 0.15.0, also deployed to `D:\Free_APP\Arke\Arke.exe`).
- The GitHub Release page still hosts the 0.13.0 asset; these notes are for the upcoming 0.15.0 package.
- Config still lives in `%APPDATA%\Arke`, shared with upstream Arke; back it up first if you use both.
- Known baseline failure: `tests::listing::chinese_file_names_sort_without_panic` (locale-dependent on this machine, not introduced here).

## License and credits

- Upstream project: [Koimsurai/Arke](https://github.com/Koimsurai/Arke) by Koimsurai.
- This is a derivative work under **AGPL-3.0-only**; source is in the `win10-explorer-theme` branch of this repository.
- Unofficial release, not affiliated with the upstream author; please report issues in this fork.
