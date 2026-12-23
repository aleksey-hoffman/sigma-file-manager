// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use crate::open_with::types::{AssociatedProgram, GetAssociatedProgramsResult, OpenWithResult};
use crate::open_with::utils::get_program_icon;
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSBundle, NSString, NSURL};
use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

fn file_url(path: &str) -> objc2::rc::Retained<NSURL> {
    NSURL::fileURLWithPath(&NSString::from_str(path))
}

fn url_path(url: &NSURL) -> Option<String> {
    url.path().map(|path| path.to_string())
}

fn application_name(app_path: &str) -> String {
    let url = file_url(app_path);
    if let Some(bundle) = NSBundle::bundleWithURL(&url) {
        for key in ["CFBundleDisplayName", "CFBundleName"] {
            if let Some(value) = bundle.objectForInfoDictionaryKey(&NSString::from_str(key)) {
                if let Some(name) = value.downcast_ref::<NSString>() {
                    let text = name.to_string();
                    if !text.is_empty() {
                        return text;
                    }
                }
            }
        }
    }

    Path::new(app_path)
        .file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| app_path.to_string())
}

fn associated_program(app_path: &str, is_default: bool) -> AssociatedProgram {
    AssociatedProgram {
        name: application_name(app_path),
        path: app_path.to_string(),
        icon: get_program_icon(app_path),
        is_default,
    }
}

pub fn get_associated_programs_impl(file_path: &str) -> GetAssociatedProgramsResult {
    if !Path::new(file_path).exists() {
        return GetAssociatedProgramsResult {
            success: false,
            recommended_programs: vec![],
            other_programs: vec![],
            default_program: None,
            error: Some(format!("Path not found: {}", file_path)),
        };
    }

    let workspace = NSWorkspace::sharedWorkspace();
    let target_url = file_url(file_path);
    let default_path = workspace
        .URLForApplicationToOpenURL(&target_url)
        .and_then(|url| url_path(&url));
    let application_urls = workspace.URLsForApplicationsToOpenURL(&target_url);

    let mut recommended_programs = Vec::new();
    let mut seen = HashSet::new();

    if let Some(default_app_path) = default_path.as_ref() {
        seen.insert(default_app_path.clone());
    }

    for index in 0..application_urls.count() {
        let application_url = application_urls.objectAtIndex(index);
        let Some(app_path) = url_path(&application_url) else {
            continue;
        };
        if !seen.insert(app_path.clone()) {
            continue;
        }
        recommended_programs.push(associated_program(&app_path, false));
    }

    let default_program = default_path
        .as_ref()
        .map(|path| associated_program(path, true));

    GetAssociatedProgramsResult {
        success: true,
        recommended_programs,
        other_programs: vec![],
        default_program,
        error: None,
    }
}

pub fn open_with_application(app_path: &str, file_paths: &[String]) -> OpenWithResult {
    let mut command = Command::new("open");
    command.arg("-a").arg(app_path).args(file_paths);
    match command.status() {
        Ok(status) if status.success() => OpenWithResult {
            success: true,
            error: None,
        },
        Ok(status) => OpenWithResult {
            success: false,
            error: Some(format!(
                "Failed to open with {}: open exited with {}",
                app_path,
                status
            )),
        },
        Err(spawn_error) => OpenWithResult {
            success: false,
            error: Some(format!("Failed to start program: {}", spawn_error)),
        },
    }
}
