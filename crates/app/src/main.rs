// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! `arke.exe`. Everything is in the library (`arke_app`, `lib.rs`); this only starts it, so
//! tests and benchmarks can use the same code.

// No console window in release builds; debug builds keep one for the log, unless the `windowed`
// feature is on: a debug build meant to be double-clicked then opens no console either.
#![cfg_attr(
    any(not(debug_assertions), feature = "windowed"),
    windows_subsystem = "windows"
)]

fn main() -> std::process::ExitCode {
    arke_app::run()
}
