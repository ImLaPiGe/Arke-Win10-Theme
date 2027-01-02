// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Settings › Context menu: the menus' "More options" and "Copy path", the way to the page that
//! arranges the menus (`menu_editor.rs`), and the extra "Open with" programs (`menuprefs.rs`
//! draws them). The page's own state is the box a program's path is typed into.

use std::borrow::Cow;
use std::rc::Rc;

use gpui::{AnyElement, Context, Entity, Window, div, prelude::*};

use super::rows::{card, choice, choice_with, set, sub_row, switch};
use super::{Page, SettingsPanel};
use crate::assets::Icon;
use crate::settings::{CopyPathStyle, MenuScope, SettingsStore};
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

/// "Show More options in the menu itself": the switch that puts the Windows and other programs'
/// items in the main menu.
pub(super) fn expand_more(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Menu,
        t!("settings.expand_more_options"),
        Some(t!("settings.expand_more_options_desc")),
        switch("expand-more-options", p.s.expand_more_options, |st| {
            st.expand_more_options = !st.expand_more_options;
        }),
    )
}

/// "Use the native Windows context menu": show Windows' own classic menu on right-click instead
/// of Arke's, with every shell extension's items (WinRAR, 7-Zip, cloud drives, ...).
pub(super) fn native_windows(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Menu,
        t!("settings.native_context_menu"),
        Some(t!("settings.native_context_menu_desc")),
        switch("native-context-menu", p.s.native_context_menu, |st| {
            st.native_context_menu = !st.native_context_menu;
        }),
    )
}

/// Font family of the native Windows context menu (a line under its switch).
pub(super) fn native_menu_font(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let fonts = Rc::clone(&p.panel.fonts);
    let mut options: Vec<(usize, Cow<'static, str>)> =
        vec![(0, t!("settings.native_menu_font_default"))];
    options.extend(
        fonts
            .iter()
            .enumerate()
            .map(|(ix, name)| (ix + 1, Cow::Owned(name.to_string()))),
    );
    let mut current = fonts
        .iter()
        .position(|name| name.as_ref() == p.s.native_menu_font)
        .map_or(0, |ix| ix + 1);
    let custom = if current == 0 && !p.s.native_menu_font.is_empty() {
        let name = p.s.native_menu_font.clone();
        let ix = options.len();
        options.push((ix, Cow::Owned(name.clone())));
        current = ix;
        Some(name)
    } else {
        None
    };
    let click_fonts = Rc::clone(&fonts);
    sub_row(
        t!("settings.native_menu_font"),
        choice_with(
            "native-menu-font",
            &options,
            current,
            move |ix: usize, cx| {
                let fonts = Rc::clone(&click_fonts);
                let custom = custom.clone();
                set(cx, move |st| {
                    if ix == 0 {
                        st.native_menu_font.clear();
                    } else if let Some(name) = fonts.get(ix - 1) {
                        st.native_menu_font = name.to_string();
                    } else if let Some(name) = custom.as_ref() {
                        st.native_menu_font = name.clone();
                    }
                });
            },
            None,
            p.ui,
        ),
    )
}

/// Choices for a pixel size setting, including the configured value if it is not listed.
fn pixel_options(values: &[u16], current: u16) -> Vec<(u16, Cow<'static, str>)> {
    let mut options: Vec<(u16, Cow<'static, str>)> = values
        .iter()
        .map(|&value| (value, Cow::Owned(format!("{value} px"))))
        .collect();
    if !options.iter().any(|(value, _)| *value == current) {
        options.push((current, Cow::Owned(format!("{current} px"))));
        options.sort_by_key(|(value, _)| *value);
    }
    options
}

/// Font size of the native Windows context menu, in logical pixels.
pub(super) fn native_menu_font_size(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let options = pixel_options(
        &[10, 11, 12, 13, 14, 15, 16, 18, 20, 22, 24, 28],
        p.s.native_menu_font_size,
    );
    sub_row(
        t!("settings.native_menu_font_size"),
        choice(
            "native-menu-font-size",
            &options,
            p.s.native_menu_font_size,
            |st, v: u16| st.native_menu_font_size = v,
            p.ui,
        ),
    )
}

/// Row height (menu item size) of the native Windows context menu, in logical pixels.
pub(super) fn native_menu_size(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let options = pixel_options(
        &[16, 18, 20, 21, 22, 24, 26, 28, 30, 32, 36, 40],
        p.s.native_menu_row_height,
    );
    sub_row(
        t!("settings.native_menu_size"),
        choice(
            "native-menu-size",
            &options,
            p.s.native_menu_row_height,
            |st, v: u16| st.native_menu_row_height = v,
            p.ui,
        ),
    )
}

/// How "Copy path" writes a path (#408 #391).
pub(super) fn copy_path_options() -> [(CopyPathStyle, Cow<'static, str>); 3] {
    [
        (CopyPathStyle::Quoted, t!("settings.copy_path_quoted")),
        (CopyPathStyle::Plain, t!("settings.copy_path_plain")),
        (CopyPathStyle::Slash, t!("settings.copy_path_slash")),
    ]
}

/// "Copy path" as text: in quotes, as it is, or with forward slashes.
pub(super) fn copy_path_style(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::CopyPath,
        t!("settings.copy_path_style"),
        Some(t!("settings.copy_path_style_desc")),
        choice(
            "copy-path-style",
            &copy_path_options(),
            p.s.copy_path_style,
            |st, v| st.copy_path_style = v,
            p.ui,
        ),
    )
}

/// "Customize menu order": its page, where the menus are arranged by dragging (#1431).
pub(super) fn customize(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::ViewList,
        t!("menuorder.title"),
        None,
        super::rows::text_button(
            "menu-order-edit",
            t!("menuorder.edit"),
            cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                this.open_menu_editor(MenuScope::Arke, window, cx);
            }),
        ),
    )
}

/// "How to change the right-click menu": three short steps under its own title, so the two
/// styles and the drag-order page are easy to find without reading every card.
pub(super) fn context_menu_guide(_: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let steps = div()
        .flex()
        .flex_col()
        .gap(theme::s_6())
        .children(
            [
                t!("welcome.menu_how_1"),
                t!("welcome.menu_how_2"),
                t!("welcome.menu_how_3"),
            ]
            .into_iter()
            .enumerate()
            .map(|(ix, line)| {
                div()
                    .flex()
                    .gap(theme::s_8())
                    .text_size(theme::fs_13())
                    .text_color(theme::text_muted())
                    .child(
                        div()
                            .flex_none()
                            .font_weight(theme::FW_STRONG)
                            .text_color(theme::text())
                            .child(format!("{}.", ix + 1)),
                    )
                    .child(line)
            }),
        );
    super::rows::row_over(
        Icon::Menu,
        t!("settings.context_menu_guide"),
        None,
        None,
        steps.into_any_element(),
    )
}

/// "Customize Windows menu order": the native Windows 10 context menu's own configuration page,
/// separate from Arke's own menus.
pub(super) fn native_customize(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::ViewList,
        t!("settings.native_menu_order"),
        Some(t!("settings.native_menu_order_desc")),
        super::rows::text_button(
            "native-menu-order-edit",
            t!("menuorder.edit"),
            cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                this.open_menu_editor(MenuScope::Native, window, cx);
            }),
        ),
    )
}

/// The "Open with" programs, one under the other as a page's groups are.
pub(super) fn draw(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let sections = super::super::menuprefs::menu_section(
        p.s,
        &p.panel.app_input,
        (&p.panel.menu_rows, &p.panel.focus),
        p.window,
        cx,
    );
    div()
        .flex()
        .flex_col()
        .gap(theme::s_8())
        .children(sections)
        .into_any_element()
}

impl SettingsPanel {
    /// New app path field. Enter adds it (quotes from Explorer's "Copy as path" are stripped), Esc cancels.
    pub(super) fn on_app_input(
        &mut self,
        input: &Entity<TextInput>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if *event == InputEvent::Changed {
            return;
        }
        if *event == InputEvent::Confirm {
            let text = input.read(cx).committed_text();
            let text = text.trim().trim_matches('"').trim().to_string();
            if !text.is_empty() {
                let exe = std::path::PathBuf::from(text);
                input.update(cx, |input, cx| input.set_text("", cx));
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(
                        |st| {
                            if !st.open_with_extra.contains(&exe) {
                                st.open_with_extra.push(exe);
                            }
                        },
                        cx,
                    );
                });
            }
        }
        window.focus(&self.focus, cx);
    }
}
