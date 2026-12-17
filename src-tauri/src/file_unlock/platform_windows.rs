// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use rayon::prelude::*;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{
    DuplicateHandle, ERROR_ACCESS_DENIED, DUPLICATE_CLOSE_SOURCE, DUPLICATE_SAME_ACCESS, HANDLE,
};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, GetFileType, GetFinalPathNameByHandleW, FILE_FLAGS_AND_ATTRIBUTES,
    FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OPEN_REPARSE_POINT, FILE_NAME_NORMALIZED,
    FILE_NAME_OPENED, FILE_READ_ATTRIBUTES, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    FILE_TYPE_DISK, GETFINALPATHNAMEBYHANDLE_FLAGS, OPEN_EXISTING, VOLUME_NAME_NT,
};
use windows::Win32::System::Memory::{
    VirtualQueryEx, MEMORY_BASIC_INFORMATION, MEM_IMAGE, MEM_MAPPED,
};
use windows::Win32::System::ProcessStatus::K32GetMappedFileNameW;
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, TerminateProcess, WaitForSingleObject,
    PROCESS_ACCESS_RIGHTS, PROCESS_DUP_HANDLE, PROCESS_QUERY_INFORMATION, PROCESS_SYNCHRONIZE,
    PROCESS_TERMINATE, PROCESS_VM_READ,
};

use super::paths::{nt_path_to_display, NtTarget};
use super::types::{LockKind, RawMatch, RawScan};

const SYSTEM_EXTENDED_HANDLE_INFORMATION: u32 = 64;
const FILE_PROCESS_IDS_USING_FILE_INFORMATION: u32 = 47;
const STATUS_INFO_LENGTH_MISMATCH: i32 = 0xC000_0004_u32 as i32;
const STATUS_BUFFER_OVERFLOW: i32 = 0x8000_0005_u32 as i32;
const MAX_HANDLE_SNAPSHOT_BYTES: usize = 1024 * 1024 * 1024;
const MAX_FOLDER_ENTRIES_TO_QUERY: usize = 60_000;
const FOLDER_QUERY_BUDGET: Duration = Duration::from_millis(2500);
const NAME_QUERY_WORKERS: usize = 4;
const MAX_NAME_QUERY_WORKERS: usize = 24;
const NAME_QUERY_STALL_TIMEOUT: Duration = Duration::from_millis(400);
const TERMINATE_WAIT_MS: u32 = 5000;

#[repr(C)]
struct IoStatusBlock {
    status: usize,
    information: usize,
}

#[link(name = "ntdll", kind = "raw-dylib")]
extern "system" {
    fn NtQuerySystemInformation(
        system_information_class: u32,
        system_information: *mut c_void,
        system_information_length: u32,
        return_length: *mut u32,
    ) -> i32;

    fn NtQueryInformationFile(
        file_handle: HANDLE,
        io_status_block: *mut IoStatusBlock,
        file_information: *mut c_void,
        length: u32,
        file_information_class: u32,
    ) -> i32;
}

#[repr(C)]
struct SystemHandleTableEntryInfoEx {
    object: *mut c_void,
    unique_process_id: usize,
    handle_value: usize,
    granted_access: u32,
    creator_back_trace_index: u16,
    object_type_index: u16,
    handle_attributes: u32,
    reserved: u32,
}

#[derive(Clone, Copy)]
struct HandleEntry {
    pid: u32,
    handle_value: usize,
}

struct Target {
    display: String,
    nt: Option<NtTarget>,
    is_directory: bool,
}

fn handle_of(owned: &OwnedHandle) -> HANDLE {
    HANDLE(owned.as_raw_handle())
}

fn open_for_attribute_query(path: &Path, follow_reparse_points: bool) -> Option<OwnedHandle> {
    let wide = crate::utils::windows_api_path(path);
    let mut flags: FILE_FLAGS_AND_ATTRIBUTES = FILE_FLAG_BACKUP_SEMANTICS;

    if !follow_reparse_points {
        flags |= FILE_FLAG_OPEN_REPARSE_POINT;
    }

    let handle = unsafe {
        CreateFileW(
            PCWSTR(wide.as_ptr()),
            FILE_READ_ATTRIBUTES.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            flags,
            None,
        )
    }
    .ok()?;

    Some(unsafe { OwnedHandle::from_raw_handle(handle.0) })
}

fn final_path_with_flags(handle: HANDLE, flags: GETFINALPATHNAMEBYHANDLE_FLAGS) -> Option<String> {
    let mut buffer = vec![0u16; 512];

    loop {
        let length = unsafe { GetFinalPathNameByHandleW(handle, &mut buffer, flags) } as usize;

        if length == 0 {
            return None;
        }

        if length < buffer.len() {
            return Some(String::from_utf16_lossy(&buffer[..length]));
        }

        if length > 32_768 {
            return None;
        }

        buffer.resize(length + 1, 0);
    }
}

fn final_nt_path(handle: HANDLE) -> Option<String> {
    let normalized = GETFINALPATHNAMEBYHANDLE_FLAGS(FILE_NAME_NORMALIZED.0 | VOLUME_NAME_NT.0);
    let opened = GETFINALPATHNAMEBYHANDLE_FLAGS(FILE_NAME_OPENED.0 | VOLUME_NAME_NT.0);

    final_path_with_flags(handle, normalized).or_else(|| final_path_with_flags(handle, opened))
}

fn disk_file_nt_path(handle: HANDLE) -> Option<String> {
    if unsafe { GetFileType(handle) } != FILE_TYPE_DISK {
        return None;
    }

    final_nt_path(handle)
}

fn process_ids_using_file(handle: HANDLE) -> Option<Vec<u32>> {
    let mut buffer = vec![0usize; 64];

    loop {
        let mut io_status = IoStatusBlock {
            status: 0,
            information: 0,
        };
        let byte_length = (buffer.len() * std::mem::size_of::<usize>()) as u32;
        let status = unsafe {
            NtQueryInformationFile(
                handle,
                &mut io_status,
                buffer.as_mut_ptr().cast(),
                byte_length,
                FILE_PROCESS_IDS_USING_FILE_INFORMATION,
            )
        };

        if status == STATUS_INFO_LENGTH_MISMATCH || status == STATUS_BUFFER_OVERFLOW {
            if buffer.len() >= 1 << 20 {
                return None;
            }

            buffer.resize(buffer.len() * 4, 0);
            continue;
        }

        if status < 0 {
            return None;
        }

        let count = (buffer[0] & 0xFFFF_FFFF).min(buffer.len() - 1);
        return Some(
            buffer[1..=count]
                .iter()
                .map(|process_id| *process_id as u32)
                .collect(),
        );
    }
}

struct HandleSnapshot {
    file_handles: Vec<HandleEntry>,
}

impl HandleSnapshot {
    fn take() -> Option<Self> {
        let probe_path = std::env::current_exe().ok()?;
        let probe = open_for_attribute_query(&probe_path, true)?;
        let probe_value = probe.as_raw_handle() as usize;
        let current_pid = std::process::id() as usize;
        let mut buffer: Vec<u64> = vec![0; 1024 * 1024];

        loop {
            let byte_length = buffer.len() * std::mem::size_of::<u64>();
            let mut return_length = 0u32;
            let status = unsafe {
                NtQuerySystemInformation(
                    SYSTEM_EXTENDED_HANDLE_INFORMATION,
                    buffer.as_mut_ptr().cast(),
                    byte_length as u32,
                    &mut return_length,
                )
            };

            if status == STATUS_INFO_LENGTH_MISMATCH {
                let wanted = (return_length as usize).max(byte_length * 2) + 1024 * 1024;

                if wanted > MAX_HANDLE_SNAPSHOT_BYTES {
                    return None;
                }

                buffer.resize(wanted / std::mem::size_of::<u64>() + 1, 0);
                continue;
            }

            if status < 0 {
                return None;
            }

            break;
        }

        let header = buffer.as_ptr().cast::<usize>();
        let handle_count = unsafe { *header };
        let entries_offset = 2 * std::mem::size_of::<usize>();
        let available = (buffer.len() * std::mem::size_of::<u64>() - entries_offset)
            / std::mem::size_of::<SystemHandleTableEntryInfoEx>();
        let entries = unsafe {
            std::slice::from_raw_parts(
                buffer
                    .as_ptr()
                    .cast::<u8>()
                    .add(entries_offset)
                    .cast::<SystemHandleTableEntryInfoEx>(),
                handle_count.min(available),
            )
        };

        let file_type_index = entries
            .iter()
            .find(|entry| {
                entry.unique_process_id == current_pid && entry.handle_value == probe_value
            })?
            .object_type_index;
        drop(probe);

        let file_handles = entries
            .iter()
            .filter(|entry| entry.object_type_index == file_type_index)
            .map(|entry| HandleEntry {
                pid: entry.unique_process_id as u32,
                handle_value: entry.handle_value,
            })
            .collect();

        Some(Self { file_handles })
    }

    fn by_process(&self) -> HashMap<u32, Vec<usize>> {
        let mut grouped: HashMap<u32, Vec<usize>> = HashMap::new();

        for entry in &self.file_handles {
            grouped
                .entry(entry.pid)
                .or_default()
                .push(entry.handle_value);
        }

        grouped
    }
}

struct NameQueryState {
    handles: Vec<Mutex<Option<OwnedHandle>>>,
    results: Vec<OnceLock<Option<String>>>,
    next_index: AtomicUsize,
    completed: AtomicUsize,
}

fn run_name_query_worker(state: Arc<NameQueryState>, finished: mpsc::Sender<()>) {
    loop {
        let index = state.next_index.fetch_add(1, Ordering::SeqCst);

        if index >= state.handles.len() {
            break;
        }

        let handle = state.handles[index]
            .lock()
            .ok()
            .and_then(|mut slot| slot.take());
        let name = handle.as_ref().and_then(|owned| disk_file_nt_path(handle_of(owned)));
        drop(handle);
        let _ = state.results[index].set(name);
        state.completed.fetch_add(1, Ordering::SeqCst);
    }

    let _ = finished.send(());
}

/// Name queries on a synchronous pipe or device handle can block until that
/// handle's pending I/O completes, which may be never. Each query runs on a
/// worker thread, and a worker that stops making progress is abandoned in favor
/// of a fresh one, so a single stuck handle costs a short delay instead of
/// hanging the whole scan.
fn query_handle_names(handles: Vec<OwnedHandle>) -> Vec<Option<String>> {
    let total = handles.len();

    if total == 0 {
        return Vec::new();
    }

    let state = Arc::new(NameQueryState {
        handles: handles.into_iter().map(|handle| Mutex::new(Some(handle))).collect(),
        results: (0..total).map(|_| OnceLock::new()).collect(),
        next_index: AtomicUsize::new(0),
        completed: AtomicUsize::new(0),
    });
    let (finished_sender, finished_receiver) = mpsc::channel();
    let mut spawned_workers = 0usize;

    let spawn_worker = |spawned_workers: &mut usize| {
        let worker_state = Arc::clone(&state);
        let worker_finished = finished_sender.clone();
        let spawned = std::thread::Builder::new()
            .name("file-unlock-names".to_string())
            .spawn(move || run_name_query_worker(worker_state, worker_finished));

        if spawned.is_ok() {
            *spawned_workers += 1;
        }
    };

    for _ in 0..NAME_QUERY_WORKERS.min(total) {
        spawn_worker(&mut spawned_workers);
    }

    let mut last_completed = 0usize;
    let mut last_progress = Instant::now();

    while state.completed.load(Ordering::SeqCst) < total && spawned_workers > 0 {
        let _ = finished_receiver.recv_timeout(Duration::from_millis(25));
        let completed = state.completed.load(Ordering::SeqCst);

        if completed != last_completed {
            last_completed = completed;
            last_progress = Instant::now();
            continue;
        }

        if last_progress.elapsed() < NAME_QUERY_STALL_TIMEOUT {
            continue;
        }

        if state.next_index.load(Ordering::SeqCst) >= total
            || spawned_workers >= MAX_NAME_QUERY_WORKERS
        {
            log::warn!("[file-unlock] gave up on {} stuck handle name queries", total - completed);
            break;
        }

        spawn_worker(&mut spawned_workers);
        last_progress = Instant::now();
    }

    state
        .results
        .iter()
        .map(|result| result.get().cloned().flatten())
        .collect()
}

fn open_process(pid: u32, access: PROCESS_ACCESS_RIGHTS) -> Option<OwnedHandle> {
    let handle = unsafe { OpenProcess(access, false, pid) }.ok()?;
    Some(unsafe { OwnedHandle::from_raw_handle(handle.0) })
}

fn duplicate_from_process(process: &OwnedHandle, handle_value: usize) -> Option<OwnedHandle> {
    let mut duplicated = HANDLE::default();
    let result = unsafe {
        DuplicateHandle(
            handle_of(process),
            HANDLE(handle_value as *mut c_void),
            GetCurrentProcess(),
            &mut duplicated,
            0,
            false,
            DUPLICATE_SAME_ACCESS,
        )
    };

    result
        .ok()
        .map(|_| unsafe { OwnedHandle::from_raw_handle(duplicated.0) })
}

fn close_handle_in_process(process: &OwnedHandle, handle_value: usize) -> bool {
    unsafe {
        DuplicateHandle(
            handle_of(process),
            HANDLE(handle_value as *mut c_void),
            HANDLE::default(),
            std::ptr::null_mut(),
            0,
            false,
            DUPLICATE_CLOSE_SOURCE,
        )
    }
    .is_ok()
}

fn mapped_file_nt_paths(pid: u32) -> Option<HashSet<String>> {
    let process = open_process(pid, PROCESS_QUERY_INFORMATION | PROCESS_VM_READ)?;
    let process_handle = handle_of(&process);
    let mut paths = HashSet::new();
    let mut address = 0usize;
    let mut last_allocation_base = usize::MAX;
    let mut name_buffer = vec![0u16; 1024];

    loop {
        let mut info = MEMORY_BASIC_INFORMATION::default();
        let written = unsafe {
            VirtualQueryEx(
                process_handle,
                Some(address as *const c_void),
                &mut info,
                std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
            )
        };

        if written == 0 {
            break;
        }

        let allocation_base = info.AllocationBase as usize;

        if (info.Type == MEM_IMAGE || info.Type == MEM_MAPPED)
            && allocation_base != last_allocation_base
        {
            last_allocation_base = allocation_base;
            let length = unsafe {
                K32GetMappedFileNameW(process_handle, info.BaseAddress, &mut name_buffer)
            } as usize;

            if length > 0 && length < name_buffer.len() {
                paths.insert(String::from_utf16_lossy(&name_buffer[..length]));
            }
        }

        let Some(next_address) = (info.BaseAddress as usize).checked_add(info.RegionSize) else {
            break;
        };

        if next_address <= address {
            break;
        }

        address = next_address;
    }

    Some(paths)
}

fn resolve_targets(paths: &[String]) -> Vec<Target> {
    paths
        .iter()
        .map(|path| {
            let path_buf = PathBuf::from(path);
            let is_directory = path_buf.is_dir();
            let nt = open_for_attribute_query(&path_buf, true)
                .and_then(|handle| final_nt_path(handle_of(&handle)))
                .map(|nt_path| NtTarget::new(&nt_path, is_directory));

            Target {
                display: path.clone(),
                nt,
                is_directory,
            }
        })
        .collect()
}

fn match_nt_path(targets: &[Target], nt_path: &str) -> Option<String> {
    targets.iter().find_map(|target| {
        target
            .nt
            .as_ref()
            .and_then(|nt| nt_path_to_display(nt, &target.display, nt_path))
    })
}

struct FolderQuery {
    matches: Vec<RawMatch>,
    is_complete: bool,
}

fn query_folder_contents(folder: &Path, deadline: Instant) -> FolderQuery {
    let mut entries = Vec::new();
    let mut is_complete = true;

    for entry in walkdir::WalkDir::new(folder).min_depth(1).follow_links(false) {
        if entries.len() >= MAX_FOLDER_ENTRIES_TO_QUERY || Instant::now() >= deadline {
            is_complete = false;
            break;
        }

        match entry {
            Ok(entry) => entries.push(entry.into_path()),
            Err(_) => is_complete = false,
        }
    }

    let results: Vec<Option<Vec<RawMatch>>> = entries
        .par_iter()
        .map(|entry_path| {
            if Instant::now() >= deadline {
                return None;
            }

            let Some(handle) = open_for_attribute_query(entry_path, false) else {
                return Some(Vec::new());
            };
            let process_ids = process_ids_using_file(handle_of(&handle))?;
            let display = entry_path.to_string_lossy().into_owned();

            Some(
                process_ids
                    .into_iter()
                    .map(|pid| RawMatch {
                        pid,
                        path: display.clone(),
                        kind: LockKind::InUse,
                    })
                    .collect(),
            )
        })
        .collect();

    let mut matches = Vec::new();

    for result in results {
        match result {
            Some(found) => matches.extend(found),
            None => is_complete = false,
        }
    }

    FolderQuery {
        matches,
        is_complete,
    }
}

struct ProcessInspection {
    matches: Vec<RawMatch>,
    handles_accessible: bool,
}

fn inspect_processes(
    targets: &[Target],
    pids: &HashSet<u32>,
    handles_by_process: &HashMap<u32, Vec<usize>>,
) -> HashMap<u32, ProcessInspection> {
    let mut owners: Vec<u32> = Vec::new();
    let mut duplicates: Vec<OwnedHandle> = Vec::new();
    let mut inspections: HashMap<u32, ProcessInspection> = HashMap::new();

    for pid in pids {
        let pid = *pid;
        let mut inspection = ProcessInspection {
            matches: Vec::new(),
            handles_accessible: false,
        };

        if pid > 4 {
            if let Some(process) = open_process(pid, PROCESS_DUP_HANDLE) {
                inspection.handles_accessible = true;

                for handle_value in handles_by_process.get(&pid).into_iter().flatten() {
                    if let Some(handle) = duplicate_from_process(&process, *handle_value) {
                        owners.push(pid);
                        duplicates.push(handle);
                    }
                }
            }
        }

        inspections.insert(pid, inspection);
    }

    let names = query_handle_names(duplicates);

    for (pid, name) in owners.into_iter().zip(names) {
        let Some(display) = name.and_then(|nt_path| match_nt_path(targets, &nt_path)) else {
            continue;
        };

        if let Some(inspection) = inspections.get_mut(&pid) {
            inspection.matches.push(RawMatch {
                pid,
                path: display,
                kind: LockKind::Handle,
            });
        }
    }

    let mapped: Vec<(u32, Vec<String>)> = pids
        .par_iter()
        .filter(|pid| **pid > 4)
        .filter_map(|pid| {
            let paths = mapped_file_nt_paths(*pid)?;
            let displays = paths
                .iter()
                .filter_map(|nt_path| match_nt_path(targets, nt_path))
                .collect::<Vec<_>>();
            Some((*pid, displays))
        })
        .collect();

    for (pid, displays) in mapped {
        if let Some(inspection) = inspections.get_mut(&pid) {
            inspection
                .matches
                .extend(displays.into_iter().map(|path| RawMatch {
                    pid,
                    path,
                    kind: LockKind::Mapped,
                }));
        }
    }

    inspections
}

pub fn scan(paths: &[String]) -> RawScan {
    let targets = resolve_targets(paths);
    let deadline = Instant::now() + FOLDER_QUERY_BUDGET;
    let mut matches = Vec::new();
    let mut needs_full_inspection = false;
    let mut candidates: HashSet<u32> = HashSet::new();

    for target in &targets {
        let process_ids = open_for_attribute_query(Path::new(&target.display), true)
            .and_then(|handle| process_ids_using_file(handle_of(&handle)));

        match process_ids {
            Some(process_ids) => {
                for pid in process_ids {
                    candidates.insert(pid);
                    matches.push(RawMatch {
                        pid,
                        path: target.display.clone(),
                        kind: LockKind::InUse,
                    });
                }
            }
            None => needs_full_inspection = true,
        }

        if target.is_directory {
            let folder = query_folder_contents(Path::new(&target.display), deadline);
            needs_full_inspection |= !folder.is_complete;

            for found in folder.matches {
                candidates.insert(found.pid);
                matches.push(found);
            }
        }
    }

    let snapshot = HandleSnapshot::take();
    let handles_by_process = snapshot
        .as_ref()
        .map(HandleSnapshot::by_process)
        .unwrap_or_default();
    let mut pids_to_inspect = candidates.clone();

    if needs_full_inspection {
        pids_to_inspect.extend(handles_by_process.keys().copied());
    }

    let inspections = inspect_processes(&targets, &pids_to_inspect, &handles_by_process);
    let mut is_complete = snapshot.is_some() || !needs_full_inspection;
    let is_elevated = is_elevated();

    for (pid, inspection) in inspections {
        if needs_full_inspection
            && !is_elevated
            && !inspection.handles_accessible
            && !candidates.contains(&pid)
        {
            is_complete = false;
        }

        matches.extend(inspection.matches);
    }

    RawScan {
        matches,
        is_complete,
    }
}

pub fn handles_can_be_closed(pid: u32) -> bool {
    pid > 4 && open_process(pid, PROCESS_DUP_HANDLE).is_some()
}

pub fn can_terminate(pid: u32) -> bool {
    pid > 4 && open_process(pid, PROCESS_TERMINATE).is_some()
}

pub enum CloseHandlesError {
    AccessDenied,
    Failed(String),
}

pub fn close_matching_handles(pid: u32, paths: &[String]) -> Result<usize, CloseHandlesError> {
    let targets = resolve_targets(paths);
    let process = open_process(pid, PROCESS_DUP_HANDLE).ok_or_else(|| {
        let last_error = windows::core::Error::from_win32();

        if last_error.code() == ERROR_ACCESS_DENIED.to_hresult() {
            CloseHandlesError::AccessDenied
        } else {
            CloseHandlesError::Failed(last_error.message())
        }
    })?;
    let snapshot = HandleSnapshot::take()
        .ok_or_else(|| CloseHandlesError::Failed("Could not list open handles".to_string()))?;
    let handle_values: Vec<usize> = snapshot
        .file_handles
        .iter()
        .filter(|entry| entry.pid == pid)
        .map(|entry| entry.handle_value)
        .collect();
    let mut kept_values = Vec::new();
    let mut duplicates = Vec::new();

    for handle_value in handle_values {
        if let Some(duplicate) = duplicate_from_process(&process, handle_value) {
            kept_values.push(handle_value);
            duplicates.push(duplicate);
        }
    }

    let names = query_handle_names(duplicates);
    let mut closed = 0usize;

    for (handle_value, name) in kept_values.into_iter().zip(names) {
        let matches_target = name
            .map(|nt_path| match_nt_path(&targets, &nt_path).is_some())
            .unwrap_or(false);

        if matches_target && close_handle_in_process(&process, handle_value) {
            closed += 1;
        }
    }

    Ok(closed)
}

pub enum TerminateError {
    AccessDenied,
    Failed(String),
}

pub fn terminate(pid: u32) -> Result<(), TerminateError> {
    let process = open_process(pid, PROCESS_TERMINATE | PROCESS_SYNCHRONIZE).ok_or_else(|| {
        let last_error = windows::core::Error::from_win32();

        if last_error.code() == ERROR_ACCESS_DENIED.to_hresult() {
            TerminateError::AccessDenied
        } else {
            TerminateError::Failed(last_error.message())
        }
    })?;

    unsafe { TerminateProcess(handle_of(&process), 1) }.map_err(|error| {
        if error.code() == ERROR_ACCESS_DENIED.to_hresult() {
            TerminateError::AccessDenied
        } else {
            TerminateError::Failed(error.message())
        }
    })?;

    unsafe {
        WaitForSingleObject(handle_of(&process), TERMINATE_WAIT_MS);
    }

    Ok(())
}

pub fn is_elevated() -> bool {
    let mut token = HANDLE::default();

    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.is_err() {
        return false;
    }

    let token = unsafe { OwnedHandle::from_raw_handle(token.0) };
    let mut elevation = TOKEN_ELEVATION::default();
    let mut returned = 0u32;
    let queried = unsafe {
        GetTokenInformation(
            handle_of(&token),
            TokenElevation,
            Some((&mut elevation as *mut TOKEN_ELEVATION).cast()),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        )
    };

    queried.is_ok() && elevation.TokenIsElevated != 0
}

pub fn after_process_ended(ended_process_name: &str) {
    if !ended_process_name.eq_ignore_ascii_case("explorer.exe") {
        return;
    }

    let mut system = sysinfo::System::new();
    system.refresh_processes_specifics(
        sysinfo::ProcessesToUpdate::All,
        true,
        sysinfo::ProcessRefreshKind::nothing(),
    );
    let shell_is_running = system
        .processes()
        .values()
        .any(|process| process.name().eq_ignore_ascii_case("explorer.exe"));

    if shell_is_running {
        return;
    }

    let explorer_path = std::env::var_os("SystemRoot")
        .map(|root| PathBuf::from(root).join("explorer.exe"))
        .unwrap_or_else(|| PathBuf::from("explorer.exe"));

    if let Err(error) = std::process::Command::new(explorer_path).spawn() {
        log::warn!("[file-unlock] failed to restart explorer.exe: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Child, Command, Stdio};

    struct ChildGuard(Child);

    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    fn lock_exclusively_in_child_process(path: &Path) -> ChildGuard {
        let script = format!(
            "$file = [System.IO.File]::Open('{}', 'Open', 'ReadWrite', 'None'); Start-Sleep -Seconds 60",
            path.display().to_string().replace('\'', "''")
        );
        let child = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let guard = ChildGuard(child);
        let deadline = Instant::now() + Duration::from_secs(30);

        while std::fs::OpenOptions::new().read(true).open(path).is_ok() {
            assert!(Instant::now() < deadline, "the child process did not lock the file");
            std::thread::sleep(Duration::from_millis(100));
        }

        guard
    }

    #[test]
    fn a_file_locked_by_another_process_is_found_and_released() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("locked by child.txt");
        std::fs::write(&path, b"data").unwrap();
        let child = lock_exclusively_in_child_process(&path);
        let child_pid = child.0.id();
        let path_text = path.to_string_lossy().into_owned();

        let scan = scan(std::slice::from_ref(&path_text));
        let child_kinds: Vec<LockKind> = scan
            .matches
            .iter()
            .filter(|found| found.pid == child_pid)
            .map(|found| found.kind)
            .collect();

        assert!(child_kinds.contains(&LockKind::Handle), "{:?}", scan.matches);
        assert!(std::fs::remove_file(&path).is_err());

        let closed = close_matching_handles(child_pid, std::slice::from_ref(&path_text));

        assert!(matches!(closed, Ok(count) if count >= 1));
        std::fs::remove_file(&path).unwrap();
        drop(child);
    }
}
