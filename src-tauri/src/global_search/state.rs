// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use super::types::{GlobalSearchScanPhase, GlobalSearchStatus};
use once_cell::sync::Lazy;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};
use tantivy::schema::Field;
use tantivy::{Index, IndexReader};

#[derive(Debug, Clone, Copy)]
pub(super) struct GlobalSearchIndexFields {
    pub(super) path: Field,
    pub(super) parent: Field,
    pub(super) name: Field,
    pub(super) name_lower: Field,
    pub(super) is_file: Field,
    pub(super) is_dir: Field,
    pub(super) modified_time: Field,
    pub(super) size: Field,
}

pub(super) struct GlobalSearchState {
    pub(super) status: GlobalSearchStatus,
    pub(super) index: Option<Index>,
    pub(super) reader: Option<IndexReader>,
    pub(super) fields: Option<GlobalSearchIndexFields>,
    pub(super) cancel_flag: Arc<AtomicBool>,
    pub(super) indexed_scan_settings: Option<IndexedScanSettings>,
    pub(super) base_dir: Option<PathBuf>,
}

/// What the last completed scan covered, so folders changed by file operations can be
/// indexed the same way between scans.
#[derive(Debug, Clone)]
pub(super) struct IndexedScanSettings {
    pub(super) scan_depth: usize,
    pub(super) ignored_paths: Vec<String>,
}

pub(super) static GLOBAL_SEARCH_STATE: Lazy<Arc<RwLock<GlobalSearchState>>> = Lazy::new(|| {
    Arc::new(RwLock::new(GlobalSearchState {
        status: GlobalSearchStatus {
            is_scan_in_progress: false,
            is_committing: false,
            is_parallel_scan: false,
            scan_phase: GlobalSearchScanPhase::Idle,
            scan_reason: None,
            last_scan_time: None,
            last_scan_outcome: None,
            last_scan_reason: None,
            last_scan_started_time: None,
            last_scan_finished_time: None,
            last_scan_duration_ms: None,
            last_scan_indexed_item_count: None,
            last_scan_error: None,
            indexed_item_count: 0,
            scan_indexed_item_count: 0,
            indexed_drive_roots: vec![],
            index_size_bytes: 0,
            current_drive_root: None,
            current_scan_path: None,
            drive_scan_errors: vec![],
            is_index_valid: false,
            scanned_drives_count: 0,
            total_drives_count: 0,
        },
        index: None,
        reader: None,
        fields: None,
        cancel_flag: Arc::new(AtomicBool::new(false)),
        indexed_scan_settings: None,
        base_dir: None,
    }))
});

pub(super) fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}
