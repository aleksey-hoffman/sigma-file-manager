// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Runs the shell context menu with a time limit, finds the extension that is stuck in it, and
//! keeps such an extension out of later menus.

use crate::open_with::types::{GetShellContextMenuResult, ShellExtension};
use crate::open_with::windows::explorer_command::create_shell_item_array;
use crate::open_with::windows::shell_menu::PopupMenu;
use crate::open_with::windows::utils::parse_clsid;
use crate::shell_threads::{ShellCallError, ShellThreads};
use crate::utils::path_extension_lowercase;
use once_cell::sync::Lazy;
use std::collections::HashSet;
use std::ffi::c_void;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use windows::core::{implement, IUnknown, Interface, GUID, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{BOOL, E_FAIL, FALSE};
use windows::Win32::System::Com::{
    CoCreateInstance, CoRegisterClassObject, CoRevokeClassObject, IClassFactory,
    IClassFactory_Impl, IDataObject, CLSCTX_INPROC_SERVER, REGCLS_MULTIPLEUSE,
};
use windows::Win32::System::Registry::HKEY;
use windows::Win32::UI::Shell::{
    AssocQueryStringW, BHID_DataObject, IContextMenu, IExplorerCommand, IShellExtInit,
    IShellItemArray, SHParseDisplayName, ASSOCF_NONE, ASSOCSTR_PROGID, CMF_EXPLORE, CMF_NORMAL,
};
use winreg::enums::{HKEY_CLASSES_ROOT, KEY_READ};
use winreg::RegKey;

pub static MENU_THREADS: ShellThreads = ShellThreads::new("shell-menu", 6);
pub static COMMAND_THREADS: ShellThreads = ShellThreads::new("shell-command", 16);
static PROBE_THREADS: ShellThreads = ShellThreads::new("shell-menu-probe", 24);

static SKIPPED_EXTENSIONS: Lazy<Mutex<HashSet<u128>>> = Lazy::new(|| Mutex::new(HashSet::new()));

#[derive(Clone, Copy)]
pub struct MenuTimeLimits {
    /// The first menu after sign-in loads every extension and can take several seconds.
    pub first_attempt: Duration,
    pub single_extension: Duration,
    pub next_attempts: Duration,
}

pub const MENU_TIME_LIMITS: MenuTimeLimits = MenuTimeLimits {
    first_attempt: Duration::from_secs(12),
    single_extension: Duration::from_secs(5),
    next_attempts: Duration::from_secs(12),
};

pub fn set_skipped_extensions(extension_ids: &[String]) {
    let mut skipped = SKIPPED_EXTENSIONS
        .lock()
        .unwrap_or_else(PoisonError::into_inner);

    *skipped = extension_ids
        .iter()
        .filter_map(|extension_id| parse_clsid(extension_id))
        .map(|clsid| clsid.to_u128())
        .collect();
}

pub fn skip_extension(clsid: GUID) {
    SKIPPED_EXTENSIONS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(clsid.to_u128());
}

pub fn is_extension_skipped(clsid: &GUID) -> bool {
    SKIPPED_EXTENSIONS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .contains(&clsid.to_u128())
}

pub fn format_clsid(clsid: &GUID) -> String {
    format!("{{{clsid:?}}}")
}

#[implement(IClassFactory)]
struct FailingClassFactory {
    hangs: bool,
}

impl IClassFactory_Impl for FailingClassFactory_Impl {
    fn CreateInstance(
        &self,
        _outer: Option<&IUnknown>,
        _interface_id: *const GUID,
        _object: *mut *mut c_void,
    ) -> windows::core::Result<()> {
        if self.hangs {
            std::thread::park_timeout(Duration::from_secs(60 * 60));
        }

        Err(E_FAIL.into())
    }

    fn LockServer(&self, _lock: BOOL) -> windows::core::Result<()> {
        Ok(())
    }
}

/// While this is alive, the skipped extensions cannot be created on this thread, so the shell
/// builds the menu without them. COM looks at the classes a process registered itself before it
/// loads the DLL from the registry.
pub struct SkippedExtensionsGuard {
    registrations: Vec<u32>,
}

impl SkippedExtensionsGuard {
    /// COM must be initialized on the thread.
    pub unsafe fn new() -> Self {
        let skipped = SKIPPED_EXTENSIONS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let failing = skipped.into_iter().map(|clsid| (clsid, false));
        #[cfg(test)]
        let failing = failing.chain(tests::hanging_extension().map(|clsid| (clsid, true)));

        Self {
            registrations: failing
                .filter_map(|(clsid, hangs)| {
                    let factory: IClassFactory = FailingClassFactory { hangs }.into();
                    CoRegisterClassObject(
                        &GUID::from_u128(clsid),
                        &factory,
                        CLSCTX_INPROC_SERVER,
                        REGCLS_MULTIPLEUSE,
                    )
                    .ok()
                })
                .collect(),
        }
    }
}

impl Drop for SkippedExtensionsGuard {
    fn drop(&mut self) {
        for registration in &self.registrations {
            unsafe {
                let _ = CoRevokeClassObject(*registration);
            }
        }
    }
}

#[derive(Clone)]
struct InstalledExtension {
    clsid: GUID,
    name: String,
    /// The class it is registered for, such as `*` or `Directory`.
    class_name: String,
    is_explorer_command: bool,
}

fn extension_name(clsid: &GUID, key_name: &str) -> String {
    let key_name = key_name.trim();

    if !key_name.is_empty() && parse_clsid(key_name).is_none() {
        return key_name.to_string();
    }

    RegKey::predef(HKEY_CLASSES_ROOT)
        .open_subkey(format!("CLSID\\{}", format_clsid(clsid)))
        .and_then(|class_key| class_key.get_value::<String, _>(""))
        .ok()
        .filter(|class_name| !class_name.trim().is_empty())
        .unwrap_or_else(|| format_clsid(clsid))
}

fn program_id(extension: &str) -> Option<String> {
    let mut buffer = [0u16; 256];
    let mut length = buffer.len() as u32;

    unsafe {
        AssocQueryStringW(
            ASSOCF_NONE,
            ASSOCSTR_PROGID,
            &HSTRING::from(extension),
            PCWSTR::null(),
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
    }
    .is_ok()
    .then(|| String::from_utf16_lossy(&buffer[..(length as usize).saturating_sub(1)]))
}

fn class_names_for_path(path: &Path) -> Vec<String> {
    let mut class_names = vec!["AllFilesystemObjects".to_string()];

    if path.is_dir() {
        class_names.extend(["Directory", "Folder"].map(String::from));

        if path.parent().is_none() {
            class_names.push("Drive".to_string());
        }

        return class_names;
    }

    class_names.push("*".to_string());

    if let Some(extension) = path_extension_lowercase(path).map(|extension| format!(".{extension}"))
    {
        let perceived_type = RegKey::predef(HKEY_CLASSES_ROOT)
            .open_subkey(&extension)
            .and_then(|extension_key| extension_key.get_value::<String, _>("PerceivedType"));

        class_names.extend(program_id(&extension));
        class_names.extend(
            perceived_type
                .map(|perceived_type| format!("SystemFileAssociations\\{perceived_type}")),
        );
        class_names.push(format!("SystemFileAssociations\\{extension}"));
        class_names.push(extension);
    }

    class_names
}

/// The first path is enough: with several paths selected, the shell asks the extensions of the
/// first one.
fn installed_extensions(path: &Path) -> Vec<InstalledExtension> {
    let classes_root = RegKey::predef(HKEY_CLASSES_ROOT);
    let mut seen_extensions = HashSet::new();
    let mut extensions = Vec::new();

    for class_name in class_names_for_path(path) {
        let mut add_extension = |clsid: Option<GUID>, key_name: &str, is_explorer_command: bool| {
            if let Some(clsid) = clsid {
                if !is_extension_skipped(&clsid) && seen_extensions.insert(clsid.to_u128()) {
                    extensions.push(InstalledExtension {
                        clsid,
                        name: extension_name(&clsid, key_name),
                        class_name: class_name.clone(),
                        is_explorer_command,
                    });
                }
            }
        };

        if let Ok(handlers_key) =
            classes_root.open_subkey(format!("{class_name}\\shellex\\ContextMenuHandlers"))
        {
            for key_name in handlers_key.enum_keys().flatten() {
                let clsid = handlers_key
                    .open_subkey(&key_name)
                    .and_then(|handler_key| handler_key.get_value::<String, _>(""))
                    .ok()
                    .and_then(|clsid| parse_clsid(&clsid))
                    .or_else(|| parse_clsid(&key_name));
                add_extension(clsid, &key_name, false);
            }
        }

        if let Ok(verbs_key) = classes_root.open_subkey(format!("{class_name}\\shell")) {
            for key_name in verbs_key.enum_keys().flatten() {
                let clsid = verbs_key
                    .open_subkey(&key_name)
                    .and_then(|verb_key| verb_key.get_value::<String, _>("ExplorerCommandHandler"))
                    .ok()
                    .and_then(|clsid| parse_clsid(&clsid));
                add_extension(clsid, &key_name, true);
            }
        }
    }

    extensions
}

unsafe fn load_context_menu_extension(
    extension: &InstalledExtension,
    selection: &IShellItemArray,
    file_paths: &[String],
) -> windows::core::Result<()> {
    let handler: IUnknown = CoCreateInstance(&extension.clsid, None, CLSCTX_INPROC_SERVER)?;

    if let Ok(initializer) = handler.cast::<IShellExtInit>() {
        let class_key = RegKey::predef(HKEY_CLASSES_ROOT)
            .open_subkey_with_flags(&extension.class_name, KEY_READ)
            .ok();
        let parent_directory = file_paths
            .first()
            .and_then(|path| Path::new(path).parent())
            .map(|parent| HSTRING::from(parent.to_string_lossy().replace('/', "\\")));
        let mut folder_id_list = std::ptr::null_mut();

        if let Some(parent_directory) = parent_directory {
            let _ = SHParseDisplayName(&parent_directory, None, &mut folder_id_list, 0, None);
        }

        let data_object: IDataObject = selection.BindToHandler(None, &BHID_DataObject)?;
        let initialized = initializer.Initialize(
            Some(folder_id_list as *const _),
            &data_object,
            class_key.as_ref().map_or(HKEY::default(), |class_key| {
                HKEY(class_key.raw_handle() as _)
            }),
        );
        windows::Win32::System::Com::CoTaskMemFree(Some(folder_id_list as *const _));
        initialized?;
    }

    let popup_menu = PopupMenu::create().map_err(|_| windows::core::Error::from(E_FAIL))?;
    handler.cast::<IContextMenu>()?.QueryContextMenu(
        popup_menu.0,
        0,
        1,
        0x7FFF,
        CMF_NORMAL | CMF_EXPLORE,
    )
}

unsafe fn load_explorer_command(
    extension: &InstalledExtension,
    selection: &IShellItemArray,
) -> windows::core::Result<()> {
    let command: IExplorerCommand = CoCreateInstance(&extension.clsid, None, CLSCTX_INPROC_SERVER)?;
    command.GetState(selection, FALSE)?;
    command.GetTitle(selection).map(|title| {
        windows::Win32::System::Com::CoTaskMemFree(Some(title.0 as *const _));
    })
}

/// Loads the extensions of the selection one by one, each on its own thread, and returns those that
/// do not answer in time.
fn find_stuck_extensions(file_paths: &[String], time_limit: Duration) -> Vec<ShellExtension> {
    let Some(first_path) = file_paths.first() else {
        return Vec::new();
    };

    std::thread::scope(|scope| {
        let probes: Vec<_> = installed_extensions(Path::new(first_path))
            .into_iter()
            .map(|extension| {
                let file_paths = file_paths.to_vec();

                scope.spawn(move || {
                    let probed_extension = extension.clone();
                    let result = PROBE_THREADS.run(time_limit, move || unsafe {
                        let _skipped = SkippedExtensionsGuard::new();
                        let Ok(selection) = create_shell_item_array(&file_paths) else {
                            return;
                        };
                        let _ = if probed_extension.is_explorer_command {
                            load_explorer_command(&probed_extension, &selection)
                        } else {
                            load_context_menu_extension(&probed_extension, &selection, &file_paths)
                        };
                    });

                    (result == Err(ShellCallError::TimedOut)).then(|| {
                        skip_extension(extension.clsid);
                        ShellExtension {
                            id: format_clsid(&extension.clsid),
                            name: extension.name,
                        }
                    })
                })
            })
            .collect();

        probes
            .into_iter()
            .filter_map(|probe| probe.join().ok().flatten())
            .collect()
    })
}

pub fn failed_menu(
    error: String,
    stuck_extensions: Vec<ShellExtension>,
) -> GetShellContextMenuResult {
    GetShellContextMenuResult {
        success: false,
        items: vec![],
        error: Some(error),
        stuck_extensions,
    }
}

/// Builds the menu. If an extension is stuck, builds it again without that extension.
pub fn menu_without_stuck_extensions(
    file_paths: Vec<String>,
    time_limits: MenuTimeLimits,
    build_menu: fn(&[String]) -> GetShellContextMenuResult,
) -> GetShellContextMenuResult {
    let run_build = |time_limit: Duration| {
        let file_paths = file_paths.clone();
        MENU_THREADS.run(time_limit, move || build_menu(&file_paths))
    };

    match run_build(time_limits.first_attempt) {
        Ok(menu) => return menu,
        Err(ShellCallError::TimedOut) => {}
        Err(error) => return failed_menu(error.to_string(), vec![]),
    }

    let stuck_extensions = find_stuck_extensions(&file_paths, time_limits.single_extension);

    for extension in &stuck_extensions {
        log::warn!(
            "Shell extension {} {} is stuck, building the menu without it",
            extension.name,
            extension.id
        );
    }

    match run_build(time_limits.next_attempts) {
        Ok(menu) => GetShellContextMenuResult {
            stuck_extensions,
            ..menu
        },
        Err(error) => failed_menu(error.to_string(), stuck_extensions),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::open_with::windows::get_shell_context_menu_impl;

    /// "Copy as path" cannot be used here: the shell creates it without COM. The sharing handler is
    /// part of every Windows installation.
    const SHARING_EXTENSION: u128 = 0xF81E9010_6EA4_11CE_A7FF_00AA003CA9F6;

    static HANGING_EXTENSION: Mutex<Option<u128>> = Mutex::new(None);

    pub(super) fn hanging_extension() -> Option<u128> {
        let hanging = *HANGING_EXTENSION.lock().unwrap();
        hanging.filter(|clsid| !is_extension_skipped(&GUID::from_u128(*clsid)))
    }

    #[test]
    fn a_stuck_extension_is_found_and_left_out_of_the_menu() {
        let temp_dir = tempfile::tempdir().unwrap();
        let file_path = temp_dir.path().join("notes.txt");
        std::fs::write(&file_path, b"text").unwrap();
        let file_paths = vec![file_path.to_string_lossy().to_string()];

        *HANGING_EXTENSION.lock().unwrap() = Some(SHARING_EXTENSION);
        let menu = menu_without_stuck_extensions(
            file_paths,
            MenuTimeLimits {
                first_attempt: Duration::from_secs(2),
                single_extension: Duration::from_secs(8),
                next_attempts: Duration::from_secs(60),
            },
            get_shell_context_menu_impl,
        );
        *HANGING_EXTENSION.lock().unwrap() = None;
        set_skipped_extensions(&[]);

        assert!(menu.success, "{:?}", menu.error);
        assert!(!menu.items.is_empty());
        assert!(menu
            .stuck_extensions
            .iter()
            .any(|extension| extension.id == format_clsid(&GUID::from_u128(SHARING_EXTENSION))));
    }
}
