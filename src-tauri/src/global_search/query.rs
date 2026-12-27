// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use crate::utils::{
    is_hidden_path, metadata_times_unix_ms, normalize_path, path_extension_lowercase,
};
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, LazyLock, Mutex, Weak,
};
use tantivy::schema::Value;
use tantivy::{DocAddress, Searcher, TantivyDocument};

use super::filter::EntryFilter;
use super::ignore::{builtin_ignored_paths, find_scan_root, normalize_case, IgnoredPathMatcher};
use super::index::{index_dir, open_or_create_index};
use super::matching::{match_rank, MatchBuffers, MatchKind, NameMatcher};
use super::name_scan::{find_candidates, find_newest};
use super::state::{GlobalSearchIndexFields, GLOBAL_SEARCH_STATE};
use super::types::{GlobalSearchQueryOptions, GlobalSearchResultEntry};

/// Candidates are ordered by the lowercase names in the index. Reading more of them than
/// needed lets names with a capital letter at the match, such as `quarterlyReport`, move up
/// once the real name is known.
const MIN_CANDIDATES: usize = 1000;

/// Entries listed by a filter alone match it equally well, so only their dates order them.
const FILTER_ONLY_SCORE: f32 = 1.0;

/// `None` when there is nothing to search for: a query without a name needs a filter.
struct SearchTerms {
    matcher: Option<NameMatcher>,
    filter: EntryFilter,
}

impl SearchTerms {
    fn new(query: &str, options: &GlobalSearchQueryOptions) -> Option<Self> {
        let matcher = NameMatcher::new(query, options.exact_match, options.typo_tolerance);
        (matcher.is_some() || !options.filters.is_empty()).then(|| Self {
            matcher,
            filter: EntryFilter::new(options),
        })
    }

    fn score(&self, name: &str, buffers: &mut MatchBuffers) -> Option<f32> {
        match &self.matcher {
            Some(matcher) => matcher.score(name, buffers),
            None => Some(FILTER_ONLY_SCORE),
        }
    }
}

#[derive(Default)]
struct WindowQueries(Mutex<std::collections::HashMap<String, Weak<AtomicBool>>>);

impl WindowQueries {
    fn start(&self, window: &str) -> Arc<AtomicBool> {
        let mut queries = self.0.lock().unwrap_or_else(|e| e.into_inner());
        queries.retain(|_, query| query.strong_count() > 0);
        let cancelled = Arc::new(AtomicBool::new(false));
        if let Some(previous) = queries
            .insert(window.to_owned(), Arc::downgrade(&cancelled))
            .and_then(|q| q.upgrade())
        {
            previous.store(true, Ordering::Relaxed);
        }
        cancelled
    }
}

static INDEX_QUERY: LazyLock<WindowQueries> = LazyLock::new(WindowQueries::default);
static PRIORITY_QUERY: LazyLock<WindowQueries> = LazyLock::new(WindowQueries::default);

#[test]
fn replacing_a_search_only_supersedes_its_own_window() {
    let queries = WindowQueries::default();
    let main = queries.start("main");
    let picker = queries.start("file-dialog");
    let next = queries.start("main");
    assert!(main.load(Ordering::Relaxed));
    assert!(!picker.load(Ordering::Relaxed));
    assert!(!next.load(Ordering::Relaxed));
}

pub async fn global_search_query(
    window: &str,
    app: tauri::AppHandle,
    query: String,
    options: GlobalSearchQueryOptions,
) -> Result<Vec<GlobalSearchResultEntry>, String> {
    let base_dir =
        crate::app_dirs::app_data_dir(&app).map_err(|error: tauri::Error| error.to_string())?;

    let request = INDEX_QUERY.start(window);
    tauri::async_runtime::spawn_blocking(move || {
        global_search_query_blocking(base_dir, query, options, request)
    })
    .await
    .map_err(|join_error| format!("Global search query task failed: {join_error}"))?
}

pub(super) fn global_search_query_blocking(
    base_dir: PathBuf,
    query: String,
    options: GlobalSearchQueryOptions,
    request: Arc<AtomicBool>,
) -> Result<Vec<GlobalSearchResultEntry>, String> {
    let Some(terms) = SearchTerms::new(&query, &options) else {
        return Ok(Vec::new());
    };
    let (searcher, fields, roots) = open_searcher(&base_dir)?;
    let index_search = IndexSearch {
        searcher,
        fields,
        roots,
        ignored_matcher: IgnoredPathMatcher::new(&builtin_ignored_paths()),
        terms: &terms,
        request: &request,
    };

    let Some(matcher) = &terms.matcher else {
        return index_search.newest(options.limit);
    };
    let mut results = index_search.find(matcher, MatchKind::Literal, options.limit)?;
    if results.len() < options.limit && matcher.finds_typos() {
        let remaining = options.limit - results.len();
        results.extend(index_search.find(matcher, MatchKind::Typo, remaining)?);
    }
    Ok(results)
}

/// A searcher keeps serving the last commit while a scan writes the next one.
fn open_searcher(
    base_dir: &Path,
) -> Result<(Searcher, GlobalSearchIndexFields, Vec<String>), String> {
    let needs_open = {
        let state = GLOBAL_SEARCH_STATE
            .read()
            .map_err(|error| error.to_string())?;
        state.index.is_none() || state.reader.is_none() || state.fields.is_none()
    };

    if needs_open {
        let (index, reader, fields) = open_or_create_index(&index_dir(base_dir))?;
        let mut state = GLOBAL_SEARCH_STATE
            .write()
            .map_err(|error| error.to_string())?;

        if state.index.is_none() || state.reader.is_none() || state.fields.is_none() {
            state.index = Some(index);
            state.reader = Some(reader);
            state.fields = Some(fields);
        }
    }

    let state = GLOBAL_SEARCH_STATE
        .read()
        .map_err(|error| error.to_string())?;
    let reader = state
        .reader
        .as_ref()
        .ok_or_else(|| "Search index reader is not initialized".to_string())?;
    let fields = state
        .fields
        .ok_or_else(|| "Search index fields are not initialized".to_string())?;

    Ok((
        reader.searcher(),
        fields,
        state.status.indexed_drive_roots.clone(),
    ))
}

struct IndexSearch<'a> {
    searcher: Searcher,
    fields: GlobalSearchIndexFields,
    roots: Vec<String>,
    ignored_matcher: IgnoredPathMatcher,
    terms: &'a SearchTerms,
    request: &'a AtomicBool,
}

impl IndexSearch<'_> {
    fn find(
        &self,
        matcher: &NameMatcher,
        kind: MatchKind,
        limit: usize,
    ) -> Result<Vec<GlobalSearchResultEntry>, String> {
        let candidates = find_candidates(
            &self.searcher,
            &self.fields,
            &self.terms.filter,
            limit.max(MIN_CANDIDATES),
            self.request,
            |name, buffers| matcher.score_kind(name, kind, buffers),
        )
        .map_err(|error| error.to_string())?;

        Ok(self.read_entries(&candidates, limit))
    }

    fn newest(&self, limit: usize) -> Result<Vec<GlobalSearchResultEntry>, String> {
        let candidates = find_newest(
            &self.searcher,
            &self.fields,
            &self.terms.filter,
            limit.max(MIN_CANDIDATES),
            self.request,
        )
        .map_err(|error| error.to_string())?;

        Ok(self.read_entries(&candidates, limit))
    }

    fn read_entries(
        &self,
        candidates: &[DocAddress],
        limit: usize,
    ) -> Vec<GlobalSearchResultEntry> {
        let mut results: Vec<GlobalSearchResultEntry> = candidates
            .par_iter()
            .map_init(MatchBuffers::default, |buffers, address| {
                if self.request.load(Ordering::Relaxed) {
                    return None;
                }
                let document: TantivyDocument = self.searcher.doc(*address).ok()?;
                self.result_entry(&document, buffers)
            })
            .flatten()
            .collect();

        sort_results(&mut results);
        results.truncate(limit);
        results
    }

    fn result_entry(
        &self,
        document: &TantivyDocument,
        buffers: &mut MatchBuffers,
    ) -> Option<GlobalSearchResultEntry> {
        let fields = &self.fields;
        let read_text = |field| document.get_first(field).and_then(|value| value.as_str());
        let read_number = |field| {
            document
                .get_first(field)
                .and_then(|value| value.as_u64())
                .unwrap_or(0)
        };

        let path = read_text(fields.path)?;
        let scan_root = find_scan_root(&self.roots, path).unwrap_or_default();
        if self.ignored_matcher.is_ignored(scan_root, path) {
            return None;
        }

        let name = read_text(fields.name)?;
        let score = self.terms.score(name, buffers)?;

        Some(GlobalSearchResultEntry {
            name: name.to_string(),
            ext: path_extension_lowercase(Path::new(path)),
            path: path.to_string(),
            size: read_number(fields.size),
            item_count: None,
            modified_time: read_number(fields.modified_time),
            accessed_time: 0,
            created_time: 0,
            mime: None,
            is_file: read_number(fields.is_file) == 1,
            is_dir: read_number(fields.is_dir) == 1,
            is_symlink: false,
            is_hidden: false,
            score,
            match_rank: match_rank(score),
        })
    }
}

/// Best matches first; of equally good ones, the most recently changed first.
fn sort_results(results: &mut [GlobalSearchResultEntry]) {
    results.par_sort_by(|entry_a, entry_b| {
        entry_b
            .score
            .total_cmp(&entry_a.score)
            .then_with(|| entry_b.modified_time.cmp(&entry_a.modified_time))
            .then_with(|| entry_a.path.cmp(&entry_b.path))
    });
}

pub async fn global_search_query_paths(
    window: &str,
    paths: Vec<String>,
    query: String,
    options: GlobalSearchQueryOptions,
) -> Result<Vec<GlobalSearchResultEntry>, String> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }

    let request = PRIORITY_QUERY.start(window);
    tauri::async_runtime::spawn_blocking(move || {
        global_search_query_paths_blocking(paths, query, options, request)
    })
    .await
    .map_err(|join_error| format!("Global search path query task failed: {join_error}"))?
}

pub(super) fn global_search_query_paths_blocking(
    paths: Vec<String>,
    query: String,
    options: GlobalSearchQueryOptions,
    request: Arc<AtomicBool>,
) -> Result<Vec<GlobalSearchResultEntry>, String> {
    let Some(terms) = SearchTerms::new(&query, &options) else {
        return Ok(Vec::new());
    };

    let all_searchable_paths: Vec<PathBuf> = paths
        .par_iter()
        .flat_map(|path_string| {
            let path = Path::new(path_string);
            let mut collected_paths = Vec::new();

            if request.load(Ordering::Relaxed) {
                return collected_paths;
            }
            if let Ok(metadata) = std::fs::metadata(path) {
                if metadata.is_dir() {
                    if let Ok(entries) = std::fs::read_dir(path) {
                        for entry_result in entries.flatten() {
                            if request.load(Ordering::Relaxed) {
                                break;
                            }
                            collected_paths.push(entry_result.path());
                        }
                    }
                } else {
                    collected_paths.push(path.to_path_buf());
                }
            }

            collected_paths
        })
        .collect();

    let mut results: Vec<GlobalSearchResultEntry> = all_searchable_paths
        .par_iter()
        .map_init(MatchBuffers::default, |buffers, path| {
            if request.load(Ordering::Relaxed) {
                return None;
            }
            let name = path
                .file_name()
                .and_then(|segment| segment.to_str())?
                .to_string();

            let wanted_types = terms.filter.wanted_types(&normalize_case(&name));
            if wanted_types.is_empty() {
                return None;
            }
            let score = terms.score(&name, buffers)?;

            let metadata = std::fs::metadata(path).ok()?;

            let is_file = metadata.is_file();
            let is_dir = metadata.is_dir();

            if !wanted_types.includes(is_file, is_dir) {
                return None;
            }

            let (modified_time, accessed_time, created_time) = metadata_times_unix_ms(&metadata);

            let size = if is_file { metadata.len() } else { 0 };

            let ext = path_extension_lowercase(path);

            let path_string = path.to_string_lossy().to_string();
            let normalized_path = normalize_path(&path_string);

            Some(GlobalSearchResultEntry {
                name,
                ext,
                path: normalized_path,
                size,
                item_count: None,
                modified_time,
                accessed_time,
                created_time,
                mime: None,
                is_file,
                is_dir,
                is_symlink: metadata.is_symlink(),
                is_hidden: is_hidden_path(path),
                score,
                match_rank: match_rank(score),
            })
        })
        .flatten()
        .collect();

    sort_results(&mut results);
    results.truncate(options.limit);
    Ok(results)
}
