# Arke-Win10-Theme 0.15.0-win10.3-rc.1 Pre-release Notes

This is a pre-release (test build) after `v0.15.0-win10.2`, not a stable release. It adds **JPEG XR preview support** and finishes the internal consolidation of the Win10 theme tokens and defaults to make future upstream syncs faster.

> 中文版：[release-notes-win10-theme-0.15.3-rc.1.md](release-notes-win10-theme-0.15.3-rc.1.md)

> ⚠️ Pre-release: casual users should stay on the stable `v0.15.0-win10.2`. Testers are very welcome to try this build and report issues.

## New: JPEG XR (`.jxr` / `.wdp`) previews and thumbnails

- `.jxr` and the older `.wdp` extension are now recognized as pictures: **thumbnails, preview pane and zoom** go through the JPEG XR codec Windows ships (`WMPhoto Decoder`), the same path HEIC and AVIF already use.
- Files without an extension are also recognized from the JPEG XR signature (`II BC 01` / `MM 01 BC`).
- `.jxl` (JPEG XL) was already supported and needs no extra work here (it relies on a JPEG XL decoder installed in Windows; a PC with `jxl-winthumb` installed previews them directly).
- I generated `.jxr`, `.wdp` and `.jxl` samples and checked the code path locally; real JPEG XR files from your own collection are welcome for testing.

## Internal cleanup (faster upstream syncs)

- **Theme tokens consolidated**: the 115 `win10_*` call sites spread over app files are down to 29; base tokens in `crates/ui/src/theme.rs` now return the Win10 values directly (square corners, blue selection, flat gray lines, Explorer text grays). Upstream refactors of those files should conflict far less.
- **Defaults centralized**: new `crates/app/src/fork_defaults.rs` holds the fork's defaults (Windows blue, compact density, system icons, list favorites, Recycle Bin row), so a future upstream sync only has to check that one file.
- Visible effect: because the base tokens are global, **settings pages, menus and dialogs are now square with the Win10 lines and text grays too**, flatter and more consistent than win10.2.

## Download and upgrade

- Download `Arke-Win10-Theme.exe` (about 62 MB) from the release assets and run it.
- Config stays in `%APPDATA%\Arke`; defaults did not change this time, so existing configs keep working.

## License and credits

- Upstream: [Koimsurai/Arke](https://github.com/Koimsurai/Arke) by Koimsurai.
- This is a derivative work under **AGPL-3.0-only**; source lives on the `win10-explorer-theme` branch of this repository.
- Unofficial release, not affiliated with the author; please report issues in this fork.
