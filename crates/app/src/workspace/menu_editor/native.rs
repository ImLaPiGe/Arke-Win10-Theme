//! Settings page for the native Windows 10 context menu: a Win10-style flat menu preview with
//! Windows' own shell items at the top level and Arke's embedded submenu, configured separately
//! from Arke's self-drawn menus.

use std::collections::HashSet;
use std::sync::Arc;

use gpui::{
    AnyElement, App, ClickEvent, Context, DragMoveEvent, RenderImage, SharedString, Window, div,
    img, prelude::*, px, rgb,
};

use super::{
    DraggedRow, Editor, Lifted, MenuKind, MenuOwner, MenuScope, NativeDrop, Settings,
    SettingsPanel, Shown, Ui, WeakEntity, add_line, choice_with, edit, hide, hidden_row,
    menu_sample_in, show_hidden, theme, title_row,
};
use crate::a11y::A11yExt as _;
use crate::assets::{Icon, Icon as ArkeIcon};
use crate::explorer::{ShownRow as Row, shell_rows, submenu_chevron};
use crate::menu_layout;
use crate::shell::Access;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Origin {
    Win,
    Arke,
}

struct NativeRow {
    owner: Option<MenuOwner>,
    label: SharedString,
    access: Option<Access>,
    glyph: Option<ArkeIcon>,
    image: Option<Arc<RenderImage>>,
    submenu: bool,
    bold: bool,
    /// One of the icon-row actions that the native builder turns into a plain row inside the Arke
    /// submenu; those stay in their built order and can only be hidden.
    action: bool,
    origin: Origin,
}

impl NativeRow {
    fn display_label(&self) -> SharedString {
        match self.access {
            Some(access) if access.at.is_none() => {
                format!("{}({})", self.label, access.key).into()
            }
            _ => self.label.clone(),
        }
    }
}

fn standard(owner: &str, label: &str, key: char, submenu: bool) -> NativeRow {
    NativeRow {
        owner: Some(MenuOwner::Item(owner.to_owned())),
        label: label.to_owned().into(),
        access: Some(Access { key, at: None }),
        glyph: None,
        image: None,
        submenu,
        bold: false,
        action: false,
        origin: Origin::Win,
    }
}

enum Item {
    Row(NativeRow),
    Line,
}

impl NativeRow {
    fn from_row(row: &Row, origin: Origin) -> Self {
        Self {
            owner: row.owner.clone(),
            label: row.label.clone(),
            access: row.access,
            glyph: row.glyph,
            image: row.image.clone(),
            submenu: row.submenu,
            bold: false,
            action: false,
            origin,
        }
    }

    fn from_button(button: &crate::explorer::ShownButton) -> Self {
        Self {
            owner: Some(button.owner.clone()),
            label: button.label.clone(),
            access: None,
            glyph: button.glyph,
            image: button.image.clone(),
            submenu: false,
            bold: false,
            action: true,
            origin: Origin::Arke,
        }
    }
}

fn is_more_options(row: &Row) -> bool {
    row.submenu && row.owner.is_none()
        || matches!(&row.owner, Some(MenuOwner::Entry(key)) if *key == groups::MORE)
}

mod groups {
    pub(super) const MORE: &str = "more_options";
}

/// What the Windows menu shows at its top level: the shell's own rows (the Windows verbs around
/// the other programs' cached rows) and, for a folder's empty space, the background rows, then
/// the `Arke` submenu row. What is inside the Arke submenu is returned separately, in the order
/// the native builder emits it (action row items first, then the rest), without the rows Windows
/// itself already shows at the top level.
fn views(kind: MenuKind, settings: &Settings) -> (Vec<Item>, Vec<Item>) {
    let (top, inner) = views_base(kind, settings);
    (
        apply_main_layout(top, &settings.native_main_layout),
        inner,
    )
}

/// The preview before the user's custom top-level order is applied.
fn views_base(kind: MenuKind, settings: &Settings) -> (Vec<Item>, Vec<Item>) {
    let shown = menu_sample_in(kind, settings, MenuScope::Native);
    let mut actions = Vec::new();
    let mut body = Vec::new();
    for place in shown {
        match place {
            Shown::Icons(buttons) => {
                actions.extend(buttons.iter().map(NativeRow::from_button));
            }
            Shown::Row(row) => {
                if !is_more_options(&row) {
                    body.push(Item::Row(NativeRow::from_row(&row, Origin::Arke)));
                }
            }
            Shown::Line(owner) => {
                // A separator the user added to the Arke menu order (`+`) must survive into the
                // submenu preview, just as the native builder emits layout lines.
                let _ = owner;
                body.push(Item::Line);
            }
        }
    }

    // Windows' own rows in the order the shell shows them: the standard verbs before, between
    // and after the other programs' rows cached from the last real menu.
    let hidden = settings.menu_hidden_in(MenuScope::Native);
    let is_hidden = |text: &str| {
        let key = menu_layout::hidden_item(text);
        hidden.iter().any(|k| k == &key || k == text)
    };

    let mut top = Vec::new();
    if kind == MenuKind::Background {
        top.push(Item::Row(standard("查看", "查看", 'V', true)));
        top.push(Item::Row(standard("排序方式", "排序方式", 'O', true)));
        top.push(Item::Row(standard("分组依据", "分组依据", 'P', true)));
        top.push(Item::Row(standard("刷新", "刷新", 'E', false)));
        top.push(Item::Line);
        top.push(Item::Row(NativeRow {
            owner: Some(MenuOwner::Item("自定义文件夹".to_owned())),
            label: "自定义文件夹(F)...".into(),
            access: None,
            glyph: None,
            image: None,
            submenu: false,
            bold: false,
            action: false,
            origin: Origin::Win,
        }));
        top.push(Item::Line);
        top.push(Item::Row(standard("粘贴", "粘贴", 'P', false)));
        top.push(Item::Row(standard("粘贴快捷方式", "粘贴快捷方式", 'S', false)));
        top.push(Item::Row(standard("撤消 删除", "撤消 删除", 'U', false)));
        for place in shell_rows(kind) {
            match place {
                Shown::Row(row) if !is_hidden(&row.label.to_string()) => {
                    top.push(Item::Row(NativeRow::from_row(&row, Origin::Win)));
                }
                Shown::Row(_) => {}
                Shown::Line(_) => top.push(Item::Line),
                Shown::Icons(_) => {}
            }
        }
        top.push(Item::Line);
        top.push(Item::Row(standard("新建", "新建", 'W', true)));
        top.push(Item::Line);
        top.push(Item::Row(standard("属性", "属性", 'R', false)));
    } else {
        top.push(Item::Row(standard("打开", "打开", 'O', false)));
        let mut cut_added = false;
        let mut shortcut_added = false;
        for place in shell_rows(kind) {
            match place {
                Shown::Row(row) if !is_hidden(&row.label.to_string()) => {
                    let text = normalize(&row.label);
                    top.push(Item::Row(NativeRow::from_row(&row, Origin::Win)));
                    if text == normalize("发送到") && !cut_added {
                        top.push(Item::Line);
                        top.push(Item::Row(standard("剪切", "剪切", 'T', false)));
                        top.push(Item::Row(standard("复制", "复制", 'C', false)));
                        top.push(Item::Line);
                        cut_added = true;
                    } else if text == normalize("创建快捷方式") && !shortcut_added {
                        top.push(Item::Row(standard("删除", "删除", 'D', false)));
                        top.push(Item::Row(standard("重命名", "重命名", 'M', false)));
                        shortcut_added = true;
                    }
                }
                Shown::Row(_) => {}
                Shown::Line(_) => top.push(Item::Line),
                Shown::Icons(_) => {}
            }
        }
        if !cut_added {
            top.push(Item::Line);
            top.push(Item::Row(standard("剪切", "剪切", 'T', false)));
            top.push(Item::Row(standard("复制", "复制", 'C', false)));
        }
        if !shortcut_added {
            top.push(Item::Line);
            top.push(Item::Row(standard("创建快捷方式", "创建快捷方式", 'S', false)));
            top.push(Item::Row(standard("删除", "删除", 'D', false)));
            top.push(Item::Row(standard("重命名", "重命名", 'M', false)));
        }
        top.push(Item::Line);
        top.push(Item::Row(standard("属性", "属性", 'R', false)));
        if let Some(Item::Row(first)) = top.first_mut() {
            first.bold = true;
        }
    }
    let mut top = top;
    top.retain(|item| match item {
        Item::Row(row) if matches!(row.owner, Some(MenuOwner::Item(_))) => {
            !is_hidden(&row.label.to_string())
        }
        _ => true,
    });
    let top = tidy(top);

    // The Arke submenu drops the rows Windows already shows at the top level, as the native
    // builder does when it embeds them.
    let blocked: HashSet<String> = top
        .iter()
        .filter_map(|item| match item {
            Item::Row(row) => Some(normalize(&row.label)),
            Item::Line => None,
        })
        .collect();
    let mut inner = Vec::new();
    for row in actions {
        if !blocked.contains(&normalize(&row.label)) {
            inner.push(Item::Row(row));
        }
    }
    for item in body {
        match item {
            Item::Row(nr) => {
                if !blocked.contains(&normalize(&nr.label)) {
                    inner.push(Item::Row(nr));
                }
            }
            Item::Line => inner.push(Item::Line),
        }
    }
    // The native builder ends the Arke submenu with the fallback that opens Arke's full menu.
    inner.push(Item::Line);
    inner.push(Item::Row(NativeRow {
        owner: None,
        label: t!("menu.open_arke_menu").into_owned().into(),
        access: None,
        glyph: None,
        image: None,
        submenu: false,
        bold: false,
        action: false,
        origin: Origin::Arke,
    }));
    let inner = tidy(inner);
    if settings.native_embed_arke {
        // Arke's rows are placed in the main menu itself instead of a submenu: same rows, after
        // Windows' rows by default, with a separator before the group.
        let mut merged = top;
        if !merged.is_empty() && !inner.is_empty() {
            merged.push(Item::Line);
        }
        merged.extend(inner);
        return (tidy(merged), Vec::new());
    }
    (top, inner)
}

/// Stable key matching a top-level row label across Windows' own spelling and the cached rows:
/// quoted names collapse to `…`, access keys, whitespace and trailing ellipses are dropped, and
/// case is folded. Mirrored by the platform's `native_extra::main_order_key`.
fn order_key(label: &str) -> String {
    let close_of = |open: char| match open {
        '"' => Some('"'),
        '“' => Some('”'),
        '「' => Some('」'),
        '『' => Some('』'),
        _ => None,
    };
    let mut collapsed = String::with_capacity(label.len());
    let mut inside: Option<char> = None;
    for c in label.chars() {
        match inside {
            Some(end) if c == end => {
                collapsed.push(c);
                inside = None;
            }
            Some(_) => {}
            None => {
                collapsed.push(c);
                if let Some(end) = close_of(c) {
                    collapsed.push('…');
                    inside = Some(end);
                }
            }
        }
    }
    let lowered = collapsed.trim().to_lowercase();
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

fn row_token(key: &str) -> String {
    format!("row:{key}")
}

fn token_key(token: &str) -> Option<&str> {
    token.strip_prefix("row:").filter(|key| !key.is_empty())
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
                token_key(token).map(MainToken::Row)
            }
        })
        .collect()
}

/// Applies the custom top-level order to the preview, mirroring the platform's
/// `apply_main_layout`: mentioned rows take their token's place, unmentioned rows stay just before
/// the next mentioned row they followed, and lines come only from the layout while it is active.
fn apply_main_layout(items: Vec<Item>, layout: &[String]) -> Vec<Item> {
    let tokens = main_tokens(layout);
    if !tokens.iter().any(|t| matches!(t, MainToken::Row(_))) {
        return items;
    }
    let keys: Vec<Option<String>> = items
        .iter()
        .map(|item| match item {
            Item::Row(row) => Some(order_key(&row.label)),
            Item::Line => None,
        })
        .collect();
    let mut matched = vec![false; items.len()];
    let mut token_match: Vec<Option<usize>> = vec![None; tokens.len()];
    let mut any = false;
    for (ti, token) in tokens.iter().enumerate() {
        let MainToken::Row(key) = token else {
            continue;
        };
        if let Some(ii) = (0..items.len())
            .find(|&i| !matched[i] && keys[i].as_deref() == Some(*key))
        {
            matched[ii] = true;
            token_match[ti] = Some(ii);
            any = true;
        }
    }
    if !any {
        return items;
    }
    let mut pool: Vec<Option<Item>> = items.into_iter().map(Some).collect();
    let mut attach: Vec<Vec<Item>> = (0..keys.len()).map(|_| Vec::new()).collect();
    let mut trailing = Vec::new();
    for i in 0..keys.len() {
        if keys[i].is_none() {
            pool[i] = None;
            continue;
        }
        if matched[i] {
            continue;
        }
        if let Some(item) = pool[i].take() {
            if let Some(next) = (i + 1..keys.len()).find(|&j| matched[j]) {
                attach[next].push(item);
            } else {
                trailing.push(item);
            }
        }
    }
    let mut out = Vec::new();
    for (ti, token) in tokens.iter().enumerate() {
        match token {
            MainToken::Line => out.push(Item::Line),
            MainToken::Row(_) => {
                if let Some(ii) = token_match[ti] {
                    out.append(&mut attach[ii]);
                    if let Some(item) = pool[ii].take() {
                        out.push(item);
                    }
                }
            }
        }
    }
    out.append(&mut trailing);
    tidy(out)
}

fn main_seed(s: &Settings, kind: MenuKind) -> Vec<String> {
    let (top, _) = views_base(kind, s);
    top.into_iter()
        .filter_map(|item| match item {
            Item::Row(row) => Some(row_token(&order_key(&row.label))),
            Item::Line => Some("-".to_owned()),
        })
        .collect()
}

fn ensure_main_layout(s: &mut Settings, kind: MenuKind) {
    if s.native_main_layout.is_empty() {
        let seed = main_seed(s, kind);
        s.native_main_layout = seed;
    }
}

/// Makes sure the layout has a `row:` token for every top-level row the preview currently shows,
/// so rows added by another file kind's cache can still be moved or get a line.
fn sync_main_layout(s: &mut Settings, kind: MenuKind) {
    ensure_main_layout(s, kind);
    let visible_keys: Vec<String> = {
        let (top, _) = views(kind, s);
        top.iter()
            .filter_map(|item| match item {
                Item::Row(row) => Some(order_key(&row.label)),
                Item::Line => None,
            })
            .collect()
    };
    for (at, key) in visible_keys.iter().enumerate().rev() {
        if s.native_main_layout
            .iter()
            .any(|token| token_key(token) == Some(key.as_str()))
        {
            continue;
        }
        if let Some(next_key) = visible_keys.get(at + 1)
            && let Some(pos) = s
                .native_main_layout
                .iter()
                .position(|token| token_key(token) == Some(next_key.as_str()))
        {
            s.native_main_layout.insert(pos, row_token(key));
            continue;
        }
        s.native_main_layout.push(row_token(key));
    }
}

/// Moves a top-level row above `other` (`up`) or below it, keeping any separator lines that sat
/// between the two rows between them still.
fn move_main_row(s: &mut Settings, kind: MenuKind, key: &str, up: bool, other: &str) {
    sync_main_layout(s, kind);
    let tokens = &mut s.native_main_layout;
    let Some(cur) = tokens.iter().position(|t| token_key(t) == Some(key)) else {
        return;
    };
    let Some(other_at) = tokens.iter().position(|t| token_key(t) == Some(other)) else {
        return;
    };
    if up {
        if other_at >= cur {
            return;
        }
        let moved = tokens.remove(cur);
        tokens.insert(other_at, moved);
        let prev = tokens.remove(other_at + 1);
        tokens.insert(cur, prev);
    } else {
        if other_at <= cur {
            return;
        }
        let next = tokens.remove(other_at);
        tokens.insert(cur, next);
        let moved = tokens.remove(cur + 1);
        tokens.insert(other_at, moved);
    }
}

/// Inserts a separator line after `key`, before the next visible row `next`. Fails when one is
/// already between them.
fn add_main_line(s: &mut Settings, kind: MenuKind, key: &str, next: &str) -> bool {
    sync_main_layout(s, kind);
    let tokens = &mut s.native_main_layout;
    let Some(cur) = tokens.iter().position(|t| token_key(t) == Some(key)) else {
        return false;
    };
    let Some(next_at) = tokens.iter().position(|t| token_key(t) == Some(next)) else {
        return false;
    };
    if next_at <= cur || tokens[cur + 1..next_at].iter().any(|t| t == "-") {
        return false;
    }
    tokens.insert(cur + 1, "-".to_owned());
    true
}

/// Removes the separator lines between `key` and the next row `next` (the `＋` toggle's off
/// state: the button becomes `－` when a separator is right below the row).
fn remove_main_line(s: &mut Settings, kind: MenuKind, key: &str, next: &str) -> bool {
    sync_main_layout(s, kind);
    let tokens = &mut s.native_main_layout;
    let Some(cur) = tokens.iter().position(|t| token_key(t) == Some(key)) else {
        return false;
    };
    let Some(next_at) = tokens.iter().position(|t| token_key(t) == Some(next)) else {
        return false;
    };
    if next_at <= cur {
        return false;
    }
    let mut removed = false;
    let mut end = next_at;
    let mut i = cur + 1;
    while i < end {
        if tokens[i] == "-" {
            tokens.remove(i);
            end -= 1;
            removed = true;
        } else {
            i += 1;
        }
    }
    removed
}

/// Moves the top-level row `dragged` right before `before` (`None`: to the end) in the main layout.
fn move_main_to(
    s: &mut Settings,
    kind: MenuKind,
    dragged: &str,
    before: Option<&str>,
) -> bool {
    sync_main_layout(s, kind);
    let tokens = &mut s.native_main_layout;
    let Some(cur) = tokens.iter().position(|t| token_key(t) == Some(dragged)) else {
        return false;
    };
    if before == Some(dragged) {
        return false;
    }
    let moved = tokens.remove(cur);
    if let Some(before) = before
        && let Some(pos) = tokens.iter().position(|t| token_key(t) == Some(before))
    {
        tokens.insert(pos, moved);
    } else {
        tokens.push(moved);
    }
    true
}

fn main_row_keys(s: &Settings, kind: MenuKind) -> Vec<String> {
    views(kind, s)
        .0
        .into_iter()
        .filter_map(|item| match item {
            Item::Row(row) => Some(order_key(&row.label)),
            Item::Line => None,
        })
        .collect()
}

/// Applies a drag of `row` onto top-level row slot `at` (counted among rows only).
fn drop_main_row(s: &mut Settings, kind: MenuKind, row: &DraggedRow, at: usize) -> bool {
    let key = order_key(&row.label);
    let keys = main_row_keys(s, kind);
    let Some(cur) = keys.iter().position(|k| k == &key) else {
        return false;
    };
    if at == cur || at == cur + 1 {
        return false;
    }
    let before = keys.get(at).cloned();
    move_main_to(s, kind, &key, before.as_deref())
}

/// A hidden row of the main menu brought back at the drop line the user saw, rather than at the
/// place it was hidden from. Windows' own shell rows keep going home (their order is Windows').
fn show_main_row_at(s: &mut Settings, kind: MenuKind, row: &DraggedRow, at: usize) {
    let before = main_row_keys(s, kind).get(at).cloned();
    show_hidden(s, kind, MenuScope::Native, &row.owner);
    let key = order_key(&row.label);
    let keys = main_row_keys(s, kind);
    if !keys.iter().any(|k| k == &key) || before.as_deref() == Some(key.as_str()) {
        return;
    }
    let before = before.filter(|key| keys.iter().any(|k| k == key));
    move_main_to(s, kind, &key, before.as_deref());
}

/// Reorderable rows of the separate Arke submenu, each with its row slot in the preview.
fn inner_reorder_rows(s: &Settings, kind: MenuKind) -> Vec<(usize, MenuOwner)> {
    let (_, inner) = views(kind, s);
    let mut rows = Vec::new();
    let mut slot = 0usize;
    for item in inner {
        if let Item::Row(row) = item {
            if let Some(owner) = row.owner.clone()
                && !row.action
                && matches!(&owner, MenuOwner::Entry(key) if *key != "more_options")
            {
                rows.push((slot, owner));
            }
            slot += 1;
        }
    }
    rows
}

/// Applies a drag of `row` onto inner Arke submenu row slot `at` (counted among rows only).
fn drop_inner_row(s: &mut Settings, kind: MenuKind, row: &DraggedRow, at: usize) -> bool {
    let rows = inner_reorder_rows(s, kind);
    let Some(&(cur, _)) = rows.iter().find(|(_, owner)| *owner == row.owner) else {
        return false;
    };
    if at == cur || at == cur + 1 {
        return false;
    }
    let before = rows
        .iter()
        .find(|(slot, owner)| *slot >= at && *owner != row.owner)
        .map(|(_, owner)| owner.clone());
    let after = rows
        .iter()
        .rev()
        .find(|(slot, owner)| *slot < at && *owner != row.owner)
        .map(|(_, owner)| owner.clone());
    if let Some(before) = before {
        reorder_row(s, kind, MenuScope::Native, &row.owner, Some(&before), None);
        true
    } else if let Some(after) = after {
        reorder_row(s, kind, MenuScope::Native, &row.owner, None, Some(&after));
        true
    } else {
        false
    }
}

/// A hidden Arke submenu row brought back at the drop line the user saw.
fn show_inner_row_at(s: &mut Settings, kind: MenuKind, row: &DraggedRow, at: usize) {
    let before = inner_reorder_rows(s, kind)
        .into_iter()
        .find(|(slot, _)| *slot >= at)
        .map(|(_, owner)| owner);
    show_hidden(s, kind, MenuScope::Native, &row.owner);
    let rows = inner_reorder_rows(s, kind);
    if !rows.iter().any(|(_, owner)| *owner == row.owner) || before.as_ref() == Some(&row.owner) {
        return;
    }
    if let Some(before) = before.filter(|owner| rows.iter().any(|(_, row)| row == owner)) {
        reorder_row(s, kind, MenuScope::Native, &row.owner, Some(&before), None);
        return;
    }
    if let Some((_, after)) = rows.iter().rev().find(|(_, owner)| *owner != row.owner) {
        reorder_row(s, kind, MenuScope::Native, &row.owner, None, Some(after));
    }
}

fn set_native_target(weak: &WeakEntity<SettingsPanel>, target: Option<NativeDrop>, cx: &mut App) {
    let _ = weak.update(cx, |panel, cx| {
        if let Some(editor) = panel.menu_editor.as_mut()
            && editor.native_target != target
        {
            editor.native_target = target;
            cx.notify();
        }
    });
}

fn tidy(items: Vec<Item>) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::with_capacity(items.len());
    for item in items {
        if matches!(item, Item::Line)
            && (out.is_empty() || matches!(out.last(), Some(Item::Line)))
        {
            continue;
        }
        out.push(item);
    }
    if matches!(out.last(), Some(Item::Line)) {
        out.pop();
    }
    out
}

fn normalize(label: &str) -> String {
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

pub(super) fn draw(
    editor: &Editor,
    s: &Settings,
    ui: &Ui,
    _window: &Window,
    cx: &mut Context<SettingsPanel>,
) -> Vec<AnyElement> {
    let weak = cx.entity().downgrade();
    let dragging = cx.has_active_drag();
    let native_drop = editor.native_target.filter(|_| dragging);
    let drag_row = dragging.then_some(editor.dragging.as_ref()).flatten();
    let top_drop_ok = match drag_row {
        None => true,
        Some(row) if row.hidden && row.goes_home() => false,
        Some(row) if row.hidden => s.native_embed_arke,
        Some(row) => {
            s.native_embed_arke || matches!(row.owner, MenuOwner::Item(_) | MenuOwner::Line(_))
        }
    };
    let inner_drop_ok = match drag_row {
        None => true,
        Some(row) => {
            !s.native_embed_arke
                && !row.goes_home()
                && matches!(row.owner, MenuOwner::Entry(_) | MenuOwner::Pin(_))
        }
    };
    let title = title_row(s, MenuScope::Native, &weak, cx);
    let (top, inner) = views(editor.kind, s);

    let bar = div()
        .px(theme::s_16())
        .py(theme::s_8())
        .flex()
        .items_center()
        .gap(theme::s_16())
        .border_b_1()
        .border_color(theme::line())
        .child(kind_choice(editor, &weak, ui))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(t!("menuorder.shared_native").into_owned()),
        )
        .child({
            let weak_embed = weak.clone();
            div()
                .flex()
                .items_center()
                .gap(theme::s_8())
                .flex_none()
                .child(
                    div()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .child(t!("menuorder.native_embed_arke").into_owned()),
                )
                .child(
                    crate::components::Switch::new("native-embed-arke", s.native_embed_arke)
                        .on_toggle(move |_, _, cx| {
                            let weak = weak_embed.clone();
                            edit(&weak, cx, |s, _, scope| {
                                if scope == MenuScope::Native {
                                    s.native_embed_arke = !s.native_embed_arke;
                                }
                                Some(String::new())
                            });
                        }),
                )
        });

    let hidden_keys: Vec<String> = s.menu_hidden_in(MenuScope::Native).to_vec();
    let hidden_rows: Vec<(String, DraggedRow)> = hidden_keys
        .iter()
        .filter_map(|key| hidden_row(s, MenuScope::Native, key).map(|row| (key.clone(), row)))
        .collect();

    let font_logical = f32::from(s.native_menu_font_size).clamp(8.0, 40.0);
    let row_logical = f32::from(s.native_menu_row_height)
        .clamp(14.0, 64.0)
        .max(font_logical + 4.0);
    let row_h = crate::theme::scaled_px(row_logical);
    let font_size = crate::theme::scaled_px(font_logical);
    let face: SharedString = {
        let name = s.native_menu_font.trim();
        if name.is_empty() {
            "Segoe UI".into()
        } else {
            name.to_owned().into()
        }
    };
    let geometry = row_logical / 21.0;
    let sep_total = 1.0 + f32::from(theme::s_2()) * 2.0;
    let frame_pad = f32::from(theme::s_2());
    let mut arke_offset = frame_pad;
    for item in &top {
        arke_offset += match item {
            Item::Row(_) => f32::from(row_h),
            Item::Line => sep_total,
        };
    }
    if !top.is_empty() {
        arke_offset += sep_total;
    }

    let mut top_items = Vec::new();
    let top_keys: Vec<String> = top
        .iter()
        .filter_map(|item| match item {
            Item::Row(row) => Some(order_key(&row.label)),
            Item::Line => None,
        })
        .collect();
    let top_rows_total = top_keys.len();
    let top_target = match native_drop {
        Some(NativeDrop::Row(at)) if top_drop_ok => Some(at),
        _ => None,
    };
    let top_reorder: Vec<MenuOwner> = top
        .iter()
        .filter_map(|item| match item {
            Item::Row(row) if !row.action => row
                .owner
                .clone()
                .filter(|o| matches!(o, MenuOwner::Entry(_))),
            _ => None,
        })
        .collect();
    let mut top_row_cursor = 0usize;
    for (item_ix, item) in top.iter().enumerate() {
        match item {
            Item::Row(row) => {
                let at = top_row_cursor;
                top_row_cursor += 1;
                let mark = if top_target == Some(at) {
                    Some(false)
                } else if at + 1 == top_rows_total && top_target == Some(top_rows_total) {
                    Some(true)
                } else {
                    None
                };
                let prev = at.checked_sub(1).and_then(|ix| top_keys.get(ix).cloned());
                let next = top_keys.get(at + 1).cloned();
                let next_item = top.get(item_ix + 1);
                let can_line = next.is_some() && matches!(next_item, Some(Item::Row(_)));
                let has_line = next.is_some() && matches!(next_item, Some(Item::Line));
                // Rows owned by nothing (the "open Arke menu" fallback) stay put.
                let main_nav = row.owner.is_some().then_some(MainNav {
                    prev,
                    next,
                    can_line,
                    has_line,
                });
                let owner = row.owner.as_ref().filter(|o| matches!(o, MenuOwner::Entry(_)) && !row.action);
                let (prev, next) = neighbours(&top_reorder, owner);
                top_items.push(native_row(
                    row,
                    1000 + at,
                    prev,
                    next,
                    true,
                    main_nav,
                    Some(at),
                    mark,
                    row_h,
                    font_size,
                    geometry,
                    &weak,
                ))
            }
            Item::Line => top_items.push(separator()),
        }
    }
    if !s.native_embed_arke {
        // The Arke submenu row at the bottom, after Windows' own rows.
        let arke_row = arke_submenu_row(row_h, font_size, geometry);
        if !top_items.is_empty() {
            top_items.push(separator());
        }
        top_items.push(arke_row);
    }

    let inner_reorder: Vec<MenuOwner> = inner
        .iter()
        .filter_map(|item| match item {
            Item::Row(row) if !row.action => row.owner.clone().filter(|o| matches!(o, MenuOwner::Entry(_))),
            _ => None,
        })
        .collect();
    let inner_rows_total = inner.iter().filter(|item| matches!(item, Item::Row(_))).count();
    let inner_target = match native_drop {
        Some(NativeDrop::ArkeRow(at)) if inner_drop_ok => Some(at),
        _ => None,
    };
    let mut inner_items = Vec::new();
    let mut inner_cursor = 0usize;
    for (ix, item) in inner.iter().enumerate() {
        match item {
            Item::Row(row) => {
                let at = inner_cursor;
                inner_cursor += 1;
                let mark = if inner_target == Some(at) {
                    Some(false)
                } else if at + 1 == inner_rows_total
                    && row.owner.is_some()
                    && inner_target == Some(inner_rows_total)
                {
                    Some(true)
                } else {
                    None
                };
                let owner = row.owner.as_ref().filter(|o| matches!(o, MenuOwner::Entry(_)) && !row.action);
                let (prev, next) = neighbours(&inner_reorder, owner);
                inner_items.push(native_row(
                    row,
                    ix + 2,
                    prev,
                    next,
                    false,
                    None,
                    Some(at),
                    mark,
                    row_h,
                    font_size,
                    geometry,
                    &weak,
                ))
            }
            Item::Line => inner_items.push(separator()),
        }
    }

    let panel_drop = weak.clone();
    let native_panel = menu_frame("native-windows-menu", top_items)
        .font_family(face.clone())
        .w(crate::theme::scaled_px(300.))
        .flex_none()
        .on_drop(move |row: &DraggedRow, _window, cx| {
            let target = panel_drop
                .upgrade()
                .and_then(|p| p.read(cx).menu_editor.as_ref().and_then(|e| e.native_target));
            let row = row.clone();
            edit(&panel_drop, cx, |s, kind, scope| {
                if scope != MenuScope::Native {
                    return None;
                }
                if row.hidden {
                    let target = match target {
                        Some(NativeDrop::Row(at)) => Some(at),
                        _ => None,
                    };
                    if !row.goes_home()
                        && s.native_embed_arke
                        && let Some(at) = target
                    {
                        show_main_row_at(s, kind, &row, at);
                    } else {
                        show_hidden(s, kind, scope, &row.owner);
                    }
                    return Some(t!("menuorder.shown").into_owned());
                }
                let Some(NativeDrop::Row(at)) = target else {
                    return None;
                };
                drop_main_row(s, kind, &row, at).then(|| String::new())
            });
        })
        .into_any_element();
    let arke_drop = weak.clone();
    let arke_panel = menu_frame("native-arke-submenu", inner_items)
        .font_family(face.clone())
        .w(crate::theme::scaled_px(360.))
        .flex_none()
        .on_drop(move |row: &DraggedRow, _window, cx| {
            let target = arke_drop
                .upgrade()
                .and_then(|p| p.read(cx).menu_editor.as_ref().and_then(|e| e.native_target));
            let row = row.clone();
            edit(&arke_drop, cx, |s, kind, scope| {
                if scope != MenuScope::Native {
                    return None;
                }
                let target = match target {
                    Some(NativeDrop::ArkeRow(at)) => Some(at),
                    _ => None,
                };
                if row.hidden {
                    if s.native_embed_arke {
                        return None;
                    }
                    if let Some(at) = target {
                        show_inner_row_at(s, kind, &row, at);
                    } else {
                        show_hidden(s, kind, scope, &row.owner);
                    }
                    return Some(t!("menuorder.shown").into_owned());
                }
                let at = target?;
                drop_inner_row(s, kind, &row, at).then(|| String::new())
            });
        })
        .into_any_element();

    let menus_over = weak.clone();
    let menus = div()
        .flex()
        .items_start()
        .justify_center()
        .on_drag_move(move |e: &DragMoveEvent<DraggedRow>, _, cx| {
            if !e.bounds.contains(&e.event.position) {
                set_native_target(&menus_over, None, cx);
            }
        })
        .child(native_panel)
        .when(!s.native_embed_arke, |d| {
            d.child(
                div()
                    .ml(px(-1.))
                    .mt(px(arke_offset))
                    .child(arke_panel),
            )
        });

    let tray = hidden_tray(s, &hidden_rows, &weak);

    let stage = div()
        .p(theme::s_24())
        .flex()
        .flex_col()
        .items_center()
        .gap(theme::s_24())
        .child(menus)
        .child(
            div()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(t!("menuorder.native_drag_hint").into_owned()),
        )
        .child(tray);

    let card = div()
        .flex()
        .flex_col()
        .rounded(theme::r_8())
        .bg(theme::card())
        .border_1()
        .border_color(theme::line())
        .child(bar)
        .child(stage);

    let page = div()
        .id("native-menu-editor")
        .debug_selector(|| "native-menu-editor".to_owned())
        .a11y(gpui::Role::Group, t!("settings.native_menu_order").into_owned())
        .child(card)
        .into_any_element();
    vec![title, page]
}

fn neighbours(
    rows: &[MenuOwner],
    owner: Option<&MenuOwner>,
) -> (Option<MenuOwner>, Option<MenuOwner>) {
    let Some(at) = owner.and_then(|o| rows.iter().position(|row| row == o)) else {
        return (None, None);
    };
    (
        at.checked_sub(1).map(|ix| rows[ix].clone()),
        rows.get(at + 1).cloned(),
    )
}

fn reorder_row(
    s: &mut Settings,
    kind: MenuKind,
    scope: MenuScope,
    owner: &MenuOwner,
    prev: Option<&MenuOwner>,
    next: Option<&MenuOwner>,
) {
    let mut change = super::Change::of(s, kind, scope);
    let Some(from) = change.take(owner) else {
        return;
    };
    change.layout = if let Some(prev) = prev {
        let before = change.index(prev);
        menu_layout::dropped(&change.layout, from, None, before)
    } else if let Some(next) = next {
        let after = change.index(next);
        menu_layout::dropped(&change.layout, from, after, None)
    } else {
        return;
    };
    change.save(s);
}

fn kind_choice(
    editor: &Editor,
    weak: &WeakEntity<SettingsPanel>,
    ui: &Ui,
) -> AnyElement {
    let options: Vec<(MenuKind, std::borrow::Cow<'static, str>)> = MenuKind::ALL
        .iter()
        .map(|kind| (*kind, kind.sentence()))
        .collect();
    let weak = weak.clone();
    let pick = move |kind: MenuKind, cx: &mut App| {
        let _ = weak.update(cx, |panel, cx| {
            if let Some(editor) = panel.menu_editor.as_mut() {
                editor.kind = kind;
                editor.no_line = None;
                editor.native_target = None;
            }
            cx.notify();
        });
    };
    choice_with("menu-order-kind", &options, editor.kind, pick, None, ui)
}

fn menu_frame(id: &'static str, items: Vec<AnyElement>) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .flex()
        .flex_col()
        .py(theme::s_2())
        .bg(rgb(0xF3F3F3))
        .border_1()
        .border_color(rgb(0xC8C8C8))
        .shadow(theme::elev_menu())
        .children(items)
}

fn separator() -> AnyElement {
    div()
        .mx(theme::s_4())
        .my(theme::s_2())
        .h(px(1.))
        .flex_none()
        .bg(rgb(0xDCDCDC))
        .into_any_element()
}

fn native_mark(glyph: Option<ArkeIcon>, image: Option<Arc<RenderImage>>) -> AnyElement {
    div()
        .size(px(16.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .children(image.map(|image| img(image).size(px(16.))))
        .children(glyph.map(|glyph| {
            gpui::svg()
                .path(glyph.path())
                .size(px(16.))
                .text_color(theme::text_muted())
        }))
        .into_any_element()
}

struct MainNav {
    prev: Option<String>,
    next: Option<String>,
    can_line: bool,
    has_line: bool,
}

#[allow(clippy::too_many_arguments)]
fn native_row(
    row: &NativeRow,
    ix: usize,
    prev: Option<MenuOwner>,
    next: Option<MenuOwner>,
    top_level: bool,
    main_nav: Option<MainNav>,
    row_ix: Option<usize>,
    mark: Option<bool>,
    row_h: gpui::Pixels,
    font_size: gpui::Pixels,
    geometry: f32,
    weak: &WeakEntity<SettingsPanel>,
) -> AnyElement {
    let row_for_hide = DraggedRow {
        owner: row.owner.clone().unwrap_or(MenuOwner::Line(0)),
        label: row.label.clone(),
        glyph: row.glyph,
        image: row.image.clone(),
        submenu: row.submenu,
        hidden: false,
        in_more: false,
    };
    let hideable = row.owner.is_some() && row_for_hide.hideable();
    let reorderable = row.owner.as_ref().is_some_and(|o| {
        matches!(o, MenuOwner::Entry(key) if !row.action && !matches!(*key, "more_options"))
    });
    let can_drag = row.owner.is_some() && (top_level || reorderable);
    let owner = row.owner.clone();
    let label = row.label.clone();
    let main_key = main_nav.as_ref().map(|_| order_key(&row.label));
    let main_prev = main_nav.as_ref().and_then(|nav| nav.prev.clone());
    let main_next = main_nav.as_ref().and_then(|nav| nav.next.clone());
    let main_can_line = main_nav.as_ref().is_some_and(|nav| nav.can_line);
    let main_has_line = main_nav.as_ref().is_some_and(|nav| nav.has_line);
    let glyph = row.glyph;
    let image = row.image.clone();
    let submenu = row.submenu;
    let action = row.action;
    let _ = action;
    let hover_group = SharedString::from(format!("native-row-hover-{ix}"));
    let locked_slot = !top_level && row.owner.is_none();

    let mut controls = div().flex().items_center().gap(px(2.)).flex_none();
    if reorderable && main_nav.is_none() {
        if let (true, Some(owner), Some(prev)) = (prev.is_some(), owner.as_ref(), prev.clone()) {
            let (w1, o1) = (weak.clone(), owner.clone());
            controls = controls.child(
                tiny_button(format!("native-up-{ix}"), "↑").on_click(
                    move |_: &ClickEvent, _, cx| {
                        let owner = o1.clone();
                        let prev = prev.clone();
                        edit(&w1, cx, |s, kind, scope| {
                            reorder_row(s, kind, scope, &owner, Some(&prev), None);
                            Some(String::new())
                        });
                    },
                ),
            );
        }
        if let (true, Some(owner), Some(next)) = (next.is_some(), owner.as_ref(), next.clone()) {
            let (w2, o2) = (weak.clone(), owner.clone());
            controls = controls.child(
                tiny_button(format!("native-down-{ix}"), "↓").on_click(
                    move |_: &ClickEvent, _, cx| {
                        let owner = o2.clone();
                        let next = next.clone();
                        edit(&w2, cx, |s, kind, scope| {
                            reorder_row(s, kind, scope, &owner, None, Some(&next));
                            Some(String::new())
                        });
                    },
                ),
            );
        }
        if !top_level
            && !action
            && let Some(owner) = owner.as_ref()
        {
            let (w3, o3) = (weak.clone(), owner.clone());
            controls = controls.child(
                tiny_button(format!("native-line-{ix}"), "＋").on_click(
                    move |_: &ClickEvent, _, cx| {
                        let owner = o3.clone();
                        let mut added = true;
                        edit(&w3, cx, |s, kind, scope| {
                            added = add_line(s, kind, scope, Some(&owner));
                            (!added).then(|| t!("menuorder.no_line").into_owned())
                        });
                    },
                ),
            );
        }
    }
    if let Some(key) = main_key.as_ref() {
        if let Some(other) = main_prev {
            let (w, key, other) = (weak.clone(), key.clone(), other);
            controls = controls.child(
                tiny_button(format!("native-main-up-{ix}"), "↑").on_click(
                    move |_: &ClickEvent, _, cx| {
                        let (key, other) = (key.clone(), other.clone());
                        edit(&w, cx, |s, kind, _scope| {
                            move_main_row(s, kind, &key, true, &other);
                            Some(String::new())
                        });
                    },
                ),
            );
        }
        if let Some(other) = main_next.clone() {
            let (w, key, other) = (weak.clone(), key.clone(), other);
            controls = controls.child(
                tiny_button(format!("native-main-down-{ix}"), "↓").on_click(
                    move |_: &ClickEvent, _, cx| {
                        let (key, other) = (key.clone(), other.clone());
                        edit(&w, cx, |s, kind, _scope| {
                            move_main_row(s, kind, &key, false, &other);
                            Some(String::new())
                        });
                    },
                ),
            );
        }
        if main_can_line
            && let Some(next) = main_next.clone()
        {
            let (w, key, next) = (weak.clone(), key.clone(), next);
            controls = controls.child(
                tiny_button(format!("native-main-line-{ix}"), "＋").on_click(
                    move |_: &ClickEvent, _, cx| {
                        let (key, next) = (key.clone(), next.clone());
                        let mut added = true;
                        edit(&w, cx, |s, kind, _scope| {
                            added = add_main_line(s, kind, &key, &next);
                            (!added).then(|| t!("menuorder.no_line").into_owned())
                        });
                    },
                ),
            );
        } else if main_has_line
            && let Some(next) = main_next
        {
            let (w, key, next) = (weak.clone(), key.clone(), next);
            controls = controls.child(
                tiny_button(format!("native-main-noline-{ix}"), "－").on_click(
                    move |_: &ClickEvent, _, cx| {
                        let (key, next) = (key.clone(), next.clone());
                        edit(&w, cx, |s, kind, _scope| {
                            if remove_main_line(s, kind, &key, &next) {
                                Some(String::new())
                            } else {
                                None
                            }
                        });
                    },
                ),
            );
        }
    }
    if hideable {
        let (w4, o4) = (weak.clone(), owner.clone());
        controls = controls.child(
            tiny_button(format!("native-hide-{ix}"), "×").on_click(
                move |_: &ClickEvent, _, cx| {
                    let row_for = DraggedRow {
                        owner: o4.clone().unwrap_or(MenuOwner::Line(0)),
                        label: label.clone(),
                        glyph,
                        image: image.clone(),
                        submenu,
                        hidden: false,
                        in_more: false,
                    };
                    edit(&w4, cx, |s, kind, scope| {
                        Some(hide(s, kind, scope, &row_for))
                    });
                },
            ),
        );
    }

    let controls = controls
        .absolute()
        .right(px(2.))
        .top_0()
        .bottom_0()
        .pl(px(2.))
        .pr(px(4.))
        .bg(rgb(0xFFFFFF))
        .invisible()
        .group_hover(hover_group.clone(), gpui::Styled::visible);

    let grip = if can_drag {
        div()
            .flex_none()
            .w(px(10.0 * geometry))
            .h_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                gpui::svg()
                    .path(Icon::Grip.path())
                    .size(px(11.0 * geometry))
                    .text_color(rgb(0x8A8A8A)),
            )
    } else {
        div().flex_none().w(px(10.0 * geometry)).h_full()
    };

    let mut el = div()
        .id(SharedString::from(format!("native-menu-row-{ix}")))
        .debug_selector(move || format!("native-menu-row-{ix}"))
        .group(hover_group)
        .relative()
        .h(row_h)
        .pl(px(5.0 * geometry))
        .pr(px(12.0 * geometry))
        .flex()
        .items_center()
        .gap(px(6.0 * geometry))
        .when(row.bold, |d| d.font_weight(theme::FW_STRONG))
        .text_size(font_size)
        .text_color(rgb(0x000000))
        .hover(|d| d.bg(rgb(0xFFFFFF)))
        .child(grip)
        .child(native_mark(row.glyph, row.image.clone()))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(row.display_label()),
        )
        .child(origin_badge(row.origin))
        .when(submenu, |d| d.child(submenu_chevron(false)))
        .child(controls)
        .when_some(mark, |d, below| d.child(drop_bar(below)));
    if can_drag {
        el = el.cursor_pointer();
        let start_weak = weak.clone();
        el = el.on_drag(row_for_hide.clone(), move |row, grabbed, _window, cx| {
            let weak = start_weak.clone();
            let dragged = row.clone();
            let _ = weak.update(cx, |panel, cx| {
                if let Some(editor) = panel.menu_editor.as_mut() {
                    editor.dragging = Some(dragged);
                    editor.target = None;
                    editor.native_target = None;
                    editor.over = None;
                    cx.notify();
                }
            });
            cx.new(|_| Lifted {
                rows: vec![row.clone()],
                grabbed,
            })
        });
    }
    if let Some(row_ix) = row_ix {
        let over_weak = weak.clone();
        el = el.on_drag_move(move |e: &DragMoveEvent<DraggedRow>, _, cx| {
            if !e.bounds.contains(&e.event.position) {
                return;
            }
            let down = (e.event.position.y - e.bounds.top()) / e.bounds.size.height;
            let target = if top_level {
                NativeDrop::Row(if down > 0.5 { row_ix + 1 } else { row_ix })
            } else if locked_slot {
                NativeDrop::ArkeRow(row_ix)
            } else {
                NativeDrop::ArkeRow(if down > 0.5 { row_ix + 1 } else { row_ix })
            };
            set_native_target(&over_weak, Some(target), cx);
        });
    }
    el.into_any_element()
}

/// The line that says where a dragged row would land, drawn over the row's edge so showing it
/// never moves the rows under the pointer.
fn drop_bar(below: bool) -> AnyElement {
    let bar = div()
        .absolute()
        .left(px(4.))
        .right(px(4.))
        .h(px(2.))
        .bg(rgb(0x0067C0));
    if below {
        bar.bottom(px(-1.))
    } else {
        bar.top(px(-1.))
    }
    .into_any_element()
}

fn tiny_button(id: String, label: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(SharedString::from(id))
        .cursor_pointer()
        .px(px(3.))
        .text_size(theme::fs_11())
        .text_color(rgb(0x555555))
        .hover(|d| d.text_color(rgb(0x000000)))
        .child(label)
}

fn origin_badge(origin: Origin) -> AnyElement {
    let (text, color) = match origin {
        Origin::Win => ("Win原生", rgb(0x707070)),
        Origin::Arke => ("Arke", rgb(0x0067C0)),
    };
    div()
        .flex_none()
        .text_size(theme::fs_11())
        .text_color(color)
        .child(text)
        .into_any_element()
}

fn arke_submenu_row(
    row_h: gpui::Pixels,
    font_size: gpui::Pixels,
    geometry: f32,
) -> AnyElement {
    div()
        .h(row_h)
        .pl(px(8.0 * geometry))
        .pr(px(12.0 * geometry))
        .flex()
        .items_center()
        .gap(px(8.0 * geometry))
        .text_size(font_size)
        .text_color(rgb(0x000000))
        .hover(|d| d.bg(rgb(0xFFFFFF)))
        .child(div().size(px(16.)).flex_none())
        .child(div().flex_1().min_w_0().truncate().child("Arke"))
        .child(origin_badge(Origin::Arke))
        .child(submenu_chevron(false))
        .into_any_element()
}

fn hidden_tray(
    _settings: &Settings,
    rows: &[(String, DraggedRow)],
    weak: &WeakEntity<SettingsPanel>,
) -> AnyElement {
    let mut list = div().flex().flex_col().py(theme::s_4());
    if rows.is_empty() {
        list = list.child(
            div()
                .px(theme::s_12())
                .py(theme::s_8())
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(t!("menuorder.nothing_hidden").into_owned()),
        );
    }
    for (ix, (_key, row)) in rows.iter().enumerate() {
        let owner = row.owner.clone();
        let weak = weak.clone();
        let mut line = div()
            .id(SharedString::from(format!("native-hidden-{ix}")))
            .h(px(26.))
            .px(theme::s_12())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .hover(|d| d.bg(rgb(0xFFFFFF)))
            .child(
                gpui::svg()
                    .path(Icon::Grip.path())
                    .size(px(11.))
                    .text_color(rgb(0x8A8A8A)),
            )
            .child(native_mark(row.glyph, row.image.clone()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .child(row.label.clone()),
            );
        let weak2 = weak.clone();
        let owner2 = owner.clone();
        let origin = match &owner {
            MenuOwner::Entry(_) => Origin::Arke,
            _ => Origin::Win,
        };
        line = line
            .child(origin_badge(origin))
            .child(
                tiny_button(format!("native-show-{ix}"), "↩").on_click(
                    move |_: &ClickEvent, _, cx: &mut App| {
                        let owner = owner2.clone();
                        edit(&weak2, cx, |s, kind, scope| {
                            show_hidden(s, kind, scope, &owner);
                            Some(t!("menuorder.shown").into_owned())
                        });
                    },
                ),
            )
            .cursor_pointer();
        let drag_weak = weak.clone();
        line = line.on_drag(row.clone(), move |row, grabbed, _window, cx| {
            let weak = drag_weak.clone();
            let dragged = row.clone();
            let _ = weak.update(cx, |panel, cx| {
                if let Some(editor) = panel.menu_editor.as_mut() {
                    editor.dragging = Some(dragged);
                    editor.native_target = None;
                    editor.over = None;
                    cx.notify();
                }
            });
            cx.new(|_| Lifted {
                rows: vec![row.clone()],
                grabbed,
            })
        });
        list = list.child(line);
    }
    let tray_weak = weak.clone();
    div()
        .w_full()
        .max_w(crate::theme::scaled_px(660.))
        .flex()
        .flex_col()
        .gap(theme::s_8())
        .rounded(theme::r_8())
        .drag_over::<DraggedRow>(|style, row, _, _| {
            if row.hideable() {
                style
                    .bg(theme::signal_wash())
                    .border_color(theme::signal_line())
            } else {
                style
            }
        })
        .on_drop(move |row: &DraggedRow, _window, cx| {
            if row.hidden || !row.hideable() {
                return;
            }
            let row = row.clone();
            edit(&tray_weak, cx, |s, kind, scope| {
                if scope == MenuScope::Native && row.hideable() {
                    Some(hide(s, kind, scope, &row))
                } else {
                    None
                }
            });
        })
        .child(
            div()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(t!("menuorder.hidden").into_owned()),
        )
        .child(
            div()
                .bg(rgb(0xF3F3F3))
                .border_1()
                .border_color(rgb(0xD9D9D9))
                .child(list),
        )
        .into_any_element()
}
