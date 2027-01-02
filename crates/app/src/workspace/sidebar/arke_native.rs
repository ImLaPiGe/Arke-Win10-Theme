//! Arke commands embedded directly in the native Windows 10 menu for sidebar/Home/path-bar
//! places. Isolated from `submenu.rs`: the upstream menu only calls one hook, and the full Arke
//! place menu stays the fallback leaf.

use gpui::{Context, Pixels, Point, Window};

use super::{SidebarAction, SidebarRow};
use crate::native_menu_ext::{ArkeNativeExtras, ArkeNativeMenu, NativeMenuOutcome};
use crate::settings::SettingsStore;
use crate::workspace::Workspace;

#[derive(Clone)]
enum PlaceNativeAction {
    Run(SidebarAction),
    OpenFullMenu,
}

impl Workspace {
    /// Shows the native Windows menu for a place with Arke's own rows embedded under `Arke`.
    /// Returns `false` when the native menu setting is off or the place isn't on this PC, so the
    /// caller keeps the normal Arke menu path.
    pub(super) fn open_native_place_menu(
        &mut self,
        position: Point<Pixels>,
        path: std::path::PathBuf,
        folder: bool,
        items: Vec<SidebarRow>,
        by_key: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let (native, embed) = if cfg!(windows) && !arke_core::site::off_disk(&path) {
            let store = SettingsStore::global(cx).read(cx);
            (
                store.settings.native_context_menu,
                store.settings.native_embed_arke,
            )
        } else {
            (false, false)
        };
        if !native {
            return false;
        }
        let extended = !by_key && window.modifiers().shift;
        let keeps = super::submenu::removes_favorite(&items).then_some("pin");
        let (rows, side_actions) = self.place_rows(items.clone(), cx);
        self.close_sub_menu(window, cx);
        self.menu = None;
        self.place_menu = None;
        let view = self.active_view().clone();
        let entries = view.update(cx, |view, cx| {
            view.place_entries(
                rows,
                &path,
                folder,
                extended,
                keeps,
                crate::settings::MenuScope::Native,
                cx,
            )
        });
        let mut actions: Vec<PlaceNativeAction> = Vec::new();
        let arke_entries = crate::explorer::convert_entries(entries, &mut actions, &mut |command| {
            side_actions
                .iter()
                .find(|(row_command, _)| *row_command == command)
                .map(|(_, action)| PlaceNativeAction::Run(action.clone()))
        });
        let mut arke_menu = ArkeNativeMenu::new("Arke");
        arke_menu.entries = arke_entries;
        if !arke_menu.entries.is_empty() {
            arke_menu.separator();
        }
        arke_menu.item(t!("menu.open_arke_menu").into_owned(), true, false);
        actions.push(PlaceNativeAction::OpenFullMenu);
        let extras = if embed {
            ArkeNativeExtras {
                top_extra: arke_menu.entries,
                menu: None,
                ..Default::default()
            }
        } else {
            ArkeNativeExtras {
                menu: Some(arke_menu),
                ..Default::default()
            }
        };

        let targets = [(path, folder)];
        let outcome = view.update(cx, |view, cx| {
            view.spawn_native_context_menu(position, &targets, extended, window, cx, extras)
        });
        let Some(outcome) = outcome else {
            view.update(cx, |view, _| view.note_native_menu_fallback());
            return false;
        };
        cx.spawn_in(window, async move |this, cx| {
            let result = outcome.recv_async().await;
            let _ = this.update_in(cx, |this, window, cx| match result {
                Ok(Ok(NativeMenuOutcome::ArkeAction(index))) => {
                    if let Some(action) = actions.get(index).cloned() {
                        match action {
                            PlaceNativeAction::Run(action) => {
                                this.run_sidebar_action(action, window, cx);
                            }
                            PlaceNativeAction::OpenFullMenu => {
                                this.open_arke_folder_menu(
                                    position, items, extended, by_key, window, cx,
                                );
                            }
                        }
                    }
                }
                Ok(Err(_)) | Err(_) => {
                    this.open_arke_folder_menu(position, items, extended, by_key, window, cx);
                }
                Ok(Ok(_)) => {}
            });
        })
        .detach();
        true
    }
}
