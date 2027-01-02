// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! "Similar results" in search results (#396) and in the folder's own filtered list (#1364).
//!
//! A search lists the names that have the text as typed, in every scope. Names that only have its
//! letters in order (fuzzy matches) wait behind one closed row after them, without a count, and
//! aren't looked for until it is opened: the usual search costs nothing more. When nothing matches
//! as typed, the similar names are listed right away under a note saying so. A query starting with
//! `'` asks for exact matches only and gets no such row.
//!
//! - The hits keep the exact ones first and the similar ones last
//!   ([`arke_core::SearchResults::similar`], `Filtered` for the folder's list), in any sort order.
//! - "This folder" keeps its view. In Details, the column view and the icons the row is between the
//!   items as it is between hits (after the groups, when grouped). The List view and the photo wall
//!   have no rows to put it between: it stays under the list.
//! - The row is a list row, not a hit: the menus, opening and the count in the status bar only see
//!   hits (so similar results left closed aren't counted). Rows and hits are converted for drawing
//!   and scrolling only, as with group headers (`explorer/groups.rs`).
//! - The keyboard stops on it like on a row (`Similar::focus`, with no hit under the cursor): Up
//!   and Down go through it, Enter and Space open or close it, and the cursor stays on it, so Down
//!   then goes to the first similar hit. Closed, it is the last stop.

use std::ops::Range;
use std::sync::Arc;

use arke_core::index_query::{self as iq, NameMatch};
use arke_core::{SearchHit, SearchSort};
use gpui::{
    AnyElement, ClickEvent, Context, MouseButton, MouseDownEvent, Pixels, ScrollStrategy,
    SharedString, Window, div, prelude::*, px, svg,
};

use super::groups::Groups;
use super::{Explorer, Landing, Lines, Step};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::theme;

/// The extra row of a search's results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SimilarRow {
    /// After the exact hits, closed: similar names aren't looked for.
    Closed,
    /// After the exact hits, open: the similar hits follow it.
    Open,
    /// Nothing matched as typed: a note above the similar hits.
    Only,
}

impl SimilarRow {
    /// The extra row of `listed` hits, the last `similar` of them similar ones, with the hit it
    /// comes before; `None` when there is none. `opened`: the similar ones were asked for;
    /// `possible`: the query can have any.
    pub(super) fn of(
        listed: usize,
        similar: usize,
        opened: bool,
        possible: impl FnOnce() -> bool,
    ) -> Option<(usize, Self)> {
        let exact = listed.saturating_sub(similar);
        if exact == 0 {
            return (similar > 0).then_some((0, Self::Only));
        }
        if !possible() {
            return None;
        }
        let open = opened || similar > 0;
        Some((exact, if open { Self::Open } else { Self::Closed }))
    }
}

/// One row layout of the search results with the local-first group rows.
#[derive(Clone, Copy, Debug)]
struct SearchLayout {
    direct: usize,
    local: usize,
    exact: usize,
    sub_row: Option<usize>,
    sub_first: usize,
    sub_visible: usize,
    pc_row: Option<usize>,
    pc_first: usize,
    pc_visible: usize,
    after_exact: usize,
    similar_row: Option<usize>,
    total: usize,
}

/// `hits` in `sort` order, with the last `similar` of them (the similar matches) kept after the
/// others.
pub(crate) fn sort_hits(
    hits: &[Arc<SearchHit>],
    similar: usize,
    sort: SearchSort,
) -> Vec<Arc<SearchHit>> {
    let split = hits.len().saturating_sub(similar);
    let mut out = arke_core::sort_search_hits(&hits[..split], sort);
    out.extend(arke_core::sort_search_hits(&hits[split..], sort));
    out
}

/// Hit at list row `row` when the extra row is at `at`; `None` for the extra row itself.
#[cfg(test)]
pub(crate) const fn hit_at_row(row: usize, at: Option<usize>) -> Option<usize> {
    match at {
        Some(at) if row == at => None,
        Some(at) if row > at => Some(row - 1),
        _ => Some(row),
    }
}

/// List row of hit `ix` when the extra row is at `at`.
pub(crate) const fn row_of_hit(ix: usize, at: Option<usize>) -> usize {
    match at {
        Some(at) if ix >= at => ix + 1,
        _ => ix,
    }
}

/// "Similar results"' own state: the query text it was opened for, the text nothing matched as
/// typed and whether the keyboard cursor is on its row. Only this module reads it; the scope
/// strip closes it and the search results' keys move off its row.
pub(super) struct Similar {
    /// Opened for this query text; another text closes it.
    open: Option<String>,
    /// Nothing in the subfolders matched this query text as typed, so the walk lists similar
    /// names instead (#396).
    fallback: Option<String>,
    /// The keyboard cursor is on the row (`search.cursor` is then `None`: the row isn't a hit).
    focus: bool,
}

impl Similar {
    pub(super) const fn new() -> Self {
        Self {
            open: None,
            fallback: None,
            focus: false,
        }
    }

    /// Closed, and no longer listed for a query that matched nothing as typed.
    pub(super) fn close(&mut self) {
        self.open = None;
        self.fallback = None;
    }

    /// The keyboard cursor left the row.
    pub(super) const fn unfocus(&mut self) {
        self.focus = false;
    }
}

impl Explorer {
    /// Whether similar results could add anything to the exact ones for the query typed.
    fn query_has_similar(&self) -> bool {
        // The clock only shifts date ranges, which doesn't change the name text.
        iq::has_similar(&iq::Query::parse(&self.query, iq::Clock::default()).text)
    }

    /// Whether the user opened similar results for the query typed.
    pub(super) fn similar_opened(&self) -> bool {
        self.similar.open.as_deref() == Some(self.query.as_str())
    }

    /// How the subfolder search matches names now: as typed, or fuzzily once similar results
    /// were opened or nothing matched as typed.
    pub(super) fn search_names(&self) -> NameMatch {
        let fallback = self.similar.fallback.as_deref() == Some(self.query.as_str());
        if self.similar_opened() || fallback {
            NameMatch::Similar
        } else {
            NameMatch::Exact
        }
    }

    /// The subfolder search's query.
    pub(super) fn search_query(&self) -> iq::Query {
        iq::Query {
            names: self.search_names(),
            ..iq::Query::parse(&self.query, crate::platform::sys::clock())
        }
    }

    /// The finished exact search found nothing in the subfolders: look for similar names instead.
    /// Returns whether it did (the empty result is then not shown).
    pub(super) fn fall_back_to_similar(&mut self, results: &arke_core::SearchResults) -> bool {
        if results.searching
            || !results.hits.is_empty()
            || self.search_names() != NameMatch::Exact
            || !self.query_has_similar()
        {
            return false;
        }
        self.similar.fallback = Some(self.query.clone());
        self.search.service.set_parsed(self.search_query());
        true
    }

    /// The extra row of the results on screen, with the hit (in the folder's own list, the item)
    /// it comes before; `None` when there is none.
    pub(crate) fn similar_row(&self) -> Option<(usize, SimilarRow)> {
        if !self.search.mode {
            return self.filter_similar_row();
        }
        let results = self.search.results.as_ref()?;
        let opened = self.similar_opened();
        SimilarRow::of(results.hits.len(), results.similar, opened, || {
            self.query_has_similar()
        })
    }

    /// The search list's rows while the current-folder-first option splits the results: where the
    /// subfolders and rest-of-PC group rows sit, which hits show under each fold, and where
    /// "Similar results" starts.
    fn search_layout(&self) -> Option<SearchLayout> {
        if !self.search.mode {
            return None;
        }
        let results = self.search.results.as_ref()?;
        let sections = self.search.local_first.sections(results)?;
        let local = &self.search.local_first;
        let has_similar = self.similar_row().is_some();
        let similar_count = results.hits.len().saturating_sub(sections.exact);
        let mut row = sections.direct;
        let sub_row = sections.sub_row.then_some(row);
        if sections.sub_row {
            row += 1;
        }
        let sub_first = row;
        let sub_visible = if sections.sub_row && !local.subfolders_collapsed() {
            sections.local - sections.direct
        } else {
            0
        };
        row += sub_visible;
        let pc_row = sections.pc_row.then_some(row);
        if sections.pc_row {
            row += 1;
        }
        let pc_first = row;
        let pc_visible = if sections.pc_row && !local.collapsed() {
            sections.exact - sections.local
        } else {
            0
        };
        row += pc_visible;
        let after_exact = row;
        let similar_row = has_similar.then_some(after_exact);
        let total = after_exact + usize::from(has_similar) + similar_count;
        Some(SearchLayout {
            direct: sections.direct,
            local: sections.local,
            exact: sections.exact,
            sub_row,
            sub_first,
            sub_visible,
            pc_row,
            pc_first,
            pc_visible,
            after_exact,
            similar_row,
            total,
        })
    }

    /// Where the "Subfolders" group row is, when the folder shown and its subfolders both have
    /// matches and the split option is on.
    pub(super) fn search_subfolders_row(&self) -> Option<usize> {
        self.search_layout()?.sub_row
    }

    /// Where the "PC files" section row is, when the current folder's hits and the rest of the PC
    /// both have matches: a row of its own between the two sections of the results.
    pub(super) fn search_divider_row(&self) -> Option<usize> {
        self.search_layout()?.pc_row
    }

    /// "Similar results"' display row, moved down by the local-first group rows above it.
    pub(super) fn search_similar_row(&self) -> Option<(usize, SimilarRow)> {
        let (_, kind) = self.similar_row()?;
        let at = match self.search_layout() {
            Some(layout) => return layout.similar_row.map(|row| (row, kind)),
            None => self.similar_row()?.0,
        };
        Some((at, kind))
    }

    /// The hit at search-list row `row`; `None` for a group row, a folded section's hidden hits,
    /// or "Similar results".
    pub(super) fn search_hit_at_row(&self, row: usize) -> Option<usize> {
        if !self.search.mode {
            return None;
        }
        if let Some(layout) = self.search_layout() {
            if row < layout.direct {
                return Some(row);
            }
            if layout.sub_row == Some(row) {
                return None;
            }
            if layout.sub_visible > 0
                && row >= layout.sub_first
                && row < layout.sub_first + layout.sub_visible
            {
                return Some(layout.direct + (row - layout.sub_first));
            }
            if layout.pc_row == Some(row) {
                return None;
            }
            if layout.pc_visible > 0
                && row >= layout.pc_first
                && row < layout.pc_first + layout.pc_visible
            {
                return Some(layout.local + (row - layout.pc_first));
            }
            if layout.similar_row == Some(row) {
                return None;
            }
            if row >= layout.after_exact && row < layout.total {
                let start = layout.after_exact + usize::from(layout.similar_row.is_some());
                if row >= start {
                    return Some(layout.exact + (row - start));
                }
            }
            return None;
        }
        match self.similar_row().map(|(at, _)| at) {
            Some(at) if row == at => None,
            Some(at) if row > at => Some(row - 1),
            _ => Some(row),
        }
    }

    /// Whether the keyboard cursor is on "Similar results" (and the row is there to be on).
    pub(crate) fn similar_focused(&self) -> bool {
        self.similar.focus
            && (self.search.mode || self.cursor.is_none())
            && matches!(
                self.similar_row(),
                Some((_, SimilarRow::Closed | SimilarRow::Open))
            )
    }

    /// Puts the keyboard cursor on "Similar results": no hit is under it then. In the folder's
    /// list, what was selected goes as `landing` says.
    fn focus_similar_row(&mut self, landing: Landing, cx: &mut Context<Self>) {
        self.similar.focus = true;
        if self.search.mode {
            self.search.cursor = None;
            let at = self.search_similar_row().map_or(0, |(at, _)| at);
            self.search
                .scroll
                .scroll_to_item(at, ScrollStrategy::Nearest);
        } else {
            self.cursor = None;
            match landing {
                Landing::Select => {
                    self.selection.clear();
                    self.selection.set_cursor_name(None);
                }
                // The anchor stays, so Shift goes on past the row.
                Landing::Extend | Landing::Cursor => self.selection.leave_cursor(),
            }
            if let Some(row) = self.similar_list_row() {
                self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
            }
        }
        cx.notify();
    }

    /// The row stays under the folder's list, whose items run on past where it would be: in the
    /// List view's columns and on the photo wall.
    fn similar_is_apart(&self) -> bool {
        self.flow_active() || self.photos_active()
    }

    /// Where the row is in the folder's list, in the rows (or the icons' slots) it scrolls by;
    /// `None` where it isn't in it.
    fn similar_list_row(&self) -> Option<usize> {
        let (at, _) = self.similar_row()?;
        if self.similar_is_apart() {
            None
        } else if self.grid_active() {
            self.grid_groups()?.similar_slot()
        } else {
            Some(self.lead_rows(at))
        }
    }

    /// A cursor key in the folder's filtered list (see [`Self::search_move_by`]): the keys go
    /// where the view takes them, and stop on the row on the way past it.
    fn filter_move_by(
        &mut self,
        step: Step,
        landing: Landing,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        // Quick Look covers the list: from item to item.
        if self.quick_look.open {
            return false;
        }
        let Some((at, kind @ (SimilarRow::Closed | SimilarRow::Open))) = self.similar_row() else {
            return false;
        };
        let len = self.list_len();
        // Under the list, it is past the last item.
        let at = if self.similar_is_apart() { len } else { at };
        if self.similar_focused() {
            let to = match step {
                Step::First => Some(0),
                Step::Prev | Step::Left | Step::PageUp => at.checked_sub(1),
                Step::Next | Step::Right | Step::PageDown => (at < len).then_some(at),
                Step::Last => (at < len).then(|| len - 1),
            };
            let back = matches!(step, Step::Prev | Step::Left | Step::PageUp);
            let Some(ix) = to.and_then(|ix| self.skip_collapsed(ix, !back)) else {
                return true;
            };
            self.land_on(ix, landing, cx);
            return true;
        }
        let Some(cursor) = self.cursor else {
            return false;
        };
        let to = self.target(step, window);
        let stops = match step {
            Step::Next | Step::Right => cursor < at && (to >= at || to == cursor),
            Step::PageDown => cursor < at && at == len && (to >= at || to == cursor),
            Step::Last => kind == SimilarRow::Closed,
            Step::Prev | Step::Left => cursor >= at && to < at,
            Step::PageUp | Step::First => false,
        };
        if stops {
            self.focus_similar_row(landing, cx);
        }
        stops
    }

    /// A cursor key in a list that has "Similar results" to stop on: moves by list rows, the row
    /// included. Returns `false` (nothing done) without such a row, or where the folder's own
    /// list has no stop on the way, so the key moves by items as before.
    pub(super) fn search_move(
        &mut self,
        step: Step,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.search_move_by(step, Landing::Select, window, cx)
    }

    /// [`Self::search_move`] with Shift: landing on a hit extends the selection to it (#413).
    pub(super) fn search_extend_move(
        &mut self,
        step: Step,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.search_move_by(step, Landing::Extend, window, cx)
    }

    /// [`Self::search_move`] with Ctrl: landing on a hit leaves the selection as it is (D#1160).
    pub(super) fn search_cursor_move(
        &mut self,
        step: Step,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.search_move_by(step, Landing::Cursor, window, cx)
    }

    fn search_move_by(
        &mut self,
        step: Step,
        landing: Landing,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.search.mode {
            return self.filter_move_by(step, landing, window, cx);
        }
        if matches!(step, Step::Left | Step::Right) {
            return false;
        }
        let has_similar = matches!(
            self.similar_row(),
            Some((_, SimilarRow::Closed | SimilarRow::Open))
        );
        let has_groups =
            self.search_subfolders_row().is_some() || self.search_divider_row().is_some();
        if !has_similar && !has_groups {
            return false;
        }
        let current = if self.similar_focused() {
            self.search_similar_row().map(|(row, _)| row)
        } else {
            self.search.cursor.map(|ix| self.search_row_of(ix))
        };
        let rows = Lines {
            len: self.search_row_count(),
            across: 1,
            page: self.page_rows(window),
        };
        let mut target = rows.target(current, step);
        while self.search_subfolders_row() == Some(target)
            || self.search_divider_row() == Some(target)
        {
            let next = rows.target(Some(target), step);
            if next == target {
                break;
            }
            target = next;
        }
        match self.search_hit_at_row(target) {
            None
                if has_similar
                    && self
                        .search_similar_row()
                        .is_some_and(|(row, _)| row == target) =>
            {
                self.focus_similar_row(landing, cx);
            }
            None => return true,
            Some(ix) => self.land_on(ix, landing, cx),
        }
        true
    }

    /// A cursor key goes to hit `ix`.
    fn land_on(&mut self, ix: usize, landing: Landing, cx: &mut Context<Self>) {
        match landing {
            Landing::Extend => self.extend_index(ix, cx),
            Landing::Select => self.select_index(ix, cx),
            Landing::Cursor => self.move_cursor_to(ix, cx),
        }
    }

    /// Rows in the results list: the hits, the local-first group rows and "Similar results";
    /// folded sections' hits take no rows.
    pub(crate) fn search_row_count(&self) -> usize {
        if let Some(layout) = self.search_layout() {
            return layout.total;
        }
        let hits = self.search.results.as_ref().map_or(0, |r| r.hits.len());
        hits + usize::from(self.similar_row().is_some())
    }

    /// List row of hit `ix` (for scrolling to it).
    pub(crate) fn search_row_of(&self, ix: usize) -> usize {
        if !self.search.mode {
            return row_of_hit(ix, self.similar_row().map(|(at, _)| at));
        }
        if let Some(layout) = self.search_layout() {
            if ix < layout.direct {
                return ix;
            }
            if ix < layout.local {
                return match layout.sub_row {
                    Some(row) if self.search.local_first.subfolders_collapsed() => row,
                    _ => layout.sub_first + (ix - layout.direct),
                };
            }
            if ix < layout.exact {
                return match layout.pc_row {
                    Some(row) if self.search.local_first.collapsed() => row,
                    _ => layout.pc_first + (ix - layout.local),
                };
            }
            let start = layout.after_exact + usize::from(layout.similar_row.is_some());
            return start + (ix - layout.exact);
        }
        ix + usize::from(self.similar_row().is_some_and(|(at, _)| ix >= at))
    }

    /// Opens or closes "Similar results" (a click on the row, or a screen reader's expand and
    /// collapse).
    pub(crate) fn toggle_similar(&mut self, cx: &mut Context<Self>) {
        match self.similar_row() {
            Some((_, SimilarRow::Closed)) => {
                self.similar.open = Some(self.query.clone());
                if self.search.global {
                    self.run_global(cx);
                } else {
                    self.match_names_again(cx);
                }
            }
            Some((_, SimilarRow::Open)) => {
                self.similar.open = None;
                if self.search.mode {
                    self.drop_similar_hits();
                } else {
                    self.filter.drop_similar();
                }
                if self.search.global {
                    self.pc_similar_closed(cx);
                } else {
                    self.match_names_again(cx);
                }
            }
            Some((_, SimilarRow::Only)) | None => return,
        }
        cx.notify();
    }

    /// Similar names were opened or closed: asks the subfolder search, or the filter of the
    /// folder's list, for the names wanted now. What the filter has already is kept.
    fn match_names_again(&mut self, cx: &mut Context<Self>) {
        if self.search.mode {
            if self.searches_tags() {
                self.search_tagged(super::search_select::Fresh::Changed, cx);
            } else if self.search.root.is_some() {
                self.search.service.set_parsed(self.search_query());
            }
            return;
        }
        self.ensure_filtered(cx);
        self.drop_filtered_out();
        self.resolve_cursor();
    }

    /// Takes the similar hits off the results on screen (closing them needs no search).
    fn drop_similar_hits(&mut self) {
        let Some(results) = self.search.results.as_mut() else {
            return;
        };
        if results.similar == 0 {
            return;
        }
        let exact = results.hits.len().saturating_sub(results.similar);
        results.hits = Arc::new(results.hits[..exact].to_vec());
        results.matched = u32::try_from(exact).unwrap_or(u32::MAX);
        results.similar = 0;
        // The relevance order has the exact ones first too.
        if let Some(relevance) = self.search.relevance.take() {
            let kept = relevance[..exact.min(relevance.len())].to_vec();
            self.search.relevance = Some(Arc::new(kept));
        }
        self.search.cursor = self.search.cursor.and_then(|ix| {
            if ix < exact {
                Some(ix)
            } else {
                exact.checked_sub(1)
            }
        });
        self.sync_search_pick();
    }

    /// Rows `range` of the folder's filtered list with the extra row (`kind`) among them, before
    /// item `at`: the items before it, in their `groups` when grouped, then the row and the
    /// similar items.
    pub(super) fn render_rows_around_similar(
        &mut self,
        (at, kind): (usize, SimilarRow),
        groups: Option<&Groups>,
        range: Range<usize>,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let lead = groups.map_or(at, |g| g.rows.len());
        let mut out = Vec::with_capacity(range.len());
        if range.start < lead {
            let rows = range.start..range.end.min(lead);
            if let Some(groups) = groups {
                out.extend(self.render_grouped_rows(groups, rows, focused, cx));
            } else {
                out.extend(self.render_rows(rows, focused, cx));
            }
        }
        if range.contains(&lead) {
            out.push(self.similar_row_element(lead, kind, None, focused, cx));
        }
        if range.end > lead + 1 {
            // The row takes a place the items don't count.
            let item = |row: usize| row - lead - 1 + at;
            let items = item(range.start.max(lead + 1))..item(range.end);
            out.extend(self.render_rows(items, focused, cx));
        }
        out
    }

    /// `list`, a view without rows of items, with the extra row under it.
    pub(super) fn with_similar_below(
        &self,
        list: AnyElement,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some((at, kind)) = self.similar_row() else {
            return list;
        };
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .child(list)
            .child(
                div()
                    .flex_none()
                    .px(theme::list_inset())
                    .child(self.similar_row_element(at, kind, None, focused, cx)),
            )
            .into_any_element()
    }

    /// How much of the list's height [`Self::with_similar_below`] takes.
    pub(super) fn similar_below_height(&self) -> Pixels {
        if self.similar_is_apart() && self.similar_row().is_some() {
            self.row_height()
        } else {
            Pixels::ZERO
        }
    }

    /// The group row between the shown folder's hits and its subfolders, or between the folder's
    /// results and the rest of the PC: "Subfolders" or "PC files", with the same chevron, colors
    /// and line as "Similar results", opened by default and folded by a click.
    pub(super) fn local_first_row_element(
        &self,
        row: usize,
        subfolders: bool,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = if subfolders {
            !self.search.local_first.subfolders_collapsed()
        } else {
            !self.search.local_first.collapsed()
        };
        let debug_id = if subfolders {
            "local-subfolders-row"
        } else {
            "local-first-row"
        };
        let label = SharedString::from(if subfolders {
            t!("list.subfolders").into_owned()
        } else {
            t!("list.computer_files").into_owned()
        });
        let a11y_label = label.clone();
        let group = SharedString::from(format!("local-first-row-{row}"));
        let wash = super::view::cells::row_wash(row, &group, false, false, focused, None);
        div()
            .id((debug_id, row))
            .debug_selector(move || debug_id.to_owned())
            .map(|d| match self.measured.cols {
                Some(c) => d.w(c.row).flex_none(),
                None => d.w_full(),
            })
            .h(self.row_height())
            .px(theme::s_12())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, _, _| {
                    // Not a press on empty space: no marquee.
                    this.press.row = true;
                }),
            )
            .a11y_item(row, false, false, move || a11y_label.to_string())
            .a11y_open_close(open, cx.entity().downgrade(), move |this, _, cx| {
                if subfolders {
                    this.toggle_subfolders(cx);
                } else {
                    this.toggle_local_first(cx);
                }
            })
            .group(group)
            .relative()
            .cursor_pointer()
            .child(wash)
            .child(
                div()
                    .size(theme::tree_chevron())
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        svg()
                            .path(Icon::ChevronRight.path())
                            .size(theme::icon_sm())
                            .text_color(theme::text_subtle())
                            .with_transformation(gpui::Transformation::rotate(gpui::radians(
                                if open {
                                    std::f32::consts::FRAC_PI_2
                                } else {
                                    0.
                                },
                            ))),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(theme::fs_14())
                    .text_color(theme::text_muted())
                    .child(label),
            )
            .child(div().flex_1().h(px(1.)).bg(theme::line()))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                window.focus(&this.list_focus, cx);
                if subfolders {
                    this.toggle_subfolders(cx);
                } else {
                    this.toggle_local_first(cx);
                }
            }))
            .into_any_element()
    }

    /// The extra row at list row `row`: "Similar results" with a chevron, opened and closed by a
    /// click, or the note that nothing matched as typed. As high as a row, or `height` (a slot of
    /// the icons).
    pub(super) fn similar_row_element(
        &self,
        row: usize,
        kind: SimilarRow,
        height: Option<Pixels>,
        focused: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let shell = div()
            .id(("similar-row", row))
            .debug_selector(|| "similar-row".to_owned())
            // As wide as the hit rows: Details rows end with their last column.
            .map(|d| match self.measured.cols {
                Some(c) => d.w(c.row).flex_none(),
                None => d.w_full(),
            })
            .h(height.unwrap_or_else(|| self.row_height()))
            .px(theme::s_12())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, _, _| {
                    // Not a press on empty space: no marquee.
                    this.press.row = true;
                }),
            );
        if kind == SimilarRow::Only {
            let note = t!("list.similar_only").into_owned();
            return shell
                .a11y(gpui::Role::Heading, note.clone())
                .aria_level(1)
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .child(note),
                )
                .into_any_element();
        }
        let open = kind == SimilarRow::Open;
        // Under the cursor it looks and reads like a hit under the cursor (search rows show the
        // cursor as the selection), with the same inset highlight.
        let on = self.similar_focused();
        let group = SharedString::from(format!("similar-row-{row}"));
        let wash = super::view::cells::row_wash(row, &group, on, false, focused, None);
        shell
            .a11y_item(row, on, on, || t!("list.similar").into_owned())
            .a11y_open_close(open, cx.entity().downgrade(), |this, _, cx| {
                this.toggle_similar(cx);
            })
            .group(group)
            .relative()
            .cursor_pointer()
            .child(wash)
            .child(
                div()
                    .size(theme::tree_chevron())
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        svg()
                            .path(Icon::ChevronRight.path())
                            .size(theme::icon_sm())
                            .text_color(theme::text_subtle())
                            .with_transformation(gpui::Transformation::rotate(gpui::radians(
                                if open {
                                    std::f32::consts::FRAC_PI_2
                                } else {
                                    0.
                                },
                            ))),
                    ),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(theme::fs_14())
                    .text_color(theme::text_muted())
                    .child(t!("list.similar").into_owned()),
            )
            .child(div().flex_1().h(px(1.)).bg(theme::line()))
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                window.focus(&this.list_focus, cx);
                // The cursor goes there, as on a clicked hit.
                this.focus_similar_row(Landing::Select, cx);
                this.toggle_similar(cx);
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The extra row sits between hits: rows and hits convert both ways around it.
    #[test]
    fn rows_skip_the_similar_row() {
        // Two exact hits, the row, then similar hits.
        assert_eq!(hit_at_row(0, Some(2)), Some(0));
        assert_eq!(hit_at_row(1, Some(2)), Some(1));
        assert_eq!(hit_at_row(2, Some(2)), None);
        assert_eq!(hit_at_row(3, Some(2)), Some(2));
        assert_eq!(row_of_hit(1, Some(2)), 1);
        assert_eq!(row_of_hit(2, Some(2)), 3);
        // The note above similar hits only.
        assert_eq!(hit_at_row(0, Some(0)), None);
        assert_eq!(hit_at_row(1, Some(0)), Some(0));
        assert_eq!(row_of_hit(0, Some(0)), 1);
        // No row.
        assert_eq!(hit_at_row(5, None), Some(5));
        assert_eq!(row_of_hit(5, None), 5);
    }
}
