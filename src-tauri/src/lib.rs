// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

mod app_dirs;
mod app_updater;
mod archive;
mod background_sources;
#[cfg(any(test, all(feature = "cef", target_os = "linux")))]
mod cef_launch;
mod clipboard_source;
mod clipboard_watcher;
mod copy_move_job;
mod default_file_manager;
mod delete_job;
#[cfg_attr(not(windows), allow(dead_code))]
mod device_removal;
mod dir_reader;
mod dir_size;
mod dir_watcher;
mod disk_space;
mod elevated_process;
mod elevated_transfer;
mod extensions;
mod file_dialog;
mod file_operations;
mod file_unlock;
mod global_search;
#[cfg(windows)]
mod guarded_path;
mod image_thumbnails;
mod input_simulation;
mod interrupted_transfers;
mod keep_awake;
mod lan_share;
mod link_operations;
mod main_window;
mod main_window_state;
mod media_details;
mod open_folder;
mod open_with;
mod permanent_delete;
mod process_runner;
mod raw_image_preview;
mod recycle_bin;
#[cfg(windows)]
mod shell_threads;
#[cfg(windows)]
mod shell_thumbnail;
mod startup_reveal;
mod startup_storage_bootstrap;
mod system_clipboard;
mod system_icons;
mod system_tray;
mod terminal;
mod transfer_queue;
#[cfg(windows)]
mod url_drop;
mod user_storage_files_config;
pub mod utils;
#[cfg(windows)]
mod virtual_files;
mod web_mark;
mod webview_compositing;
mod windows_installation;
#[cfg(windows)]
mod windows_print_view_webview;

#[cfg(all(feature = "cef", target_os = "linux"))]
use std::os::unix::fs::MetadataExt;

use serde::Serialize;
use tauri::{Emitter, Manager};

const SIGMA_AUTOSTART_CLI_FLAG: &str = "--sigma-autostart";
const AUXILIARY_WINDOW_RELEASE_EVENT: &str = "auxiliary-window:release";
const PRINT_VIEW_NATIVE_CLOSE_REQUESTED_EVENT: &str = "print-view:native-close-requested";

fn handle_auxiliary_window_close_requested(window: &tauri::Window, api: &tauri::CloseRequestApi) {
    let label = window.label();

    if label != "print-view" && label != "quick-view" {
        return;
    }

    api.prevent_close();

    if label == "print-view" {
        let _ = window.emit_to("print-view", PRINT_VIEW_NATIVE_CLOSE_REQUESTED_EVENT, ());
    }

    if window.is_fullscreen().unwrap_or(false) {
        let _ = window.set_fullscreen(false);
    }

    let _ = window.hide();
    let _ = window.emit_to(
        "main",
        AUXILIARY_WINDOW_RELEASE_EVENT,
        serde_json::json!({ "label": label }),
    );
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LaunchContext {
    args: Vec<String>,
    cwd: Option<String>,
    executable_dir: Option<String>,
    had_absorbed_shell_paths: bool,
    had_delegated_shell_paths: bool,
}

#[cfg(windows)]
fn is_shell_namespace_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    path.starts_with("::{") || lower.starts_with("shell:")
}

#[cfg(windows)]
fn is_sfm_absorbed_shell_path(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "::{20d04fe0-3aea-1069-a2d8-08002b30309d}"
            | "shell:mycomputerfolder"
            | "shell:::{20d04fe0-3aea-1069-a2d8-08002b30309d}"
    )
}

#[cfg(windows)]
fn open_in_native_explorer(path: &str) {
    let _ = std::process::Command::new("explorer.exe").arg(path).spawn();
}

#[cfg(windows)]
struct ShellFilterResult {
    filtered_args: Vec<String>,
    had_absorbed_paths: bool,
    delegated_paths: Vec<String>,
}

#[cfg(windows)]
impl ShellFilterResult {
    fn had_delegated_paths(&self) -> bool {
        !self.delegated_paths.is_empty()
    }
}

#[cfg(windows)]
fn filter_shell_namespace_args(args: Vec<String>) -> ShellFilterResult {
    let mut filtered = Vec::with_capacity(args.len());
    let mut had_absorbed_paths = false;
    let mut delegated_paths = Vec::new();

    for (index, arg) in args.into_iter().enumerate() {
        if index == 0 {
            filtered.push(arg);
            continue;
        }

        if is_shell_namespace_path(&arg) {
            if is_sfm_absorbed_shell_path(&arg) {
                had_absorbed_paths = true;
            } else {
                delegated_paths.push(arg);
            }
            continue;
        }

        filtered.push(arg);
    }

    ShellFilterResult {
        filtered_args: filtered,
        had_absorbed_paths,
        delegated_paths,
    }
}

#[cfg(windows)]
fn delegate_shell_namespace_paths(paths: &[String]) {
    for path in paths {
        open_in_native_explorer(path);
    }
}

fn is_file_dialog_window(label: &str) -> bool {
    #[cfg(windows)]
    {
        file_dialog::is_file_dialog_window(label)
    }

    #[cfg(not(windows))]
    {
        let _ = label;
        false
    }
}

fn launched_from_autostart(args: &[String]) -> bool {
    args.iter().any(|arg| arg == SIGMA_AUTOSTART_CLI_FLAG)
}

#[cfg(windows)]
fn launched_for_file_dialog(args: &[String]) -> bool {
    args.iter().any(|arg| arg == file_dialog::LAUNCH_FLAG)
}

fn build_launch_context(
    args: Vec<String>,
    cwd: Option<String>,
    had_absorbed_shell_paths: bool,
    had_delegated_shell_paths: bool,
) -> LaunchContext {
    let executable_dir = std::env::current_exe().ok().and_then(|path| {
        path.parent()
            .map(|parent| parent.to_string_lossy().into_owned())
    });

    let resolved_cwd = cwd.or_else(|| {
        std::env::current_dir()
            .ok()
            .map(|path| path.to_string_lossy().into_owned())
    });

    LaunchContext {
        args,
        cwd: resolved_cwd,
        executable_dir,
        had_absorbed_shell_paths,
        had_delegated_shell_paths,
    }
}

#[tauri::command]
fn configure_webview_hide_pdf_more_settings(window: tauri::WebviewWindow) {
    #[cfg(windows)]
    {
        match window.label() {
            "print-view" | "quick-view" => {
                windows_print_view_webview::hide_pdf_more_settings_toolbar(&window);
            }
            _ => {}
        }
    }

    #[cfg(not(windows))]
    {
        let _ = window;
    }
}

/// Paths a later launch asked to open while SFM was running without its main window (started
/// for a file dialog). The main window opens them once it has loaded.
#[cfg(windows)]
static MAIN_WINDOW_LAUNCH_CONTEXT: std::sync::Mutex<Option<LaunchContext>> =
    std::sync::Mutex::new(None);

#[tauri::command]
fn get_launch_context() -> LaunchContext {
    #[cfg(windows)]
    {
        let deferred_launch_context = MAIN_WINDOW_LAUNCH_CONTEXT
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some(launch_context) = deferred_launch_context {
            return launch_context;
        }
        let raw_args: Vec<String> = std::env::args()
            .filter(|arg| arg != file_dialog::LAUNCH_FLAG)
            .collect();
        let filter_result = filter_shell_namespace_args(raw_args);
        let had_delegated_shell_paths = filter_result.had_delegated_paths();
        build_launch_context(
            filter_result.filtered_args,
            None,
            filter_result.had_absorbed_paths,
            had_delegated_shell_paths,
        )
    }
    #[cfg(not(windows))]
    {
        build_launch_context(std::env::args().collect(), None, false, false)
    }
}

/// The main window may not be there yet: it is created on demand after a start for a file dialog.
fn send_to_main_window(app: &tauri::AppHandle, launch_context: LaunchContext) {
    #[cfg(windows)]
    if app.get_webview_window(main_window::LABEL).is_none() {
        *MAIN_WINDOW_LAUNCH_CONTEXT
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(launch_context);
        return;
    }
    let _ = app.emit("app-launch-args", launch_context);
}

pub(crate) fn open_path_in_main_window(app: &tauri::AppHandle, path: String) {
    let executable = std::env::current_exe()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    send_to_main_window(
        app,
        build_launch_context(vec![executable, path], None, false, false),
    );
    system_tray::focus_main_window(app);
}

fn handle_second_instance(app: &tauri::AppHandle, argv: Vec<String>, cwd: String) {
    #[cfg(windows)]
    {
        // The dialog DLL started a second copy while this one was still opening its pipe.
        if launched_for_file_dialog(&argv) {
            return;
        }

        let filter_result = filter_shell_namespace_args(argv);
        delegate_shell_namespace_paths(&filter_result.delegated_paths);
        let has_filesystem_paths = filter_result.filtered_args.len() > 1;
        let should_focus = has_filesystem_paths
            || filter_result.had_absorbed_paths
            || !filter_result.had_delegated_paths();

        if has_filesystem_paths {
            let had_delegated_shell_paths = filter_result.had_delegated_paths();
            let launch_context = build_launch_context(
                filter_result.filtered_args,
                Some(cwd),
                filter_result.had_absorbed_paths,
                had_delegated_shell_paths,
            );
            send_to_main_window(app, launch_context);
        }

        if should_focus {
            system_tray::focus_main_window(app);
        }
    }

    #[cfg(not(windows))]
    {
        system_tray::focus_main_window(app);
        let launch_context = build_launch_context(argv, Some(cwd), false, false);
        let _ = app.emit("app-launch-args", launch_context);
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
#[cfg_attr(
    all(feature = "cef", target_os = "linux"),
    tauri_runtime_cef::cef_entry_point
)]
pub fn run() {
    #[cfg(windows)]
    if let Some(exit_code) = file_unlock::run_helper_if_requested()
        .or_else(elevated_transfer::run_helper_if_requested)
    {
        std::process::exit(exit_code);
    }

    #[cfg(all(feature = "cef", target_os = "linux"))]
    if let Err(message) = check_cef_display() {
        eprintln!("{message}");
        std::process::exit(1);
    }

    app_dirs::prepare_isolated_environment();
    let mut context = tauri::generate_context!();
    app_dirs::apply_portable_mode(&mut context);
    #[cfg(windows)]
    if launched_for_file_dialog(&std::env::args().collect::<Vec<_>>()) {
        main_window::defer_creation(&mut context);
    }

    let mut window_state_plugin = tauri_plugin_window_state::Builder::default()
        .with_state_flags(main_window_state::state_flags())
        .with_filter(|label| !is_file_dialog_window(label))
        .skip_initial_state("main")
        .skip_initial_state(main_window_state::QUICK_VIEW_WINDOW_LABEL);
    if let Some(window_state_file) = app_dirs::window_state_file_override() {
        window_state_plugin = window_state_plugin.with_filename(window_state_file);
    }

    let mut builder = tauri::Builder::default()
        .manage(app_updater::Updater::default())
        .manage(startup_storage_bootstrap::StartupStorageBootstrapState::default())
        .manage(startup_reveal::StartupRevealState::default());
    // An isolated e2e instance must not hand its launch over to (or focus) an
    // installed SFM that is already running with the real data.
    if !app_dirs::is_isolated() {
        builder = builder.plugin(tauri_plugin_single_instance::init(handle_second_instance));
    }
    if !app_dirs::is_portable() {
        builder = builder.plugin(
            tauri_plugin_autostart::Builder::new()
                .args([SIGMA_AUTOSTART_CLI_FLAG])
                .build(),
        );
    }

    #[cfg(all(feature = "cef", target_os = "linux"))]
    {
        builder = builder.runtime(build_cef_runtime());
    }

    builder
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(window_state_plugin.build())
        .plugin(main_window_state::quick_view_frame_plugin())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_system_fonts::init())
        .plugin(tauri_plugin_drag::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            app_dirs::get_app_dirs,
            configure_webview_hide_pdf_more_settings,
            get_launch_context,
            startup_storage_bootstrap::get_startup_storage_bootstrap,
            startup_reveal::reveal_main_window_with_splash,
            default_file_manager::default_file_manager_available,
            file_dialog::file_dialog_integration_status,
            file_dialog::set_file_dialog_integration,
            file_dialog::file_dialog_prelaunch,
            file_dialog::file_dialog_get_session,
            file_dialog::file_dialog_show_window,
            file_dialog::file_dialog_answer,
            file_dialog::file_dialog_free_path,
            file_dialog::file_dialog_open_in_main_window,
            default_file_manager::is_default_file_manager,
            default_file_manager::set_default_file_manager,
            app_updater::check_for_updates,
            app_updater::download_release_installer,
            app_updater::open_release_installer,
            app_updater::app_updates_managed_externally,
            webview_compositing::webview_compositing_disabled,
            system_tray::reload_webview,
            system_tray::quit_after_main_window_closed,
            system_tray::quit_now,
            system_tray::keep_running,
            system_tray::update_tray_shortcut,
            dir_reader::list_server_shares,
            dir_reader::read_dir,
            dir_reader::read_dir_with_timeout,
            dir_reader::get_dir_entry_with_timeout,
            dir_reader::get_link_metadata_batch,
            dir_reader::get_outdated_file_details,
            dir_reader::get_dir_item_counts_batch,
            dir_reader::resolve_windows_directory_shortcut,
            dir_reader::get_system_drives,
            dir_reader::get_parent_dir,
            dir_reader::directory_is_accessible,
            dir_reader::existing_transfer_targets,
            dir_reader::path_exists,
            dir_reader::path_is_regular_file,
            dir_reader::path_exists_with_timeout,
            dir_reader::paths_are_directories,
            dir_reader::path_volume_is_case_sensitive,
            dir_reader::path_comparison_volume_roots,
            dir_reader::get_mountable_devices,
            dir_reader::mount_drive,
            dir_reader::disconnect_drive,
            dir_reader::mount_network_share,
            dir_size::get_dir_size,
            dir_size::get_dir_sizes_batch,
            dir_size::get_saved_dir_sizes,
            dir_size::get_dir_size_progress,
            dir_size::get_active_calculations,
            dir_size::invalidate_dir_size_cache,
            dir_size::remap_dir_size_cache,
            dir_size::clear_dir_size_cache,
            dir_size::cancel_dir_size,
            dir_size::pin_dir_sizes,
            dir_size::unpin_dir_sizes,
            file_operations::check_conflicts,
            file_operations::copy_items,
            file_operations::ensure_directory,
            file_operations::move_items,
            file_operations::rename_item,
            file_operations::create_items,
            file_unlock::find_locking_processes,
            file_unlock::end_locking_processes,
            file_unlock::close_locking_handles,
            link_operations::create_links,
            archive::jobs::start_archive_job,
            archive::jobs::cancel_archive_job,
            archive::jobs::check_extract_conflicts,
            archive::jobs::check_extract_entries_conflicts,
            archive::session::unlock_archive,
            archive::session::copy_archive_entries_to_temp,
            archive::encoding::check_archive,
            transfer_queue::configure_transfers,
            transfer_queue::list_copy_move_jobs,
            interrupted_transfers::list_interrupted_transfers,
            interrupted_transfers::discard_interrupted_transfer,
            transfer_queue::set_copy_move_jobs_paused,
            transfer_queue::move_queued_copy_move_job,
            transfer_queue::start_queued_copy_move_job,
            copy_move_job::start_copy_move_job,
            copy_move_job::undo_file_operation,
            copy_move_job::read_rename_targets,
            copy_move_job::rename_items,
            copy_move_job::retry_as_administrator,
            copy_move_job::cancel_copy_move_job,
            delete_job::recycle_bin_unavailable_paths,
            delete_job::start_delete_job,
            delete_job::cancel_delete_job,
            recycle_bin::commands::read_recycle_bin,
            recycle_bin::commands::is_recycle_bin_empty,
            recycle_bin::commands::restore_recycle_bin_items,
            recycle_bin::commands::start_recycle_bin_delete_job,
            global_search::global_search_init,
            global_search::global_search_get_status,
            global_search::global_search_start_scan,
            global_search::global_search_cancel_scan,
            global_search::global_search_query,
            global_search::global_search_query_paths,
            global_search::global_search_watch_folders,
            image_thumbnails::cache_video_thumbnail,
            image_thumbnails::generate_image_thumbnail,
            image_thumbnails::generate_shell_thumbnail,
            image_thumbnails::has_shell_thumbnail_handler,
            image_thumbnails::get_image_dimensions,
            media_details::get_media_details,
            media_details::cancel_media_details,
            image_thumbnails::generate_image_view,
            image_thumbnails::get_cached_video_thumbnail,
            open_with::get_associated_programs,
            open_with::open_with_program,
            open_with::open_picture_with_neighbors,
            open_with::open_with_default,
            open_with::open_native_open_with_dialog,
            open_with::get_shell_context_menu,
            open_with::invoke_shell_context_menu_item,
            open_with::get_modern_context_menu,
            open_with::invoke_modern_context_menu_item,
            open_with::open_native_properties,
            open_with::set_skipped_shell_extensions,
            system_clipboard::set_system_clipboard_files,
            system_clipboard::read_system_clipboard_files,
            system_clipboard::stage_system_clipboard_virtual_files,
            system_clipboard::discard_staged_virtual_files,
            system_clipboard::clear_system_clipboard_files,
            system_clipboard::read_system_clipboard_image_info,
            system_clipboard::save_system_clipboard_image_to_temp,
            system_clipboard::paste_system_clipboard_image,
            system_clipboard::paste_saved_clipboard_image,
            system_clipboard::set_system_clipboard_image_from_png_bytes,
            system_clipboard::set_system_clipboard_image_from_path,
            input_simulation::simulate_paste_shortcut,
            system_clipboard::read_system_clipboard_text,
            system_clipboard::read_system_clipboard_change_token,
            system_clipboard::read_system_clipboard_image_png_bytes,
            clipboard_source::get_clipboard_source_context,
            clipboard_watcher::ensure_system_clipboard_watcher,
            system_icons::get_system_icon,
            terminal::get_available_terminals,
            terminal::get_terminal_icons,
            terminal::open_terminal,
            terminal::open_custom_terminal,
            terminal::validate_custom_terminal_program,
            dir_watcher::watch_directory,
            dir_watcher::unwatch_directory,
            dir_watcher::get_watched_directories,
            extensions::register_extension_install_cancellation,
            extensions::cancel_extension_install_cancellation,
            extensions::clear_extension_install_cancellation,
            extensions::get_extensions_dir,
            extensions::get_extension_path,
            extensions::get_extension_storage_path,
            extensions::download_extension,
            extensions::delete_extension,
            extensions::install_local_extension,
            extensions::read_local_extension_manifest,
            extensions::get_installed_extensions,
            extensions::read_extension_manifest,
            extensions::read_extension_file,
            extensions::read_text_preview,
            extensions::read_file_binary,
            extensions::write_file_binary,
            extensions::import_extension_storage_file,
            extensions::delete_file_binary,
            extensions::is_path_within_directory,
            extensions::extension_path_exists,
            extensions::extension_paths_exist,
            extensions::run_extension_command,
            extensions::download_extension_file,
            extensions::extension_http_request,
            extensions::start_extension_command,
            extensions::cancel_extension_command,
            extensions::cancel_all_extension_commands,
            extensions::rename_part_files_to_ts,
            extensions::get_platform_info,
            extensions::get_extension_binary_path,
            extensions::download_extension_binary,
            extensions::remove_extension_binary,
            extensions::extension_binary_exists,
            extensions::download_and_extract_extension_binary,
            extensions::get_shared_binary_path,
            extensions::download_shared_binary,
            extensions::download_and_extract_shared_binary,
            extensions::remove_shared_binary,
            extensions::shared_binary_exists,
            extensions::get_shared_binaries_base_dir,
            extensions::fetch_github_tags,
            extensions::fetch_url_text,
            extensions::get_remote_file_size,
            background_sources::list_cached_backgrounds,
            background_sources::resolve_background_source_to_cache,
            background_sources::download_custom_background,
            background_sources::download_url_to_path,
            background_sources::copy_files_to_backgrounds,
            lan_share::start_lan_share,
            lan_share::stop_lan_share,
            lan_share::get_local_ip,
        ])
        .setup(setup_handler)
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    let _ = window.hide();
                    api.prevent_close();
                } else if is_file_dialog_window(window.label()) {
                    #[cfg(windows)]
                    file_dialog::handle_close_requested(window, api);
                } else {
                    handle_auxiliary_window_close_requested(window, api);
                }
            }
            if let tauri::WindowEvent::Destroyed = event {
                if window.label() == "main" {
                    tauri::async_runtime::spawn(async { lan_share::stop_lan_share().await.ok() });
                }
            }
        })
        .on_menu_event(system_tray::handle_menu_event)
        .build(context)
        .expect("error while running tauri application")
        .run(|_app, event| {
            if let tauri::RunEvent::Exit = event {
                dir_size::save_measured_sizes();
            }
        });
}

#[cfg(all(feature = "cef", target_os = "linux"))]
fn check_cef_display() -> Result<(), String> {
    match std::env::var_os("DISPLAY") {
        Some(display) if !display.is_empty() => Ok(()),
        _ => Err(
            "Sigma File Manager needs an X11 display (DISPLAY is not set). \
             On a Wayland session, install and start XWayland."
                .to_string(),
        ),
    }
}

#[cfg(all(feature = "cef", target_os = "linux"))]
fn build_cef_runtime() -> tauri_runtime_cef::Cef {
    let plan = cef_launch::ChromiumLaunchPlan::from_environment();
    let sandbox_dropped = chromium_appimage_auto_disables_sandbox(
        std::env::var_os("APPIMAGE").is_some_and(|path| !path.is_empty()),
        chrome_devel_sandbox_is_usable(),
        read_sysctl_u64("/proc/sys/kernel/apparmor_restrict_unprivileged_userns"),
        read_sysctl_u64("/proc/sys/user/max_user_namespaces"),
    );
    let cache_dir = app_dirs::cef_cache_dir_override();
    if !cef_launch::is_chromium_subprocess(&std::env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{}", plan.startup_report(sandbox_dropped));
        match &cache_dir {
            Some(cache_dir) => {
                eprintln!("Chromium log file: {}/cef.log", cache_dir.display());
            }
            None => {
                eprintln!("Chromium log file: cef.log in the Chromium cache directory");
            }
        }
    }

    let mut cef = cef_launch::apply(
        &plan,
        tauri_runtime_cef::Cef::default().sandbox(tauri_runtime_cef::SandboxPolicy::Auto),
    );
    if let Some(cache_dir) = cache_dir {
        cef = cef.root_cache_path(cache_dir);
    }

    // SFM_CDP_PORT opens an unauthenticated DevTools server on localhost.
    // Any local process can attach. Leave the variable unset in normal use.
    match std::env::var("SFM_CDP_PORT").map(|port| port.parse::<u16>()) {
        Ok(Ok(port)) => cef.remote_debugging(tauri_runtime_cef::RemoteDebugging::Port {
            port,
            allowed_origins: Vec::new(),
        }),
        _ => cef,
    }
}

/// Same answer as the runtime's `SandboxPolicy::Auto` for an AppImage: the
/// sandbox is dropped when the image cannot use a setuid helper and the kernel
/// either restricts unprivileged user namespaces or disables them.
#[cfg(any(test, all(feature = "cef", target_os = "linux")))]
fn chromium_appimage_auto_disables_sandbox(
    running_from_appimage: bool,
    external_helper_usable: bool,
    apparmor_restrict_unprivileged_userns: Option<u64>,
    max_user_namespaces: Option<u64>,
) -> bool {
    if !running_from_appimage || external_helper_usable {
        return false;
    }

    apparmor_restrict_unprivileged_userns == Some(1) || max_user_namespaces == Some(0)
}

#[cfg(all(feature = "cef", target_os = "linux"))]
fn read_sysctl_u64(path: &str) -> Option<u64> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

#[cfg(all(feature = "cef", target_os = "linux"))]
fn chrome_devel_sandbox_is_usable() -> bool {
    let Some(path) = std::env::var_os("CHROME_DEVEL_SANDBOX").filter(|path| !path.is_empty())
    else {
        return false;
    };
    let Ok(metadata) = std::fs::metadata(&path) else {
        return false;
    };

    const SETUID: u32 = 0o4000;
    const OTHER_EXECUTE: u32 = 0o0001;
    metadata.uid() == 0 && metadata.mode() & SETUID != 0 && metadata.mode() & OTHER_EXECUTE != 0
}

#[cfg(all(feature = "cef", target_os = "linux"))]
fn warn_if_chromium_appimage_drops_sandbox() {
    let running_from_appimage = std::env::var_os("APPIMAGE").is_some_and(|path| !path.is_empty());
    let drops_sandbox = chromium_appimage_auto_disables_sandbox(
        running_from_appimage,
        chrome_devel_sandbox_is_usable(),
        read_sysctl_u64("/proc/sys/kernel/apparmor_restrict_unprivileged_userns"),
        read_sysctl_u64("/proc/sys/user/max_user_namespaces"),
    );
    if !drops_sandbox {
        return;
    }

    let message = "Chromium sandbox is off for this AppImage. This distro restricts unprivileged \
        user namespaces (for example Ubuntu 24.04), and the image cannot use the setuid \
        chrome-sandbox helper. A compromised renderer process runs with the privileges of the \
        current user.";
    log::warn!("{message}");
    eprintln!("{message}");
}

fn setup_handler(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    if cfg!(debug_assertions) {
        let mut log_plugin = tauri_plugin_log::Builder::default().level(log::LevelFilter::Info);
        if let Some(log_dir) = app_dirs::log_dir_override() {
            log_plugin = log_plugin.targets([
                tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Stdout),
                tauri_plugin_log::Target::new(tauri_plugin_log::TargetKind::Folder {
                    path: log_dir,
                    file_name: None,
                }),
            ]);
        }
        app.handle().plugin(log_plugin.build())?;
    }

    #[cfg(all(feature = "cef", target_os = "linux"))]
    warn_if_chromium_appimage_drops_sandbox();

    #[cfg(all(feature = "cef", target_os = "linux"))]
    system_icons::init_gtk_thread(app.handle().clone())?;

    system_tray::setup_system_tray(app.handle())?;
    startup_storage_bootstrap::migrate_legacy_user_storage_filenames(app.handle());
    startup_storage_bootstrap::recover_user_storage_files(
        app.handle(),
        app.state::<startup_storage_bootstrap::StartupStorageBootstrapState>()
            .inner(),
    );
    // The migration can rewrite the user's real default-file-manager registry
    // integration, which lives outside the app folders, so isolated e2e runs skip it.
    #[cfg(windows)]
    if app_dirs::is_isolated() {
        log::info!("Isolated e2e data folder in use; skipping default file manager migration");
    } else if let Err(error) =
        default_file_manager::migrate_legacy_default_file_manager(app.handle())
    {
        eprintln!("Failed to migrate legacy default file manager integration: {error}");
    }
    std::thread::spawn(archive::session::remove_old_copies);
    match app_dirs::app_data_dir(app.handle()) {
        Ok(app_data_dir) => dir_size::start_saving_measured_sizes(&app_data_dir),
        Err(error) => log::warn!("Folder sizes will not be saved: {error}"),
    }
    #[cfg(windows)]
    file_dialog::setup(app.handle());
    startup_storage_bootstrap::start_preload(
        app.handle().clone(),
        app.state::<startup_storage_bootstrap::StartupStorageBootstrapState>()
            .inner()
            .clone(),
    );

    let raw_args: Vec<String> = std::env::args().collect();

    #[cfg(windows)]
    let should_hide_main_window_on_startup = {
        let filter_result = filter_shell_namespace_args(raw_args.clone());
        delegate_shell_namespace_paths(&filter_result.delegated_paths);
        url_drop::setup(app.handle());
        std::thread::spawn(virtual_files::remove_stale_staging_folders);

        let launched_only_with_delegated_paths = !filter_result.had_absorbed_paths
            && filter_result.had_delegated_paths()
            && filter_result.filtered_args.len() <= 1;

        launched_from_autostart(&raw_args) || launched_only_with_delegated_paths
    };

    #[cfg(not(windows))]
    let should_hide_main_window_on_startup = launched_from_autostart(&raw_args);

    if let Some(main_window) = app.get_webview_window("main") {
        main_window_state::restore_main_window_state(&main_window);

        if !should_hide_main_window_on_startup {
            startup_reveal::reveal_when_page_painted(app.handle());
        }
    }

    #[cfg(feature = "devtools")]
    {
        use tauri::Manager;
        if let Some(window) = app.get_webview_window("main") {
            window.open_devtools();
        }
    }

    Ok(())
}

#[cfg(test)]
mod chromium_sandbox_tests {
    use super::chromium_appimage_auto_disables_sandbox;

    #[test]
    fn ubuntu_24_04_appimage_drops_the_sandbox() {
        assert!(chromium_appimage_auto_disables_sandbox(
            true,
            false,
            Some(1),
            Some(1000),
        ));
    }

    #[test]
    fn an_external_setuid_helper_keeps_the_sandbox() {
        assert!(!chromium_appimage_auto_disables_sandbox(
            true,
            true,
            Some(1),
            Some(0),
        ));
    }

    #[test]
    fn a_non_appimage_keeps_the_sandbox_even_when_namespaces_are_restricted() {
        assert!(!chromium_appimage_auto_disables_sandbox(
            false,
            false,
            Some(1),
            Some(0),
        ));
    }

    #[test]
    fn missing_sysctl_files_keep_the_sandbox() {
        assert!(!chromium_appimage_auto_disables_sandbox(
            true, false, None, None,
        ));
    }

    #[test]
    fn a_zero_namespace_quota_drops_the_sandbox() {
        assert!(chromium_appimage_auto_disables_sandbox(
            true,
            false,
            Some(0),
            Some(0),
        ));
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::filter_shell_namespace_args;

    #[test]
    fn delegated_shell_namespace_paths_are_removed_from_launch_args() {
        let result = filter_shell_namespace_args(vec![
            "sigma-file-manager.exe".to_string(),
            "shell:downloads".to_string(),
            "C:\\Users\\aleks\\Documents".to_string(),
        ]);

        assert_eq!(
            result.filtered_args,
            vec![
                "sigma-file-manager.exe".to_string(),
                "C:\\Users\\aleks\\Documents".to_string(),
            ]
        );
        assert_eq!(result.delegated_paths, vec!["shell:downloads".to_string()]);
        assert!(!result.had_absorbed_paths);
        assert!(result.had_delegated_paths());
    }

    #[test]
    fn absorbed_shell_namespace_paths_are_tracked_without_delegation() {
        let result = filter_shell_namespace_args(vec![
            "sigma-file-manager.exe".to_string(),
            "shell:MyComputerFolder".to_string(),
        ]);

        assert_eq!(
            result.filtered_args,
            vec!["sigma-file-manager.exe".to_string()]
        );
        assert!(result.delegated_paths.is_empty());
        assert!(result.had_absorbed_paths);
        assert!(!result.had_delegated_paths());
    }
}
