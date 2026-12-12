// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

#[cfg(any(test, windows))]
pub struct NtTarget {
    path: String,
    is_directory: bool,
}

#[cfg(any(test, windows))]
impl NtTarget {
    pub fn new(nt_path: &str, is_directory: bool) -> Self {
        Self {
            path: nt_path.to_string(),
            is_directory,
        }
    }
}

#[cfg(any(test, windows))]
fn strip_prefix_ignore_case<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    let mut value_chars = value.chars();
    let mut offset = 0usize;

    for prefix_char in prefix.chars() {
        let value_char = value_chars.next()?;

        if !prefix_char.to_lowercase().eq(value_char.to_lowercase()) {
            return None;
        }

        offset += value_char.len_utf8();
    }

    Some(&value[offset..])
}

#[cfg(any(test, windows))]
pub fn nt_path_to_display(target: &NtTarget, display: &str, candidate: &str) -> Option<String> {
    let target_path = target.path.trim_end_matches('\\');
    let rest = strip_prefix_ignore_case(candidate, target_path)?;

    if rest.trim_end_matches('\\').is_empty() {
        return Some(display.to_string());
    }

    if !target.is_directory || !rest.starts_with('\\') {
        return None;
    }

    Some(format!(
        "{}{}",
        display.trim_end_matches(['\\', '/']),
        rest.trim_end_matches('\\')
    ))
}

#[cfg(any(test, unix))]
pub fn unix_path_matches(target: &std::path::Path, is_directory: bool, candidate: &str) -> bool {
    let candidate = std::path::Path::new(candidate.strip_suffix(" (deleted)").unwrap_or(candidate));

    if candidate == target {
        return true;
    }

    is_directory && candidate.starts_with(target)
}

pub fn path_key(path: &str) -> String {
    let normalized = crate::utils::normalize_path(path);
    let trimmed = if normalized.len() > 1 {
        normalized.trim_end_matches('/')
    } else {
        normalized.as_str()
    };

    if cfg!(windows) || cfg!(target_os = "macos") {
        trimmed.to_lowercase()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nt_path_of_a_file_maps_to_the_selected_path() {
        let target = NtTarget::new(r"\Device\HarddiskVolume3\Users\Ann\report.docx", false);

        assert_eq!(
            nt_path_to_display(
                &target,
                "C:/Users/Ann/report.docx",
                r"\Device\HarddiskVolume3\USERS\ann\Report.docx",
            ),
            Some("C:/Users/Ann/report.docx".to_string())
        );
        assert_eq!(
            nt_path_to_display(
                &target,
                "C:/Users/Ann/report.docx",
                r"\Device\HarddiskVolume3\Users\Ann\report.docx.tmp",
            ),
            None
        );
    }

    #[test]
    fn nt_path_inside_a_folder_keeps_the_rest_of_the_path() {
        let target = NtTarget::new(r"\Device\HarddiskVolume3\Projects", true);

        assert_eq!(
            nt_path_to_display(
                &target,
                "D:/Projects/",
                r"\Device\HarddiskVolume3\projects\app\Cargo.lock",
            ),
            Some(r"D:/Projects\app\Cargo.lock".to_string())
        );
        assert_eq!(
            nt_path_to_display(
                &target,
                "D:/Projects",
                r"\Device\HarddiskVolume3\Projects-old\file.txt",
            ),
            None
        );
    }

    #[test]
    fn nt_path_on_a_drive_root_maps_to_the_drive() {
        let target = NtTarget::new(r"\Device\HarddiskVolume7\", true);

        assert_eq!(
            nt_path_to_display(&target, "E:/", r"\Device\HarddiskVolume7\photos\a.jpg"),
            Some(r"E:\photos\a.jpg".to_string())
        );
        assert_eq!(
            nt_path_to_display(&target, "E:/", r"\Device\HarddiskVolume7\"),
            Some("E:/".to_string())
        );
        assert_eq!(
            nt_path_to_display(&target, "E:/", r"\Device\HarddiskVolume70\a.jpg"),
            None
        );
    }

    #[test]
    fn nt_path_comparison_handles_non_ascii_case() {
        let target = NtTarget::new(r"\Device\HarddiskVolume3\Документы", true);

        assert_eq!(
            nt_path_to_display(
                &target,
                "C:/Документы",
                r"\Device\HarddiskVolume3\ДОКУМЕНТЫ\Отчет.txt",
            ),
            Some(r"C:/Документы\Отчет.txt".to_string())
        );
    }

    #[test]
    fn unix_paths_match_the_target_and_its_contents() {
        let folder = std::path::Path::new("/home/ann/projects");

        assert!(unix_path_matches(folder, true, "/home/ann/projects"));
        assert!(unix_path_matches(folder, true, "/home/ann/projects/app/main.rs"));
        assert!(unix_path_matches(
            folder,
            true,
            "/home/ann/projects/old.log (deleted)"
        ));
        assert!(!unix_path_matches(folder, true, "/home/ann/projects-old/a"));
        assert!(!unix_path_matches(
            std::path::Path::new("/home/ann/a.txt"),
            false,
            "/home/ann/a.txt/b"
        ));
    }
}
