// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Everything the Win10 theme fork changes about upstream's **defaults**, in one place.
//!
//! When syncing a new upstream version, check this file first: the look itself lives in the
//! "Windows 10" token section of `crates/ui/src/theme.rs` (where the base tokens return the Win10
//! values, so upstream call sites stay untouched). Intentional differences from upstream's own
//! defaults:
//!
//! - accent: Windows 10 blue instead of the Arke orange;
//! - density: compact instead of standard;
//! - file icons: the system's instead of Arke's own;
//! - favorites: the default favorites start as compact list rows instead of framed tiles;
//! - sidebar bottom row: only the Shelf; the Recycle Bin stays a labelled row under the
//!   favorites, as in Windows Explorer.

use gpui::App;

use crate::layout::Item;
use crate::settings::{FileIcons, SettingsStore};
use crate::shell::Place;
use crate::theme::Density;

/// Accent new installs open with: Windows 10's `#0078d4`.
pub(crate) const DEFAULT_ACCENT: u32 = 0x0078_d4;
/// Density new installs open with.
pub(crate) const DEFAULT_DENSITY: Density = Density::Compact;
/// File icons new installs open with.
pub(crate) const DEFAULT_FILE_ICONS: FileIcons = FileIcons::System;
/// Keep large transfers on the same drive running together instead of taking turns: the fork's
/// "tasks run at once" default. The switch stays in Settings for anyone who prefers the old line.
pub(crate) const DEFAULT_QUEUE_SAME_DRIVE: bool = false;

/// Sections in the sidebar's bottom row until the user moves one: the Shelf alone. The Recycle
/// Bin starts as a row under the favorites ([`crate::layout::foot`]).
pub(crate) fn default_sidebar_foot() -> Vec<Item> {
    vec![Item::Shelf]
}

/// This Win10 theme fork shows the favorites as compact rows, not framed tiles: the first time
/// the places are known, the default tiles (`favorites: None`) become rows of the list. A user's
/// own favorites and groups are left as they are.
pub(crate) fn default_favorites_as_list(places: &[Place], cx: &mut App) {
    if places.is_empty() {
        return;
    }
    let store = SettingsStore::global(cx);
    if store.read(cx).settings.favorites.is_some() {
        return;
    }
    store.update(cx, |store, cx| {
        store.update(|s| s.set_favorites_in_list(true, places), cx);
    });
}
