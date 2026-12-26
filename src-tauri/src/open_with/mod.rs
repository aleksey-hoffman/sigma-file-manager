// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

mod types;
mod utils;

#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "windows")]
pub(crate) use utils::prepare_shell_path as shell_path;
#[cfg(target_os = "windows")]
pub(crate) use windows::hbitmap_to_rgba;

pub use types::{
    GetAssociatedProgramsResult, GetShellContextMenuResult, NeighborOrder, OpenWithResult,
};

use std::path::Path;
use std::process::Command;
#[cfg(not(windows))]
use utils::canonicalize_path;
#[cfg(windows)]
use utils::{path_for_selection, prepare_shell_path};

/// Shell extensions can take long or show dialogs, so their menu commands must not run on the main
/// thread.
#[cfg(target_os = "windows")]
async fn run_shell_command(
    command: impl FnOnce() -> OpenWithResult + Send + 'static,
) -> OpenWithResult {
    tauri::async_runtime::spawn_blocking(move || {
        windows::COMMAND_THREADS
            .run_command(command)
            .unwrap_or_else(|error| failed_result(error.to_string()))
    })
    .await
    .unwrap_or_else(|error| failed_result(error.to_string()))
}

#[tauri::command(async)]
pub fn get_associated_programs(file_path: String) -> GetAssociatedProgramsResult {
    #[cfg(target_os = "windows")]
    {
        windows::MENU_THREADS
            .run(windows::MENU_TIME_LIMITS.first_attempt, move || {
                windows::get_associated_programs_impl(&file_path)
            })
            .unwrap_or_else(|error| GetAssociatedProgramsResult {
                success: false,
                recommended_programs: vec![],
                other_programs: vec![],
                default_program: None,
                error: Some(error.to_string()),
            })
    }
    #[cfg(target_os = "linux")]
    {
        linux::get_associated_programs_impl(&file_path)
    }
    #[cfg(target_os = "macos")]
    {
        macos::get_associated_programs_impl(&file_path)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    {
        let _ = file_path;
        GetAssociatedProgramsResult {
            success: false,
            recommended_programs: vec![],
            other_programs: vec![],
            default_program: None,
            error: Some(
                "Open With functionality is only supported on Windows, Linux and macOS currently"
                    .to_string(),
            ),
        }
    }
}

fn failed_result(error_message: String) -> OpenWithResult {
    OpenWithResult {
        success: false,
        error: Some(error_message),
    }
}

fn successful_result() -> OpenWithResult {
    OpenWithResult {
        success: true,
        error: None,
    }
}

fn absolute_existing_path(file_path: &str) -> Option<String> {
    #[cfg(windows)]
    {
        if !Path::new(&path_for_selection(file_path)).exists() {
            return None;
        }
        Some(prepare_shell_path(file_path))
    }
    #[cfg(not(windows))]
    {
        let file = Path::new(file_path);
        if !file.exists() {
            return None;
        }
        Some(canonicalize_path(file))
    }
}

fn arguments_for_single_file(arguments: &[String], absolute_file_path: &str) -> Vec<String> {
    let mut file_arg_added = false;
    let mut program_arguments: Vec<String> = arguments
        .iter()
        .map(|argument| {
            if argument.contains("%1") {
                file_arg_added = true;
                argument.replace("%1", absolute_file_path)
            } else {
                argument.clone()
            }
        })
        .collect();

    if !file_arg_added {
        program_arguments.push(absolute_file_path.to_string());
    }

    program_arguments
}

fn spawn_program(
    program_path: &str,
    program_arguments: &[String],
    working_file_path: &str,
) -> OpenWithResult {
    let mut command = Command::new(program_path);
    command.args(program_arguments);

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x00000008;
        command.creation_flags(DETACHED_PROCESS);
    }

    if let Some(parent_directory) = Path::new(working_file_path).parent() {
        if parent_directory.exists() {
            command.current_dir(parent_directory);
        }
    }

    match command.spawn() {
        Ok(_) => successful_result(),
        Err(spawn_error) => failed_result(format!("Failed to start program: {}", spawn_error)),
    }
}

#[tauri::command]
pub fn open_with_program(
    file_paths: Vec<String>,
    program_path: String,
    arguments: Vec<String>,
) -> OpenWithResult {
    if file_paths.is_empty() {
        return failed_result("No paths provided".to_string());
    }

    let mut absolute_file_paths: Vec<String> = Vec::with_capacity(file_paths.len());
    for file_path in &file_paths {
        match absolute_existing_path(file_path) {
            Some(absolute_file_path) => absolute_file_paths.push(absolute_file_path),
            None => return failed_result(format!("File not found: {}", file_path)),
        }
    }

    #[cfg(target_os = "windows")]
    if arguments.is_empty() {
        absolute_file_paths =
            windows::invoke_handler_for_files(&program_path, &absolute_file_paths);
        if absolute_file_paths.is_empty() {
            return successful_result();
        }
    }

    #[cfg(target_os = "linux")]
    {
        if arguments.is_empty() {
            if let Some(result) = linux::open_with_desktop_id(&program_path, &absolute_file_paths) {
                if result.success {
                    return result;
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if program_path.ends_with(".app") {
            return macos::open_with_application(&program_path, &absolute_file_paths);
        }
    }

    if !Path::new(&program_path).exists() {
        return failed_result(format!("Program not found: {}", program_path));
    }

    let launches_once_per_file = arguments.iter().any(|argument| argument.contains("%1"));

    if !launches_once_per_file {
        let program_arguments: Vec<String> = arguments
            .iter()
            .chain(absolute_file_paths.iter())
            .cloned()
            .collect();
        return spawn_program(&program_path, &program_arguments, &absolute_file_paths[0]);
    }

    for absolute_file_path in &absolute_file_paths {
        let launch_result = spawn_program(
            &program_path,
            &arguments_for_single_file(&arguments, absolute_file_path),
            absolute_file_path,
        );
        if !launch_result.success {
            return launch_result;
        }
    }

    successful_result()
}

#[tauri::command]
pub fn open_with_default(file_paths: Vec<String>) -> OpenWithResult {
    if file_paths.is_empty() {
        return failed_result("No paths provided".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        windows::open_paths_default_impl(&file_paths)
    }
    #[cfg(target_os = "macos")]
    {
        match Command::new("open").args(&file_paths).spawn() {
            Ok(_) => successful_result(),
            Err(spawn_error) => failed_result(format!("Failed to open file: {}", spawn_error)),
        }
    }
    #[cfg(target_os = "linux")]
    {
        linux::open_paths_with_default_apps(&file_paths)
    }
}

/// Returns `false` if the file was not opened and has to be opened the normal way.
#[tauri::command]
pub async fn open_picture_with_neighbors(
    app: tauri::AppHandle,
    file_path: String,
    order: NeighborOrder,
) -> bool {
    #[cfg(target_os = "windows")]
    {
        tauri::async_runtime::spawn_blocking(move || {
            windows::open_picture_with_neighbors_impl(&file_path, &order, |action| {
                app.run_on_main_thread(action)
                    .map_err(|error| error.to_string())
            })
        })
        .await
        .unwrap_or(false)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (app, file_path, order);
        false
    }
}

#[tauri::command]
pub fn open_native_open_with_dialog(file_path: String) -> OpenWithResult {
    #[cfg(target_os = "windows")]
    {
        windows::open_native_open_with_dialog_impl(&file_path)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = file_path;
        OpenWithResult {
            success: false,
            error: Some("Native Open With dialog is only supported on Windows".to_string()),
        }
    }
}

#[tauri::command]
pub async fn get_shell_context_menu(file_paths: Vec<String>) -> GetShellContextMenuResult {
    #[cfg(target_os = "windows")]
    {
        match tauri::async_runtime::spawn_blocking(move || {
            windows::menu_without_stuck_extensions(
                file_paths,
                windows::MENU_TIME_LIMITS,
                windows::get_shell_context_menu_impl,
            )
        })
        .await
        {
            Ok(menu) => menu,
            Err(error) => GetShellContextMenuResult {
                success: false,
                items: vec![],
                error: Some(error.to_string()),
                stuck_extensions: vec![],
            },
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = file_paths;
        GetShellContextMenuResult {
            success: false,
            items: vec![],
            error: Some("Shell context menu is only supported on Windows".to_string()),
            stuck_extensions: vec![],
        }
    }
}

#[tauri::command]
pub async fn invoke_shell_context_menu_item(
    file_paths: Vec<String>,
    command_path: Vec<String>,
    command_verb: Option<String>,
) -> OpenWithResult {
    #[cfg(target_os = "windows")]
    {
        run_shell_command(move || {
            windows::invoke_shell_command(&file_paths, &command_path, command_verb.as_deref())
        })
        .await
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (file_paths, command_path, command_verb);
        OpenWithResult {
            success: false,
            error: Some("Shell context menu is only supported on Windows".to_string()),
        }
    }
}

#[tauri::command]
pub async fn get_modern_context_menu(file_paths: Vec<String>) -> GetShellContextMenuResult {
    #[cfg(target_os = "windows")]
    {
        match tauri::async_runtime::spawn_blocking(move || {
            windows::get_modern_context_menu_impl(file_paths)
        })
        .await
        {
            Ok(menu) => menu,
            Err(error) => GetShellContextMenuResult {
                success: false,
                items: vec![],
                error: Some(error.to_string()),
                stuck_extensions: vec![],
            },
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = file_paths;
        GetShellContextMenuResult {
            success: false,
            items: vec![],
            error: Some("Modern context menu is only supported on Windows".to_string()),
            stuck_extensions: vec![],
        }
    }
}

#[tauri::command]
pub async fn open_native_properties(file_paths: Vec<String>) -> OpenWithResult {
    #[cfg(target_os = "windows")]
    {
        run_shell_command(move || windows::open_native_properties_impl(&file_paths)).await
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = file_paths;
        OpenWithResult {
            success: false,
            error: Some("Native properties dialog is only supported on Windows".to_string()),
        }
    }
}

#[tauri::command]
pub async fn invoke_modern_context_menu_item(
    file_paths: Vec<String>,
    command_verb: String,
) -> OpenWithResult {
    #[cfg(target_os = "windows")]
    {
        run_shell_command(move || {
            windows::invoke_modern_context_menu_item_impl(&file_paths, &command_verb)
        })
        .await
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (file_paths, command_verb);
        OpenWithResult {
            success: false,
            error: Some("Modern context menu is only supported on Windows".to_string()),
        }
    }
}

#[tauri::command]
pub fn set_skipped_shell_extensions(extension_ids: Vec<String>) {
    #[cfg(target_os = "windows")]
    windows::set_skipped_extensions(&extension_ids);
    #[cfg(not(target_os = "windows"))]
    let _ = extension_ids;
}
