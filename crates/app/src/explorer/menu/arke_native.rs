//! Arke entries embedded directly in the native Windows 10 context menu.
//!
//! Isolated from upstream menu building: this module only builds a small serializable menu and
//! maps the chosen leaf back to an existing Arke command. The hook in `build.rs` is a single call
//! when the native Windows menu setting is on.

use std::path::PathBuf;

use gpui::{Context, Pixels, Point, Window};

use super::{ContextMenu, MenuCommand, MenuEntry, MenuItem};
use crate::explorer::{AppEvent, Explorer, spawn_thread};
use crate::native_menu_ext::{
    ArkeNativeEntry, ArkeNativeExtras, ArkeNativeMenu, NativeMenuOutcome, NativeMenuStyle,
};
use crate::settings::SettingsStore;
use crate::shell::ShellError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ListNativeAction {
    Command(MenuCommand),
    OpenFullMenu,
}

/// Rows of the background menu that go at the native menu's top level, as the classic Windows
/// background menu has them (View, Sort by, Refresh, Paste, Undo/Redo).
fn is_background_leading(entry: &MenuEntry) -> bool {
    use MenuCommand as C;
    match entry {
        MenuEntry::Item(item) => matches!(
            item.command,
            C::Refresh | C::Paste | C::PasteShortcut | C::Undo | C::Redo
        ),
        MenuEntry::Submenu {
            key: Some("view"), ..
        } => true,
        _ => false,
    }
}

fn displayed_label(label: gpui::SharedString, access: Option<crate::shell::Access>) -> String {
    match access {
        Some(access) => super::access::drawn_text(label, access).0.to_string(),
        None => label.to_string(),
    }
}

fn push_menu_item(
    entries: &mut Vec<ArkeNativeEntry>,
    actions: &mut Vec<ListNativeAction>,
    item: MenuItem,
) {
    let label = displayed_label(item.label, item.access);
    entries.push(ArkeNativeEntry::Item {
        label,
        enabled: item.enabled,
        checked: item.checked,
    });
    actions.push(ListNativeAction::Command(item.command));
}

fn push_menu_entry(
    entries: &mut Vec<ArkeNativeEntry>,
    actions: &mut Vec<ListNativeAction>,
    entry: MenuEntry,
) {
    match entry {
        MenuEntry::Separator => entries.push(ArkeNativeEntry::Separator),
        MenuEntry::Item(item) => push_menu_item(entries, actions, item),
        MenuEntry::Actions(items) => {
            for item in items {
                push_menu_item(entries, actions, item);
            }
        }
        MenuEntry::Submenu {
            label,
            access,
            enabled,
            children,
            shell,
            ..
        } => {
            // "More options" and Windows' own submenus are already in the native menu.
            if shell {
                return;
            }
            let label = displayed_label(label, access);
            let mut nested = Vec::new();
            for child in children {
                push_menu_entry(&mut nested, actions, child);
            }
            if !nested.is_empty() {
                entries.push(ArkeNativeEntry::Submenu {
                    label,
                    enabled,
                    entries: nested,
                });
            }
        }
    }
}

/// Converts configured Arke entries into native-extra rows for a menu whose leaves run `A`.
/// `map` returns `None` to drop a leaf; icon-row buttons come first as Arke draws them.
pub(crate) fn convert_entries<A>(
    entries: Vec<MenuEntry>,
    actions: &mut Vec<A>,
    map: &mut impl FnMut(MenuCommand) -> Option<A>,
) -> Vec<ArkeNativeEntry> {
    let mut out = Vec::new();
    let mut action_items = Vec::new();
    let mut body = Vec::new();
    for entry in entries {
        match entry {
            MenuEntry::Actions(items) => action_items.extend(items),
            other => body.push(other),
        }
    }
    for item in action_items {
        push_mapped_item(&mut out, actions, item, map);
    }
    for entry in body {
        push_mapped_entry(&mut out, actions, entry, map);
    }
    out
}

fn push_mapped_item<A>(
    entries: &mut Vec<ArkeNativeEntry>,
    actions: &mut Vec<A>,
    item: MenuItem,
    map: &mut impl FnMut(MenuCommand) -> Option<A>,
) {
    let Some(action) = map(item.command) else {
        return;
    };
    let label = displayed_label(item.label, item.access);
    entries.push(ArkeNativeEntry::Item {
        label,
        enabled: item.enabled,
        checked: item.checked,
    });
    actions.push(action);
}

fn push_mapped_entry<A>(
    entries: &mut Vec<ArkeNativeEntry>,
    actions: &mut Vec<A>,
    entry: MenuEntry,
    map: &mut impl FnMut(MenuCommand) -> Option<A>,
) {
    match entry {
        MenuEntry::Separator => entries.push(ArkeNativeEntry::Separator),
        MenuEntry::Item(item) => push_mapped_item(entries, actions, item, map),
        MenuEntry::Actions(items) => {
            for item in items {
                push_mapped_item(entries, actions, item, map);
            }
        }
        MenuEntry::Submenu {
            label,
            access,
            enabled,
            children,
            shell,
            ..
        } => {
            if shell {
                return;
            }
            let label = displayed_label(label, access);
            let mut nested = Vec::new();
            for child in children {
                push_mapped_entry(&mut nested, actions, child, map);
            }
            if !nested.is_empty() {
                entries.push(ArkeNativeEntry::Submenu {
                    label,
                    enabled,
                    entries: nested,
                });
            }
        }
    }
}

impl Explorer {
    /// Shows the native Windows 10 menu for `targets` with Arke's core commands embedded in its
    /// `Arke` submenu. Picking a leaf runs the same command as Arke's own menu; the last leaf
    /// falls back to the complete self-drawn menu.
    pub(crate) fn open_native_context_menu(
        &mut self,
        position: Point<Pixels>,
        targets: &[(PathBuf, bool)],
        extended: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (extras, actions) = self.build_list_native_menu(targets, extended, cx);
        let Some(outcome) = self.spawn_native_context_menu(
            position,
            targets,
            extended,
            window,
            cx,
            extras,
        ) else {
            self.note_native_menu_fallback();
            self.show_arke_context_menu(position, extended, targets.to_vec(), window, cx);
            return;
        };
        let targets = targets.to_vec();
        cx.spawn_in(window, async move |this, cx| {
            let result = outcome.recv_async().await;
            let _ = this.update_in(cx, |this, window, cx| match result {
                Ok(Ok(NativeMenuOutcome::ArkeAction(index))) => {
                    if let Some(action) = actions.get(index).copied() {
                        this.run_list_native_action(
                            action, position, extended, targets, window, cx,
                        );
                    }
                }
                // The native menu could not open (or its thread went away): fall back to Arke's
                // own menu at the same point instead of leaving the right-click with nothing.
                Ok(Err(_)) | Err(_) => {
                    this.show_arke_context_menu(position, extended, targets, window, cx);
                }
                Ok(Ok(_)) => {}
            });
        })
        .detach();
    }

    /// Tells the window that the native menu was unavailable and Arke's own menu took over.
    pub(crate) fn note_native_menu_fallback(&self) {
        let _ = self
            .events_tx
            .send(AppEvent::Notice(Ok(t!("notice.native_menu_fallback").into_owned())));
    }

    /// Starts the native Windows menu on a background thread and returns the channel that tells
    /// how it closed. `extras` adds top-level rows and/or the `Arke` submenu.
    pub(crate) fn spawn_native_context_menu(
        &mut self,
        position: Point<Pixels>,
        targets: &[(PathBuf, bool)],
        extended: bool,
        window: &Window,
        cx: &mut Context<Self>,
        extras: ArkeNativeExtras,
    ) -> Option<flume::Receiver<Result<NativeMenuOutcome, ShellError>>> {
        self.cancel_early_menu();
        self.release_shell_menu();
        let background = targets.is_empty();
        let paths: Vec<PathBuf> = if background {
            match self.current_path() {
                Some(path) => vec![path.to_path_buf()],
                None => return None,
            }
        } else {
            targets.iter().map(|(path, _)| path.clone()).collect()
        };
        if paths.is_empty() {
            return None;
        }
        let scale = window.scale_factor();
        let client = (
            (f32::from(position.x) * scale).round() as i32,
            (f32::from(position.y) * scale).round() as i32,
        );
        let shell = self.services.shell.clone();
        let tx = self.events_tx.clone();
        let owner = self.owner;
        let items = paths.clone();
        let style = {
            let store = SettingsStore::global(cx).read(cx);
            let settings = &store.settings;
            let hidden_shell = if extended {
                Vec::new()
            } else {
                settings
                    .menu_hidden_in(crate::settings::MenuScope::Native)
                    .iter()
                    .filter_map(|key| crate::menu_layout::item_of(key))
                    .map(str::to_owned)
                    .collect()
            };
            NativeMenuStyle::from_settings(
                settings.native_menu_font.clone(),
                settings.native_menu_font_size,
                settings.native_menu_row_height,
                extras,
                hidden_shell,
                if extended {
                    Vec::new()
                } else {
                    settings.native_main_layout.clone()
                },
            )
        };
        let (done, outcome) = flume::bounded(1);
        spawn_thread("native-shell-menu", move || {
            // A test hook so the fallback can be reproduced on a healthy shell too.
            let result = if std::env::var_os("ARKE_FORCE_NATIVE_MENU_FAIL").is_some() {
                Err(ShellError::Unsupported)
            } else {
                shell.native_context_menu(&paths, background, extended, client, owner, style)
            };
            match &result {
                Err(_) => {
                    let message = t!("notice.native_menu_fallback").into_owned();
                    let _ = tx.send(AppEvent::Notice(Ok(message)));
                }
                Ok(NativeMenuOutcome::Ran) => {
                    // As after a command from Arke's own menu: refresh what commands like "Pin to
                    // Quick Access" or "Always keep on this device" may have changed.
                    let _ = tx.send(AppEvent::ShellCommandDone);
                    let _ = tx.send(AppEvent::CloudPinned(items.clone()));
                    std::thread::sleep(crate::quick_access::AFTER_COMMAND_AGAIN);
                    let _ = tx.send(AppEvent::ShellCommandDone);
                    let _ = tx.send(AppEvent::CloudPinned(items.clone()));
                }
                Ok(_) => {}
            }
            let _ = done.send(result);
        });
        Some(outcome)
    }

    fn build_list_native_menu(
        &mut self,
        targets: &[(PathBuf, bool)],
        extended: bool,
        cx: &mut Context<Self>,
    ) -> (ArkeNativeExtras, Vec<ListNativeAction>) {
        let mut menu = ArkeNativeMenu::new("Arke");
        let mut actions = Vec::new();
        let mut extras = ArkeNativeExtras::default();
        let embed = SettingsStore::global(cx).read(cx).settings.native_embed_arke;
        // Built from the same rows as Arke's own menu (including layout, hidden and custom rows);
        // the platform drops rows Windows already shows at the top level.
        let (entries, _new_list, _tags) =
            self.build_arke_entries(targets, extended, crate::settings::MenuScope::Native, cx);
        let background = targets.is_empty();
        let mut action_items = Vec::new();
        let mut leading_entries = Vec::new();
        let mut body = Vec::new();
        for entry in entries {
            match entry {
                MenuEntry::Actions(items) => action_items.extend(items),
                other if background && is_background_leading(&other) => {
                    leading_entries.push(other);
                }
                other => body.push(other),
            }
        }
        for entry in leading_entries {
            push_menu_entry(&mut extras.leading, &mut actions, entry);
        }
        if embed {
            // Put Arke's rows directly into the Windows main menu (beside the shell's rows),
            // followed by the fallback that opens Arke's full menu.
            for item in action_items {
                push_menu_item(&mut extras.top_extra, &mut actions, item);
            }
            for entry in body {
                push_menu_entry(&mut extras.top_extra, &mut actions, entry);
            }
            extras.top_extra.push(ArkeNativeEntry::Separator);
            extras.top_extra.push(ArkeNativeEntry::Item {
                label: t!("menu.open_arke_menu").into_owned(),
                enabled: true,
                checked: false,
            });
            actions.push(ListNativeAction::OpenFullMenu);
            extras.menu = None;
        } else {
            for item in action_items {
                push_menu_item(&mut menu.entries, &mut actions, item);
            }
            for entry in body {
                push_menu_entry(&mut menu.entries, &mut actions, entry);
            }
            menu.separator();
            menu.item(t!("menu.open_arke_menu").into_owned(), true, false);
            actions.push(ListNativeAction::OpenFullMenu);
            extras.menu = Some(menu.tidy());
        }
        (extras, actions)
    }

    fn run_list_native_action(
        &mut self,
        action: ListNativeAction,
        position: Point<Pixels>,
        extended: bool,
        targets: Vec<(PathBuf, bool)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            ListNativeAction::OpenFullMenu => {
                let targets = self.menu_targets();
                self.show_arke_context_menu(position, extended, targets, window, cx);
            }
            ListNativeAction::Command(command) => {
                let mut menu = ContextMenu::new(position, Vec::new(), cx.focus_handle(), targets, None);
                menu.extended = extended;
                self.context_menu.open = Some(menu);
                self.run_menu_command(command, window, cx);
            }
        }
    }
}
