// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.

//! Whole-PC search with the current folder's matches first: a local walk of the folder shown
//! runs beside the index query, and the combined list lists the folder's own hits (current folder
//! and its subfolders) before the rest of the PC. Kept apart from the upstream search code so it
//! can be removed or updated without touching the folder walk or the index.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arke_core::{SearchHit, SearchResults, SearchSort};
use gpui::Context;

use super::search_select::Fresh;
use super::{Explorer, similar};

/// The state of the optional current-folder-first whole-PC search.
#[derive(Default)]
pub(super) struct LocalFirst {
    /// Folder whose matches lead the results; `Some` while the option applies to the query.
    root: Option<PathBuf>,
    /// The whole-PC index results as they arrived.
    global: Option<SearchResults>,
    /// The current-folder walk's last snapshot.
    local: Option<SearchResults>,
    /// Whether this search separates hits in the folder shown from hits in its subfolders.
    split_subfolders: bool,
    /// Whether the rest-of-PC section is folded; open by default.
    collapsed: bool,
    /// Whether the subfolders section is folded; open by default.
    subfolders_collapsed: bool,
}

/// Where the current-folder-first results are split: hits directly in the folder shown
/// (`0..direct`), hits in its subfolders (`direct..local`), other PC hits (`local..exact`), then
/// the similar hits (`exact..`). The two group rows are shown only when both sides have hits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Sections {
    pub direct: usize,
    pub local: usize,
    pub exact: usize,
    pub sub_row: bool,
    pub pc_row: bool,
}

impl LocalFirst {
    pub(super) fn clear(&mut self) {
        self.root = None;
        self.global = None;
        self.local = None;
        self.split_subfolders = false;
        self.collapsed = false;
        self.subfolders_collapsed = false;
    }

    pub(super) const fn active(&self) -> bool {
        self.root.is_some()
    }

    pub(super) const fn collapsed(&self) -> bool {
        self.collapsed
    }

    pub(super) const fn subfolders_collapsed(&self) -> bool {
        self.subfolders_collapsed
    }

    /// The sections of `results` while the current-folder-first option applies to this search;
    /// `None` when neither section has its own group row.
    pub(super) fn sections(&self, results: &SearchResults) -> Option<Sections> {
        let root = self.root.as_ref()?;
        let root_key = arke_core::path::key(root);
        let exact = results.hits.len().saturating_sub(results.similar);
        let local = results.hits[..exact]
            .iter()
            .take_while(|hit| is_under(hit, &root_key))
            .count();
        if local == 0 {
            return None;
        }
        let direct = if self.split_subfolders {
            results.hits[..local]
                .iter()
                .take_while(|hit| is_direct(hit, &root_key))
                .count()
        } else {
            local
        };
        let sub_row = self.split_subfolders && direct < local;
        let pc_row = local < exact;
        (sub_row || pc_row).then_some(Sections {
            direct,
            local,
            exact,
            sub_row,
            pc_row,
        })
    }

    /// Whether hit `ix` is shown with the sections' fold state.
    pub(super) fn hit_visible(&self, ix: usize, sections: Sections) -> bool {
        if ix < sections.direct {
            true
        } else if ix < sections.local {
            !self.subfolders_collapsed
        } else if ix < sections.exact {
            !self.collapsed
        } else {
            true
        }
    }
}

impl Explorer {
    /// Starts, updates or stops the current-folder walk that backs the local-first whole-PC
    /// search. Called for each new whole-PC query; the index query runs beside it.
    pub(super) fn sync_local_first(&mut self, cx: &mut Context<Self>) {
        let (folder_first, split_subfolders) = {
            let store = crate::settings::SettingsStore::global(cx);
            let settings = &store.read(cx).settings;
            (
                settings.search_folder_first,
                settings.search_split_subfolders,
            )
        };
        let wanted = self.search.global
            && Self::computer_enabled(cx)
            && !self.searches_tags()
            && !self.query.trim().is_empty()
            && folder_first;
        let root = wanted
            .then(|| self.current_path().map(Path::to_path_buf))
            .flatten();
        let Some(root) = root else {
            if self.search.local_first.root.take().is_some() {
                self.search.service.stop();
                self.search.root = None;
                self.search.local_first.global = None;
                self.search.local_first.local = None;
            }
            return;
        };
        if self.search.local_first.root.as_ref() != Some(&root) {
            self.search.local_first.root = Some(root.clone());
        }
        self.search.local_first.split_subfolders = split_subfolders;
        self.search.local_first.collapsed = false;
        self.search.local_first.subfolders_collapsed = false;
        // A new query starts a new local snapshot; results already on screen stay until the
        // index query for it answers.
        self.search.local_first.global = None;
        self.search.local_first.local = None;
        let key = (root.clone(), self.display.show_hidden);
        let query = self.search_query();
        let listing = self.root_listing(&root);
        if self.search.root.as_ref() == Some(&key) && !self.search.stale {
            self.search.service.set_listed(query, listing);
        } else {
            self.search.stale = false;
            self.search
                .service
                .start_listed(root, self.display.show_hidden, query, listing);
            self.search.root = Some(key);
            self.search.gone.clear();
        }
    }

    /// Handles a snapshot from the current-folder walk in whole-PC mode.
    pub(super) fn handle_local_first_search(
        &mut self,
        results: SearchResults,
        cx: &mut Context<Self>,
    ) {
        if !self.search.local_first.active() {
            return;
        }
        self.search.local_first.local = Some(results);
        if self.search.local_first.global.is_some() {
            self.show_local_first(Fresh::Changed, cx);
        }
    }

    /// Takes the whole-PC index results: combines them with the current-folder walk when the
    /// option is on, or shows them unchanged otherwise.
    pub(super) fn deliver_global_results(
        &mut self,
        results: SearchResults,
        why: Fresh,
        cx: &mut Context<Self>,
    ) {
        if !self.search.local_first.active() {
            if self.show_search_results(results, why) {
                cx.notify();
            }
            return;
        }
        self.search.local_first.global = Some(results);
        self.show_local_first(why, cx);
    }

    fn show_local_first(&mut self, why: Fresh, cx: &mut Context<Self>) {
        let Some(root) = self.search.local_first.root.clone() else {
            return;
        };
        let Some(global) = self.search.local_first.global.as_ref() else {
            return;
        };
        let split_subfolders = self.search.local_first.split_subfolders;
        let combined = combine(
            &root,
            self.search.local_first.local.as_ref(),
            global,
            self.similar_opened(),
            split_subfolders,
        );
        if self.show_search_results(combined, why) {
            cx.notify();
        }
    }

    /// Opens or folds the rest-of-PC section under the "PC files" row.
    pub(super) fn toggle_local_first(&mut self, cx: &mut Context<Self>) {
        self.toggle_local_group(false, cx);
    }

    /// Opens or folds the subfolders section under the "Subfolders" row.
    pub(super) fn toggle_subfolders(&mut self, cx: &mut Context<Self>) {
        self.toggle_local_group(true, cx);
    }

    fn toggle_local_group(&mut self, subfolders: bool, cx: &mut Context<Self>) {
        let Some(results) = self.search.results.as_ref() else {
            return;
        };
        let Some(sections) = self.search.local_first.sections(results) else {
            return;
        };
        if subfolders {
            if !sections.sub_row {
                return;
            }
            self.search.local_first.subfolders_collapsed =
                !self.search.local_first.subfolders_collapsed;
        } else {
            if !sections.pc_row {
                return;
            }
            self.search.local_first.collapsed = !self.search.local_first.collapsed;
        }
        let (cursor_update, visible) = {
            let local = &self.search.local_first;
            let total = results.hits.len();
            let cursor_update = self.search.cursor.and_then(|cur| {
                (!local.hit_visible(cur, sections)).then(|| {
                    (0..cur)
                        .rev()
                        .find(|&ix| local.hit_visible(ix, sections))
                        .or_else(|| {
                            (cur + 1..total).find(|&ix| local.hit_visible(ix, sections))
                        })
                })
            });
            let visible = self.search_pick.picked.then(|| {
                results
                    .hits
                    .iter()
                    .enumerate()
                    .filter(|(ix, _)| local.hit_visible(*ix, sections))
                    .map(|(_, hit)| super::search_select::rel_entry(hit))
                    .collect::<Vec<arke_core::Entry>>()
            });
            (cursor_update, visible)
        };
        if let Some(cursor) = cursor_update {
            self.search.cursor = cursor;
        }
        if let Some(visible) = visible {
            self.search_pick.selection.retain_existing(&visible);
            self.sync_search_pick();
        }
        cx.notify();
    }

    /// Re-runs an open whole-PC search when the options that shape its current-folder sections
    /// change in settings.
    pub(super) fn local_first_settings_changed(&mut self, cx: &mut Context<Self>) {
        if !self.search.mode || !self.search.global || self.query.trim().is_empty() {
            return;
        }
        let (folder_first, split_subfolders) = {
            let store = crate::settings::SettingsStore::global(cx);
            let settings = &store.read(cx).settings;
            (
                settings.search_folder_first,
                settings.search_split_subfolders,
            )
        };
        let active = self.search.local_first.active();
        let changed = if folder_first {
            !active || self.search.local_first.split_subfolders != split_subfolders
        } else {
            active
        };
        if changed {
            self.run_global(cx);
        }
    }

    /// Sorts search hits for the header while keeping the current folder's subtree first when the
    /// local-first option applies.
    pub(super) fn sort_search_hits(
        &self,
        hits: &[Arc<SearchHit>],
        similar: usize,
        sort: SearchSort,
    ) -> Vec<Arc<SearchHit>> {
        let sorted = similar::sort_hits(hits, similar, sort);
        let Some(root) = self.search.local_first.root.as_ref() else {
            return sorted;
        };
        let split = sorted.len().saturating_sub(similar);
        let root_key = arke_core::path::key(root);
        let split_subfolders = self.search.local_first.split_subfolders;
        let mut direct = Vec::new();
        let mut subfolders = Vec::new();
        let mut other = Vec::new();
        for hit in &sorted[..split] {
            if is_under(hit, &root_key) {
                if split_subfolders && !is_direct(hit, &root_key) {
                    subfolders.push(Arc::clone(hit));
                } else {
                    direct.push(Arc::clone(hit));
                }
            } else {
                other.push(Arc::clone(hit));
            }
        }
        let mut out = Vec::with_capacity(sorted.len());
        out.extend(direct);
        out.extend(subfolders);
        out.extend(other);
        out.extend(sorted[split..].iter().cloned());
        out
    }
}

fn is_under(hit: &SearchHit, root_key: &str) -> bool {
    let key = arke_core::path::key(Path::new(&*hit.rel));
    arke_core::path::key_within(&key, root_key)
}

fn is_direct(hit: &SearchHit, root_key: &str) -> bool {
    let path = Path::new(&*hit.rel);
    arke_core::path::parent(path)
        .is_some_and(|parent| arke_core::path::key(&parent) == root_key)
}

/// One snapshot with the current folder's hits (the walk's own, then index hits below the folder
/// that the walk has not reported yet), then the index's other hits, then the similar ones.
fn combine(
    root: &Path,
    local: Option<&SearchResults>,
    global: &SearchResults,
    similar_open: bool,
    split_subfolders: bool,
) -> SearchResults {
    let root_key = arke_core::path::key(root);
    let mut seen: HashSet<String> = HashSet::new();
    let mut local_hits: Vec<Arc<SearchHit>> = Vec::new();
    if let Some(local) = local {
        let split = local.hits.len().saturating_sub(local.similar);
        local_hits.extend(expand_local(root, &local.hits[..split], &mut seen));
    }
    let split = global.hits.len().saturating_sub(global.similar);
    let mut local_indexed = Vec::new();
    let mut elsewhere = Vec::new();
    for hit in &global.hits[..split] {
        let key = arke_core::path::key(Path::new(&*hit.rel));
        if arke_core::path::key_within(&key, &root_key) {
            if seen.insert(key) {
                local_indexed.push(Arc::clone(hit));
            }
        } else {
            elsewhere.push(Arc::clone(hit));
        }
    }
    let mut exact: Vec<Arc<SearchHit>> = Vec::new();
    if split_subfolders {
        let mut direct = Vec::new();
        let mut subfolders = Vec::new();
        for hit in local_hits.into_iter().chain(local_indexed) {
            if is_direct(&hit, &root_key) {
                direct.push(hit);
            } else {
                subfolders.push(hit);
            }
        }
        exact.extend(direct);
        exact.extend(subfolders);
    } else {
        exact.extend(local_hits);
        exact.extend(local_indexed);
    }
    exact.extend(elsewhere);

    let mut similar = Vec::new();
    if similar_open || exact.is_empty() {
        if let Some(local) = local {
            let split = local.hits.len().saturating_sub(local.similar);
            similar.extend(expand_local(root, &local.hits[split..], &mut seen));
        }
        for hit in &global.hits[split..] {
            let key = arke_core::path::key(Path::new(&*hit.rel));
            if seen.insert(key) {
                similar.push(Arc::clone(hit));
            }
        }
    }
    let similar_count = similar.len();
    exact.extend(similar);
    let matched = u32::try_from(exact.len()).unwrap_or(u32::MAX);
    SearchResults {
        generation: global.generation,
        root: PathBuf::new(),
        hits: Arc::new(exact),
        matched,
        scanned: local.map_or(global.scanned, |r| r.scanned),
        errors: local.map_or(0, |r| r.errors),
        searching: local.is_none_or(|r| r.searching),
        truncated: global.truncated || local.is_some_and(|r| r.truncated),
        contents: global.contents || local.is_some_and(|r| r.contents),
        read: local.map_or(global.read, |r| r.read),
        unread: local.map_or(global.unread, |r| r.unread),
        missing: local.map_or(0, |r| r.missing),
        similar: similar_count,
    }
}

/// The local walk's hits with full paths, skipping paths already in `seen`.
fn expand_local(
    root: &Path,
    hits: &[Arc<SearchHit>],
    seen: &mut HashSet<String>,
) -> Vec<Arc<SearchHit>> {
    let mut out = Vec::new();
    for hit in hits {
        let path = root.join(&*hit.rel);
        let key = arke_core::path::key(&path);
        if !seen.insert(key) {
            continue;
        }
        let rel: Arc<str> = Arc::from(path.to_string_lossy().as_ref());
        out.push(Arc::new(SearchHit {
            rel,
            entry: hit.entry.clone(),
            snippet: hit.snippet.clone(),
        }));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use arke_core::{Entry, EntryKind};

    fn hit(path: &str, dir: bool) -> Arc<SearchHit> {
        let name = Path::new(path)
            .file_name()
            .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned());
        Arc::new(SearchHit {
            rel: Arc::from(path),
            entry: Entry::new(
                name.as_str(),
                if dir { EntryKind::Dir } else { EntryKind::File },
                1,
                None,
                0,
            ),
            snippet: None,
        })
    }

    fn results(
        root: &str,
        hits: Vec<Arc<SearchHit>>,
        similar: usize,
        searching: bool,
    ) -> SearchResults {
        let matched = u32::try_from(hits.len()).unwrap_or(u32::MAX);
        SearchResults {
            generation: Default::default(),
            root: PathBuf::from(root),
            hits: Arc::new(hits),
            matched,
            scanned: 0,
            errors: 0,
            searching,
            truncated: false,
            contents: false,
            read: 0,
            unread: 0,
            missing: 0,
            similar,
        }
    }

    #[test]
    fn current_folder_hits_come_before_the_rest_of_the_pc() {
        let root = Path::new(r"C:\work");
        let local = results(
            r"C:\work",
            vec![hit(r"local.txt", false), hit(r"sub\deep.txt", false)],
            0,
            false,
        );
        let global = results(
            "",
            vec![
                hit(r"C:\elsewhere\local.txt", false),
                hit(r"C:\work\indexed.txt", false),
                hit(r"C:\work\local.txt", false),
                hit(r"C:\work\sub\only-indexed.txt", false),
                hit(r"C:\work\sub\deep.txt", false),
            ],
            0,
            false,
        );
        let combined = combine(root, Some(&local), &global, false, false);
        let paths: Vec<&str> = combined.hits.iter().map(|h| &*h.rel).collect();
        assert_eq!(
            paths,
            [
                r"C:\work\local.txt",
                r"C:\work\sub\deep.txt",
                r"C:\work\indexed.txt",
                r"C:\work\sub\only-indexed.txt",
                r"C:\elsewhere\local.txt",
            ]
        );
        assert!(combined.root.as_os_str().is_empty());
        assert_eq!(combined.similar, 0);

        let split = combine(root, Some(&local), &global, false, true);
        let paths: Vec<&str> = split.hits.iter().map(|h| &*h.rel).collect();
        assert_eq!(
            paths,
            [
                r"C:\work\local.txt",
                r"C:\work\indexed.txt",
                r"C:\work\sub\deep.txt",
                r"C:\work\sub\only-indexed.txt",
                r"C:\elsewhere\local.txt",
            ],
            "direct hits lead, then subfolder hits, then the rest of the PC"
        );
    }

    #[test]
    fn similar_hits_stay_last_and_hide_once_exact_matches_exist() {
        let root = Path::new(r"C:\work");
        let local = results(
            r"C:\work",
            vec![hit(r"exact.txt", false), hit(r"simlar.txt", false)],
            1,
            false,
        );
        let global = results(
            "",
            vec![
                hit(r"C:\other\exact.txt", false),
                hit(r"C:\other\simlar.txt", false),
            ],
            1,
            false,
        );
        let combined = combine(root, Some(&local), &global, false, false);
        let paths: Vec<&str> = combined.hits.iter().map(|h| &*h.rel).collect();
        assert_eq!(
            paths,
            [r"C:\work\exact.txt", r"C:\other\exact.txt"],
            "similar hidden while exact matches exist"
        );
        let opened = combine(root, Some(&local), &global, true, false);
        let paths: Vec<&str> = opened.hits.iter().map(|h| &*h.rel).collect();
        assert_eq!(
            paths,
            [
                r"C:\work\exact.txt",
                r"C:\other\exact.txt",
                r"C:\work\simlar.txt",
                r"C:\other\simlar.txt",
            ]
        );
        assert_eq!(opened.similar, 2);
    }
}
