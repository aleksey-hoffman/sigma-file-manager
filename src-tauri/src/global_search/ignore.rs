// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use globset::{Glob, GlobBuilder, GlobSet, GlobSetBuilder};
use std::path::Path;

pub(super) fn normalize_case(value: &str) -> String {
    value.trim().to_lowercase()
}

pub(super) fn builtin_ignored_paths() -> &'static [&'static str] {
    &[
        "/$Recycle.Bin",
        "/System Volume Information",
        "/proc",
        "/sys",
        "/dev",
        "/run",
        "/tmp",
        "/var/tmp",
        "/private/tmp",
        "/private/var/tmp",
        "/lost+found",
        "/.Trash",
        "/.Trashes",
        "/.Spotlight-V100",
        "/.fseventsd",
        "/Volumes/.Trashes",
        "/node_modules",
        "/.git",
        "/target",
        "/.cache",
        "/Library/Caches",
        "/AppData/Local/Temp",
    ]
}

const SYSTEM_ROOT_PATHS: [&str; 8] = [
    "/proc",
    "/sys",
    "/dev",
    "/run",
    "/tmp",
    "/var/tmp",
    "/private/tmp",
    "/private/var/tmp",
];

pub(super) struct IgnoredPathMatcher {
    excluded_folders: Vec<String>,
    system_root_patterns: Vec<String>,
    folder_patterns: Vec<String>,
    prefix_patterns: Vec<String>,
    glob_set: Option<GlobSet>,
}

impl IgnoredPathMatcher {
    pub(super) fn new(ignored_paths: &[String]) -> Self {
        let mut system_root_patterns = Vec::new();
        let mut folder_patterns = Vec::new();
        let mut prefix_patterns = Vec::new();
        let mut glob_builder = GlobSetBuilder::new();
        let mut has_glob_patterns = false;

        for ignored_path in ignored_paths {
            let normalized = normalize_ignored_pattern(ignored_path);
            if normalized.is_empty() {
                continue;
            }

            if is_glob_pattern(&normalized)
                && add_glob_pattern_variants(&mut glob_builder, &normalized)
            {
                has_glob_patterns = true;
            } else if SYSTEM_ROOT_PATHS.contains(&normalized.as_str()) {
                system_root_patterns.push(normalized);
            } else if normalized.starts_with('/') {
                folder_patterns.push(normalized);
            } else {
                prefix_patterns.push(normalized);
            }
        }

        let glob_set = if has_glob_patterns {
            glob_builder.build().ok()
        } else {
            None
        };

        Self {
            excluded_folders: Vec::new(),
            system_root_patterns,
            folder_patterns,
            prefix_patterns,
            glob_set,
        }
    }

    /// Skips one exact folder and everything in it, unlike user patterns, which a leading `/`
    /// makes match a folder name anywhere.
    pub(super) fn excluding_folder(mut self, folder: &Path) -> Self {
        let canonical_folder = dunce::canonicalize(folder).unwrap_or_else(|_| folder.to_path_buf());
        for form in [folder, canonical_folder.as_path()] {
            let normalized_folder = normalize_match_text(&form.to_string_lossy());
            self.excluded_folders
                .push(normalized_folder.trim_end_matches('/').to_string());
        }
        self
    }

    pub(super) fn is_ignored(&self, scan_root: &str, path: &str) -> bool {
        let normalized_path = normalize_match_text(path.trim_end_matches('/'));
        let normalized_root = normalize_match_text(scan_root.trim_end_matches('/'));

        if self
            .excluded_folders
            .iter()
            .any(|folder| is_within(&normalized_path, folder))
        {
            return true;
        }

        if self
            .glob_set
            .as_ref()
            .is_some_and(|glob_set| glob_set.is_match(&normalized_path))
        {
            return true;
        }

        if self
            .prefix_patterns
            .iter()
            .any(|ignored| normalized_path.starts_with(ignored.as_str()))
        {
            return true;
        }

        let path_below_root = normalized_path
            .strip_prefix(normalized_root.as_str())
            .filter(|rest| rest.is_empty() || rest.starts_with('/'))
            .unwrap_or(&normalized_path);

        if self.system_root_patterns.iter().any(|ignored| {
            is_within(path_below_root, ignored)
                || (is_within(&normalized_path, ignored) && !is_within(&normalized_root, ignored))
        }) {
            return true;
        }

        self.folder_patterns
            .iter()
            .any(|ignored| contains_folder(path_below_root, ignored))
    }
}

pub(super) fn find_scan_root<'a>(scan_roots: &'a [String], path: &str) -> Option<&'a str> {
    let normalized_path = normalize_match_text(path.trim_end_matches('/'));

    scan_roots
        .iter()
        .filter(|root| {
            is_within(
                &normalized_path,
                &normalize_match_text(root.trim_end_matches('/')),
            )
        })
        .max_by_key(|root| root.len())
        .map(String::as_str)
}

fn is_within(path: &str, base: &str) -> bool {
    path == base
        || path
            .strip_prefix(base)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn normalize_ignored_pattern(pattern: &str) -> String {
    normalize_match_text(pattern.trim().trim_end_matches('/'))
}

fn normalize_match_text(value: &str) -> String {
    let normalized = value.replace('\\', "/");

    if cfg!(windows) {
        normalized.to_lowercase()
    } else {
        normalized
    }
}

fn is_glob_pattern(pattern: &str) -> bool {
    pattern.contains('*') || pattern.contains('?') || pattern.contains('[')
}

fn add_glob_pattern_variants(builder: &mut GlobSetBuilder, pattern: &str) -> bool {
    let mut variants = vec![pattern.to_string()];

    if !pattern.contains('/') {
        variants.push(format!("**/{pattern}"));
    }

    if let Some(folder_pattern) = pattern.strip_suffix("/**") {
        variants.push(folder_pattern.to_string());
    }

    variants
        .into_iter()
        .filter_map(|variant| build_glob(&variant))
        .map(|glob| {
            builder.add(glob);
        })
        .count()
        > 0
}

fn build_glob(pattern: &str) -> Option<Glob> {
    GlobBuilder::new(pattern)
        .literal_separator(true)
        .build()
        .ok()
}

fn contains_folder(path: &str, folder: &str) -> bool {
    path.contains(&format!("{folder}/")) || path.ends_with(folder)
}

pub(super) fn get_drive_root(path: &str) -> String {
    #[cfg(windows)]
    {
        if path.len() >= 3 && path.chars().nth(1) == Some(':') {
            return path[..3].to_uppercase();
        }
    }
    #[cfg(not(windows))]
    {
        let parts: Vec<&str> = path.split('/').collect();
        if parts.len() >= 2 && parts[0].is_empty() {
            return format!("/{}", parts[1]);
        }
    }
    "/".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_pattern_ignores_matching_folder_anywhere() {
        let ignored_paths = vec!["/node_modules".to_string()];
        let matcher = IgnoredPathMatcher::new(&ignored_paths);

        assert!(matcher.is_ignored("C:/", "C:/project/node_modules/package/index.js"));
        assert!(matcher.is_ignored("C:/", "C:/project/node_modules"));
        assert!(!matcher.is_ignored("C:/", "C:/project/not_node_modules/file.js"));
    }

    #[test]
    fn prefix_pattern_ignores_matching_path_prefix() {
        let ignored_paths = vec!["C:/Users/Alex/Downloads".to_string()];
        let matcher = IgnoredPathMatcher::new(&ignored_paths);

        assert!(matcher.is_ignored("C:/", "C:/Users/Alex/Downloads/file.zip"));
        assert!(!matcher.is_ignored("C:/", "C:/Users/Alex/Documents/file.zip"));
    }

    #[test]
    fn excluded_folder_is_skipped_only_at_its_own_path() {
        let temp = tempfile::TempDir::new().unwrap();
        let search_data = temp.path().join("app").join("global-search");
        std::fs::create_dir_all(&search_data).unwrap();
        let search_data_text = crate::utils::normalize_path(
            &dunce::canonicalize(&search_data).unwrap().to_string_lossy(),
        );
        let other_folder = search_data_text.replace("/app/", "/other/");
        let matcher = IgnoredPathMatcher::new(&[]).excluding_folder(&search_data);

        assert!(matcher.is_ignored("/", &search_data_text));
        assert!(matcher.is_ignored("/", &format!("{search_data_text}/index/meta.json")));
        assert!(!matcher.is_ignored("/", &format!("{search_data_text}-old")));
        assert!(!matcher.is_ignored("/", &other_folder));
    }

    #[test]
    fn glob_pattern_ignores_folder_and_contents() {
        let ignored_paths = vec!["**/test/**".to_string()];
        let matcher = IgnoredPathMatcher::new(&ignored_paths);

        assert!(matcher.is_ignored("C:/", "C:/project/src/test"));
        assert!(matcher.is_ignored("C:/", "C:/project/src/test/data/file.json"));
        assert!(!matcher.is_ignored("C:/", "C:/project/src/testing/data/file.json"));
    }

    #[test]
    fn glob_pattern_ignores_extension_anywhere() {
        let ignored_paths = vec!["*.log".to_string()];
        let matcher = IgnoredPathMatcher::new(&ignored_paths);

        assert!(matcher.is_ignored("C:/", "C:/project/app.log"));
        assert!(matcher.is_ignored("C:/", "C:/project/logs/app.log"));
        assert!(!matcher.is_ignored("C:/", "C:/project/logs/app.txt"));
    }

    fn builtin_matcher() -> IgnoredPathMatcher {
        let ignored_paths: Vec<String> = builtin_ignored_paths()
            .iter()
            .map(|path| path.to_string())
            .collect();
        IgnoredPathMatcher::new(&ignored_paths)
    }

    #[test]
    fn system_folders_are_ignored_when_scanning_the_file_system_root() {
        let matcher = builtin_matcher();

        assert!(matcher.is_ignored("/", "/proc/1/status"));
        assert!(matcher.is_ignored("/", "/run"));
        assert!(matcher.is_ignored("/", "/run/media/alex/USB/photo.jpg"));
        assert!(matcher.is_ignored("/", "/var/tmp/file"));
        assert!(!matcher.is_ignored("/", "/home/alex/dev/project"));
        assert!(!matcher.is_ignored("/", "/home/alex/run/notes.txt"));
        assert!(!matcher.is_ignored("/", "/srv/tmp-files/report.pdf"));
    }

    #[test]
    fn drives_mounted_under_system_folders_are_scanned() {
        let matcher = builtin_matcher();
        let gvfs_share = "/run/user/1000/gvfs/smb-share:server=nas,share=media";
        let removable_drive = "/run/media/alex/USB";

        assert!(!matcher.is_ignored(gvfs_share, gvfs_share));
        assert!(!matcher.is_ignored(gvfs_share, &format!("{gvfs_share}/movies/film.mkv")));
        assert!(!matcher.is_ignored(removable_drive, removable_drive));
        assert!(!matcher.is_ignored(removable_drive, "/run/media/alex/USB/notes/dev.txt"));
        assert!(matcher.is_ignored(removable_drive, "/run/media/alex/USB/project/node_modules"));
    }

    #[test]
    fn system_folders_of_other_linux_file_systems_are_ignored() {
        let matcher = builtin_matcher();
        let wsl_root = "//wsl.localhost/Ubuntu/";
        let mounted_linux_disk = "/media/alex/old-system";

        assert!(matcher.is_ignored(wsl_root, "//wsl.localhost/Ubuntu/proc/1/status"));
        assert!(matcher.is_ignored(wsl_root, "//wsl.localhost/Ubuntu/sys/kernel"));
        assert!(!matcher.is_ignored(wsl_root, "//wsl.localhost/Ubuntu/home/alex/dev"));
        assert!(matcher.is_ignored(mounted_linux_disk, "/media/alex/old-system/tmp/file"));
        assert!(matcher.is_ignored("/", "/private/tmp/file"));
        assert!(matcher.is_ignored("/", "/private/var/tmp/file"));
    }

    #[test]
    fn folder_patterns_only_apply_below_the_scan_root() {
        let matcher = builtin_matcher();
        let mount = "/home/alex/.cache/sigma-file-manager/mounts/server";

        assert!(!matcher.is_ignored(mount, mount));
        assert!(!matcher.is_ignored(mount, &format!("{mount}/docs/readme.txt")));
        assert!(matcher.is_ignored(mount, &format!("{mount}/app/.cache/data")));
        assert!(matcher.is_ignored("/", &format!("{mount}/docs/readme.txt")));
    }

    #[test]
    fn scan_root_is_the_deepest_indexed_root_containing_the_path() {
        let roots = vec![
            "/".to_string(),
            "/run/media/alex/USB".to_string(),
            "/run/media/alex/USB2".to_string(),
        ];

        assert_eq!(
            find_scan_root(&roots, "/run/media/alex/USB/file"),
            Some("/run/media/alex/USB")
        );
        assert_eq!(
            find_scan_root(&roots, "/run/media/alex/USB2/file"),
            Some("/run/media/alex/USB2")
        );
        assert_eq!(find_scan_root(&roots, "/home/alex/file"), Some("/"));
        assert_eq!(find_scan_root(&roots[1..], "/home/alex/file"), None);
    }
}
