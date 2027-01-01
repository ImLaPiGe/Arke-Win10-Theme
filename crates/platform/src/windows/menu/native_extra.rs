//! Arke-specific entries appended to the native Windows 10 context menu.
//!
//! Isolated from the upstream menu reader: our submenu is just a `ShellMenuEntry` tree with
//! reserved command ids. Selecting a leaf returns its flattened ordinal to Arke, which runs the
//! matching command in its own process.

use std::collections::HashSet;

use crate::types::{ShellMenuEntry, tidy_separators};

/// A submenu added to the native menu for commands of the host app (Arke's own menu).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeExtraMenu {
    /// Submenu label shown in the native menu.
    pub title: String,
    /// Rows of the submenu.
    pub entries: Vec<NativeExtraEntry>,
}

/// One row of [`NativeExtraMenu`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NativeExtraEntry {
    /// A horizontal line between groups.
    Separator,
    /// A command leaf. Its flattened index is returned as [`NativeOutcome::Extra`].
    Item {
        /// Row text.
        label: String,
        /// Whether the row can be picked.
        enabled: bool,
        /// Whether the row shows a check mark.
        checked: bool,
    },
    /// A nested submenu.
    Submenu {
        /// Submenu label.
        label: String,
        /// Whether the submenu can be opened.
        enabled: bool,
        /// Rows inside it.
        entries: Vec<NativeExtraEntry>,
    },
}

/// What happened when a native Windows menu closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeOutcome {
    /// Closed without running anything.
    Dismissed,
    /// A shell command ran.
    Ran,
    /// A leaf of the app's own submenu was picked, by its flattened index.
    Extra(usize),
}

/// Look of the owner-drawn Windows context menu: font family (empty for `Segoe UI`), font size and
/// row height, the last two in logical pixels at 100% (scaled by the system DPI).
#[derive(Clone, Debug, PartialEq)]
pub struct NativeStyle {
    /// Font family name; empty picks `Segoe UI`.
    pub font: String,
    /// Font size in logical pixels.
    pub font_size: f32,
    /// Row height in logical pixels.
    pub row_height: f32,
    /// Optional Arke submenu appended to the native menu.
    pub extra: Option<NativeExtraMenu>,
    /// Optional top-level rows inserted before the shell's own items.
    pub leading: Vec<NativeExtraEntry>,
    /// Arke rows placed in the main menu (after the shell's own rows until the user's main
    /// layout puts them elsewhere).
    pub top_extra: Vec<NativeExtraEntry>,
    /// Windows shell rows hidden in Settings › Context menu, by their pin key.
    pub hidden: Vec<String>,
    /// Custom order and separators of the shell's own top-level rows: `row:<order key>` and `-`.
    /// Empty keeps the order Windows returned.
    pub main_layout: Vec<String>,
}

impl Default for NativeStyle {
    fn default() -> Self {
        Self {
            font: String::new(),
            font_size: 14.0,
            row_height: 21.0,
            extra: None,
            leading: Vec::new(),
            top_extra: Vec::new(),
            hidden: Vec::new(),
            main_layout: Vec::new(),
        }
    }
}

/// Command ids for leaves of the app's own submenu. Shell ids start at 1 from `QueryContextMenu`
/// and stay far below this block.
const EXTRA_ID_BASE: u32 = 0xE000;
const EXTRA_ID_COUNT: u32 = 0x1000;

/// Rows prepended before the shell's items and appended after them. Leading leaves get ids first,
/// then trailing leaves, so the app's flattened action list is simply leading actions + trailing
/// actions.
pub(super) struct Rows {
    pub leading: Vec<ShellMenuEntry>,
    /// Arke rows placed among the shell's own top-level rows (a separator before them when the
    /// shell has rows above).
    pub top_extra: Vec<ShellMenuEntry>,
    pub trailing: Vec<ShellMenuEntry>,
}

/// Builds the rows added around the shell's own items. Top-level Arke rows whose label is already
/// in the shell menu (or, for the trailing `Arke` submenu, already among `leading` / `top_extra`)
/// are dropped, while leaf ordinals still advance for every original leaf so the app's action list
/// stays aligned with the ids that survive.
pub(super) fn rows(
    leading: &[NativeExtraEntry],
    top_extra: &[NativeExtraEntry],
    extra: Option<&NativeExtraMenu>,
    shell_entries: &[ShellMenuEntry],
) -> Rows {
    let mut next = 0u32;
    let shell = shell_labels(shell_entries);
    let mut lead_labels = Vec::new();
    let mut lead = children_of(leading, &mut next, Some(&shell), &mut lead_labels);
    let mut blocked = shell;
    blocked.extend(lead_labels);
    let mut top_labels = Vec::new();
    let mut top = children_of(top_extra, &mut next, Some(&blocked), &mut top_labels);
    blocked.extend(top_labels);
    let mut trailing = Vec::new();
    if let Some(extra) = extra {
        let mut ignored = Vec::new();
        let children = children_of(&extra.entries, &mut next, Some(&blocked), &mut ignored);
        if !children.is_empty() {
            if !shell_entries.is_empty() || !lead.is_empty() || !top.is_empty() {
                trailing.push(ShellMenuEntry::Separator);
            }
            trailing.push(ShellMenuEntry::Submenu {
                label: extra.title.clone(),
                access: None,
                enabled: true,
                icon: None,
                children,
                lazy: None,
            });
        }
    }
    if !top.is_empty() && !shell_entries.is_empty() {
        top.insert(0, ShellMenuEntry::Separator);
    }
    if !lead.is_empty() && (!shell_entries.is_empty() || !top.is_empty() || !trailing.is_empty()) {
        lead.push(ShellMenuEntry::Separator);
    }
    Rows {
        leading: lead,
        top_extra: top,
        trailing,
    }
}

/// Labels of the shell's own top-level rows, normalised for duplicate detection.
fn shell_labels(entries: &[ShellMenuEntry]) -> HashSet<String> {
    entries
        .iter()
        .filter_map(|entry| match entry {
            ShellMenuEntry::Item { label, .. } | ShellMenuEntry::Submenu { label, .. } => {
                Some(normalize_label(label))
            }
            ShellMenuEntry::Separator => None,
        })
        .filter(|label| !label.is_empty())
        .collect()
}

/// A menu label without its access key (`(O)`, `(&O)`), whitespace or trailing ellipsis, so the
/// shell's clean label and Arke's CJK-style label compare equal.
fn normalize_label(label: &str) -> String {
    let mut text = label.trim().to_lowercase();
    if let Some(open) = text.rfind(['(', '（']) {
        let inside = text[open + 1..].trim_end_matches([')', '）']).trim();
        let tail = inside.strip_prefix('&').unwrap_or(inside);
        if tail.chars().count() == 1 && tail.chars().all(|c| c.is_ascii_alphabetic()) {
            text.truncate(open);
        }
    }
    text.trim_end_matches(['.', '…'])
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '&')
        .collect()
}

fn children_of(
    entries: &[NativeExtraEntry],
    next: &mut u32,
    blocked: Option<&HashSet<String>>,
    kept_labels: &mut Vec<String>,
) -> Vec<ShellMenuEntry> {
    let top = blocked.is_some();
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        match entry {
            NativeExtraEntry::Separator => out.push(ShellMenuEntry::Separator),
            NativeExtraEntry::Item {
                label,
                enabled,
                checked,
            } => {
                let index = (*next).min(EXTRA_ID_COUNT - 1);
                *next = next.saturating_add(1);
                let key = normalize_label(label);
                if top && blocked.is_some_and(|blocked| blocked.contains(&key)) {
                    continue;
                }
                kept_labels.push(key);
                out.push(ShellMenuEntry::Item {
                    id: EXTRA_ID_BASE + index,
                    verb: None,
                    label: label.clone(),
                    access: None,
                    enabled: *enabled,
                    checked: *checked,
                    default: false,
                    icon: None,
                });
            }
            NativeExtraEntry::Submenu {
                label,
                enabled,
                entries,
            } => {
                let key = normalize_label(label);
                if top && blocked.is_some_and(|blocked| blocked.contains(&key)) {
                    skip_leaves(entries, next);
                    continue;
                }
                let mut child_labels = Vec::new();
                let children = children_of(entries, next, None, &mut child_labels);
                if !children.is_empty() {
                    kept_labels.push(key);
                    out.push(ShellMenuEntry::Submenu {
                        label: label.clone(),
                        access: None,
                        enabled: *enabled,
                        icon: None,
                        children: tidy_separators(children),
                        lazy: None,
                    });
                }
            }
        }
    }
    tidy_separators(out)
}

/// Advances the leaf ordinal past a submenu that was dropped as a duplicate.
fn skip_leaves(entries: &[NativeExtraEntry], next: &mut u32) {
    for entry in entries {
        match entry {
            NativeExtraEntry::Item { .. } => *next = next.saturating_add(1),
            NativeExtraEntry::Submenu { entries, .. } => skip_leaves(entries, next),
            NativeExtraEntry::Separator => {}
        }
    }
}

/// Drops Windows shell rows turned off in Settings › Context menu, matching the same pin keys
/// Arke's own menu uses (`label`, nested with ` › `, quoted file names cut out).
pub(super) fn filter_shell(
    entries: Vec<ShellMenuEntry>,
    hidden: &[String],
) -> Vec<ShellMenuEntry> {
    if hidden.is_empty() {
        return entries;
    }
    let hidden: HashSet<String> = hidden.iter().cloned().collect();
    filter_shell_in(entries, &[], &hidden)
}

fn filter_shell_in(
    entries: Vec<ShellMenuEntry>,
    parent: &[String],
    hidden: &HashSet<String>,
) -> Vec<ShellMenuEntry> {
    let mut out = Vec::with_capacity(entries.len());
    for entry in entries {
        let (label, is_item) = match &entry {
            ShellMenuEntry::Separator => {
                out.push(ShellMenuEntry::Separator);
                continue;
            }
            ShellMenuEntry::Item { label, .. } => (label.clone(), true),
            ShellMenuEntry::Submenu { label, .. } => (label.clone(), false),
        };
        let mut path = parent.to_vec();
        path.push(label);
        if hidden.contains(&pin_key(&path)) {
            continue;
        }
        if is_item {
            out.push(entry);
            continue;
        }
        if let ShellMenuEntry::Submenu {
            label,
            access,
            enabled,
            icon,
            children,
            lazy,
        } = entry
        {
            let had_children = !children.is_empty();
            let children = filter_shell_in(children, &path, hidden);
            if had_children && children.is_empty() {
                continue;
            }
            out.push(ShellMenuEntry::Submenu {
                label,
                access,
                enabled,
                icon,
                children,
                lazy,
            });
        }
    }
    tidy_separators(out)
}

fn pin_key(path: &[String]) -> String {
    path.iter()
        .map(|label| without_quoted(label))
        .collect::<Vec<_>>()
        .join(" › ")
}

/// Mirrors `menu_names::without_quoted`: quoted file names become `"…"` so the key matches the
/// one Arke's menu editor stored.
fn without_quoted(label: &str) -> String {
    const CUT: char = '…';
    let quote_end = |open: char| match open {
        '"' => Some('"'),
        '“' => Some('”'),
        '「' => Some('」'),
        '『' => Some('』'),
        _ => None,
    };
    let mut out = String::with_capacity(label.len());
    let mut inside: Option<(char, usize)> = None;
    for (at, c) in label.char_indices() {
        match inside {
            Some((end, start)) if c == end => {
                out.push_str(&label[start..at]);
                out.push(c);
                inside = None;
            }
            Some(_) => {}
            None => {
                out.push(c);
                inside = quote_end(c).map(|end| (end, at + c.len_utf8()));
                if inside.is_some() {
                    out.push(CUT);
                }
            }
        }
    }
    out.trim().to_owned()
}

/// Collapses quoted contents (typically the selected file's name in an `Add to "…"` label) to `…`
/// so the same command matches across files.
fn collapse_quoted(label: &str) -> String {
    let close_of = |open: char| match open {
        '"' => Some('"'),
        '“' => Some('”'),
        '「' => Some('」'),
        '『' => Some('』'),
        _ => None,
    };
    let mut out = String::with_capacity(label.len());
    let mut inside: Option<char> = None;
    for c in label.chars() {
        match inside {
            Some(end) if c == end => {
                out.push(c);
                inside = None;
            }
            Some(_) => {}
            None => {
                out.push(c);
                if let Some(end) = close_of(c) {
                    out.push('…');
                    inside = Some(end);
                }
            }
        }
    }
    out
}

/// Stable key matching a top-level row label across the shell's own label spelling and the cached
/// rows shown in Settings: quoted names collapse to `…`, access keys, whitespace and trailing
/// ellipses are dropped, and case is folded.
pub(super) fn main_order_key(label: &str) -> String {
    let lowered = collapse_quoted(label).trim().to_lowercase();
    let mut core = lowered.trim_end_matches(['.', '…']).to_string();
    if let Some(open) = core.rfind(['(', '（']) {
        let open_len = core[open..].chars().next().map_or(0, char::len_utf8);
        let tail = &core[open + open_len..];
        if let Some(inside) = tail.strip_suffix(')').or_else(|| tail.strip_suffix('）')) {
            let key = inside.trim().trim_start_matches('&');
            if key.chars().count() == 1 && key.chars().all(|c| c.is_ascii_alphabetic()) {
                core.truncate(open);
            }
        }
    }
    core.chars()
        .filter(|c| !c.is_whitespace() && *c != '&')
        .collect()
}

enum MainToken<'a> {
    Line,
    Row(&'a str),
}

fn main_tokens(layout: &[String]) -> Vec<MainToken<'_>> {
    layout
        .iter()
        .filter_map(|token| {
            if token == "-" {
                Some(MainToken::Line)
            } else {
                token
                    .strip_prefix("row:")
                    .filter(|key| !key.is_empty())
                    .map(MainToken::Row)
            }
        })
        .collect()
}

/// Applies the custom top-level order from Settings to the shell's rows. Rows mentioned by a
/// `row:<key>` token take the token's place; rows the layout doesn't mention (extension-specific
/// rows of another file type) stay just before the next mentioned row they followed in the
/// shell's own order, or at the end. Empty layout leaves the shell's order and lines as they are.
pub(super) fn apply_main_layout(
    entries: Vec<ShellMenuEntry>,
    layout: &[String],
) -> Vec<ShellMenuEntry> {
    let tokens = main_tokens(layout);
    if !tokens.iter().any(|t| matches!(t, MainToken::Row(_))) {
        return entries;
    }
    let keys: Vec<Option<String>> = entries
        .iter()
        .map(|entry| match entry {
            ShellMenuEntry::Separator => None,
            ShellMenuEntry::Item { label, .. } | ShellMenuEntry::Submenu { label, .. } => {
                Some(main_order_key(label))
            }
        })
        .collect();
    let mut matched = vec![false; entries.len()];
    let mut token_match: Vec<Option<usize>> = vec![None; tokens.len()];
    let mut any = false;
    for (ti, token) in tokens.iter().enumerate() {
        let MainToken::Row(key) = token else {
            continue;
        };
        if let Some(ei) = (0..entries.len())
            .find(|&i| !matched[i] && keys[i].as_deref() == Some(*key))
        {
            matched[ei] = true;
            token_match[ti] = Some(ei);
            any = true;
        }
    }
    if !any {
        return entries;
    }
    let mut pool: Vec<Option<ShellMenuEntry>> = entries.into_iter().map(Some).collect();
    let mut attach: Vec<Vec<ShellMenuEntry>> = (0..keys.len()).map(|_| Vec::new()).collect();
    let mut trailing = Vec::new();
    for i in 0..keys.len() {
        if keys[i].is_none() {
            pool[i] = None;
            continue;
        }
        if matched[i] {
            continue;
        }
        if let Some(entry) = pool[i].take() {
            if let Some(next) = (i + 1..keys.len()).find(|&j| matched[j]) {
                attach[next].push(entry);
            } else {
                trailing.push(entry);
            }
        }
    }
    let mut out = Vec::new();
    for (ti, token) in tokens.iter().enumerate() {
        match token {
            MainToken::Line => out.push(ShellMenuEntry::Separator),
            MainToken::Row(_) => {
                if let Some(ei) = token_match[ti] {
                    out.append(&mut attach[ei]);
                    if let Some(entry) = pool[ei].take() {
                        out.push(entry);
                    }
                }
            }
        }
    }
    out.append(&mut trailing);
    tidy_separators(out)
}

/// Flattened leaf index when `chosen` is one of the reserved ids.
pub(super) fn chosen_extra(chosen: usize) -> Option<usize> {
    let chosen = u32::try_from(chosen).ok()?;
    let index = chosen.checked_sub(EXTRA_ID_BASE)?;
    (index < EXTRA_ID_COUNT).then_some(index as usize)
}
