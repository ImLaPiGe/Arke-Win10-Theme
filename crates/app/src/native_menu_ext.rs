//! Experimental native Windows 10 context menu bridge for Arke's own commands.
//!
//! Kept apart from upstream files on purpose: the native-menu code only calls a few tiny hooks in
//! `shell.rs`, `shell_host.rs` and the explorer/sidebar menus, so future upstream merges stay
//! easy. The menu sent to the shell host is a plain serializable tree; each leaf is mapped by its
//! flattened index back to an Arke command in this process.

use serde::{Deserialize, Serialize};

/// What happened when the native Windows context menu closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum NativeMenuOutcome {
    /// Closed without running anything.
    Dismissed,
    /// A shell command ran.
    Ran,
    /// A leaf of the `Arke` submenu was picked: its flattened index.
    ArkeAction(usize),
}

/// Arke rows added to the native menu: top-level rows before the shell's items and/or the `Arke`
/// submenu after them.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub(crate) struct ArkeNativeExtras {
    pub(crate) leading: Vec<ArkeNativeEntry>,
    /// Arke rows embedded in the main menu's top level (instead of / in addition to the submenu).
    pub(crate) top_extra: Vec<ArkeNativeEntry>,
    pub(crate) menu: Option<ArkeNativeMenu>,
}

/// Look of the native Windows context menu and the Arke submenu drawn in it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NativeMenuStyle {
    pub(crate) font: String,
    pub(crate) font_size: f32,
    pub(crate) row_height: f32,
    pub(crate) extras: ArkeNativeExtras,
    /// Windows shell rows hidden in Settings › Context menu, by pin key.
    pub(crate) hidden_shell: Vec<String>,
    /// Custom order and separators of the top-level Windows shell rows (`row:<key>` / `-`).
    pub(crate) main_layout: Vec<String>,
}

impl NativeMenuStyle {
    pub(crate) fn from_settings(
        font: String,
        font_size: u16,
        row_height: u16,
        extras: ArkeNativeExtras,
        hidden_shell: Vec<String>,
        main_layout: Vec<String>,
    ) -> Self {
        Self {
            font,
            font_size: f32::from(font_size),
            row_height: f32::from(row_height),
            extras,
            hidden_shell,
            main_layout,
        }
    }
}

/// The `Arke` submenu embedded in the native Windows 10 menu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ArkeNativeMenu {
    pub(crate) title: String,
    pub(crate) entries: Vec<ArkeNativeEntry>,
}

/// One row of [`ArkeNativeMenu`]. Leaves are counted depth-first for [`NativeMenuOutcome`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum ArkeNativeEntry {
    Item {
        label: String,
        #[serde(default = "yes")]
        enabled: bool,
        #[serde(default)]
        checked: bool,
    },
    Submenu {
        label: String,
        #[serde(default = "yes")]
        enabled: bool,
        entries: Vec<ArkeNativeEntry>,
    },
    Separator,
}

fn yes() -> bool {
    true
}

impl ArkeNativeMenu {
    pub(crate) fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            entries: Vec::new(),
        }
    }

    pub(crate) fn item(
        &mut self,
        label: impl Into<String>,
        enabled: bool,
        checked: bool,
    ) -> &mut Self {
        self.entries.push(ArkeNativeEntry::Item {
            label: label.into(),
            enabled,
            checked,
        });
        self
    }

    pub(crate) fn separator(&mut self) -> &mut Self {
        self.entries.push(ArkeNativeEntry::Separator);
        self
    }

    /// Drops leading/trailing/consecutive separators so the native menu looks tidy.
    pub(crate) fn tidy(mut self) -> Self {
        fn tidy_entries(entries: Vec<ArkeNativeEntry>) -> Vec<ArkeNativeEntry> {
            let mut out: Vec<ArkeNativeEntry> = Vec::with_capacity(entries.len());
            for entry in entries {
                match entry {
                    ArkeNativeEntry::Separator => {
                        if !out.is_empty() && !matches!(out.last(), Some(ArkeNativeEntry::Separator))
                        {
                            out.push(ArkeNativeEntry::Separator);
                        }
                    }
                    ArkeNativeEntry::Submenu {
                        label,
                        enabled,
                        entries,
                    } => {
                        let entries = tidy_entries(entries);
                        if !entries.is_empty() {
                            out.push(ArkeNativeEntry::Submenu {
                                label,
                                enabled,
                                entries,
                            });
                        }
                    }
                    item => out.push(item),
                }
            }
            if matches!(out.last(), Some(ArkeNativeEntry::Separator)) {
                out.pop();
            }
            out
        }
        self.entries = tidy_entries(std::mem::take(&mut self.entries));
        self
    }

    /// Number of selectable leaves, depth-first: the indices [`NativeMenuOutcome::ArkeAction`]
    /// carries.
    #[cfg(test)]
    pub(crate) fn leaf_count(&self) -> usize {
        fn count(entries: &[ArkeNativeEntry]) -> usize {
            entries
                .iter()
                .map(|entry| match entry {
                    ArkeNativeEntry::Item { .. } => 1,
                    ArkeNativeEntry::Submenu { entries, .. } => count(entries),
                    ArkeNativeEntry::Separator => 0,
                })
                .sum()
        }
        count(&self.entries)
    }
}

/// Converts one serializable row to the platform's native-extra entry.
#[cfg(windows)]
pub(crate) fn platform_entry(entry: &ArkeNativeEntry) -> crate::platform::context_menu::NativeExtraEntry {
    use crate::platform::context_menu::NativeExtraEntry;
    match entry {
        ArkeNativeEntry::Item {
            label,
            enabled,
            checked,
        } => NativeExtraEntry::Item {
            label: label.clone(),
            enabled: *enabled,
            checked: *checked,
        },
        ArkeNativeEntry::Submenu {
            label,
            enabled,
            entries,
        } => NativeExtraEntry::Submenu {
            label: label.clone(),
            enabled: *enabled,
            entries: entries.iter().map(platform_entry).collect(),
        },
        ArkeNativeEntry::Separator => NativeExtraEntry::Separator,
    }
}

/// Converts the serializable app menu to the platform's native-extra tree.
#[cfg(windows)]
pub(crate) fn platform_extra(menu: &ArkeNativeMenu) -> crate::platform::context_menu::NativeExtraMenu {
    use crate::platform::context_menu::NativeExtraMenu;
    NativeExtraMenu {
        title: menu.title.clone(),
        entries: menu.entries.iter().map(platform_entry).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidy_and_leaves() {
        let mut menu = ArkeNativeMenu::new("Arke");
        menu.separator()
            .item("A", true, false)
            .separator()
            .separator()
            .item("B", true, true)
            .separator();
        let menu = menu.tidy();
        assert_eq!(menu.entries.len(), 3);
        assert_eq!(menu.leaf_count(), 2);
        assert!(matches!(menu.entries[0], ArkeNativeEntry::Item { .. }));
        assert!(matches!(menu.entries[1], ArkeNativeEntry::Separator));
        assert!(matches!(menu.entries[2], ArkeNativeEntry::Item { .. }));
    }
}
