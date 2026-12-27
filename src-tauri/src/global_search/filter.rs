// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use memchr::memrchr_iter;
use std::collections::HashSet;

use super::types::{GlobalSearchFilter, GlobalSearchQueryOptions};

/// Which entries with a given name may be in the results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct WantedTypes {
    pub(super) files: bool,
    pub(super) directories: bool,
}

impl WantedTypes {
    pub(super) fn includes(self, is_file: bool, is_dir: bool) -> bool {
        (self.files && is_file) || (self.directories && is_dir)
    }

    pub(super) fn is_empty(self) -> bool {
        !self.files && !self.directories
    }
}

struct Rule {
    extensions: HashSet<String>,
    /// `tar.gz` has two parts, so the last two parts of a name have to be looked up.
    max_extension_parts: usize,
    files: bool,
    directories: bool,
    negated: bool,
}

impl Rule {
    fn new(filter: &GlobalSearchFilter) -> Self {
        let extensions: HashSet<String> = filter
            .extensions
            .iter()
            .map(|extension| extension.to_lowercase())
            .collect();
        let max_extension_parts = extensions
            .iter()
            .map(|extension| extension.split('.').count())
            .max()
            .unwrap_or(0);

        Self {
            extensions,
            max_extension_parts,
            files: filter.files,
            directories: filter.directories,
            negated: filter.negated,
        }
    }

    fn has_extension(&self, lowercase_name: &str) -> bool {
        memrchr_iter(b'.', lowercase_name.as_bytes())
            .take(self.max_extension_parts)
            .any(|dot| self.extensions.contains(&lowercase_name[dot + 1..]))
    }

    fn wanted_types(&self, lowercase_name: &str) -> WantedTypes {
        let has_extension = self.has_extension(lowercase_name);
        // An app on macOS is a folder that is shown and opened like a file.
        let is_app_bundle = has_extension && lowercase_name.ends_with(".app");

        WantedTypes {
            files: (self.files || has_extension) != self.negated,
            directories: (self.directories || is_app_bundle) != self.negated,
        }
    }
}

/// The file and folder options together with the `ext:` and `kind:` filters of a query. The
/// index and the folders read from the disk both use it, so they agree on every entry.
pub(super) struct EntryFilter {
    wanted_types: WantedTypes,
    rules: Vec<Rule>,
}

impl EntryFilter {
    pub(super) fn new(options: &GlobalSearchQueryOptions) -> Self {
        Self {
            wanted_types: WantedTypes {
                files: options.include_files,
                directories: options.include_directories,
            },
            rules: options.filters.iter().map(Rule::new).collect(),
        }
    }

    pub(super) fn wanted_types(&self, lowercase_name: &str) -> WantedTypes {
        self.rules.iter().fold(self.wanted_types, |wanted, rule| {
            let allowed = rule.wanted_types(lowercase_name);
            WantedTypes {
                files: wanted.files && allowed.files,
                directories: wanted.directories && allowed.directories,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wanted(filters: &[GlobalSearchFilter], name: &str) -> (bool, bool) {
        let filter = EntryFilter::new(&GlobalSearchQueryOptions {
            limit: 10,
            include_files: true,
            include_directories: true,
            exact_match: false,
            typo_tolerance: true,
            filters: filters.to_vec(),
        });
        let types = filter.wanted_types(name);
        (types.files, types.directories)
    }

    fn extensions(extensions: &[&str], negated: bool) -> GlobalSearchFilter {
        GlobalSearchFilter {
            extensions: extensions.iter().map(|text| text.to_string()).collect(),
            files: false,
            directories: false,
            negated,
        }
    }

    #[test]
    fn extensions_are_whole_suffixes_after_a_dot() {
        let filter = [extensions(&["PDF", "tar.gz"], false)];

        assert_eq!(wanted(&filter, "report.pdf"), (true, false));
        assert_eq!(wanted(&filter, "backup.2026.tar.gz"), (true, false));
        assert_eq!(wanted(&filter, ".pdf"), (true, false));
        for name in [
            "data.gz",
            "pdf",
            "reportpdf",
            "report.pdf.txt",
            "report.pdfx",
            "report.",
        ] {
            assert_eq!(wanted(&filter, name), (false, false), "{name}");
        }
    }

    #[test]
    fn macos_apps_are_folders_with_an_extension() {
        assert_eq!(
            wanted(&[extensions(&["exe", "app"], false)], "safari.app"),
            (true, true)
        );
        assert_eq!(
            wanted(&[extensions(&["app"], true)], "safari.app"),
            (false, false)
        );
    }

    #[test]
    fn excluded_extensions_keep_folders_and_other_files() {
        let filter = [extensions(&["tmp"], true)];

        assert_eq!(wanted(&filter, "a.tmp"), (false, true));
        assert_eq!(wanted(&filter, "a.txt"), (true, true));
    }

    #[test]
    fn rules_are_combined() {
        let folders = |negated| GlobalSearchFilter {
            directories: true,
            ..extensions(&[], negated)
        };
        let files = GlobalSearchFilter {
            files: true,
            ..extensions(&[], false)
        };

        assert_eq!(wanted(&[folders(false)], "a.txt"), (false, true));
        assert_eq!(wanted(&[folders(true)], "a.txt"), (true, false));
        assert_eq!(wanted(&[files.clone()], "a.txt"), (true, false));
        assert_eq!(
            wanted(&[files, extensions(&["txt"], true)], "a.txt"),
            (false, false)
        );
        assert_eq!(
            wanted(
                &[
                    extensions(&["jpg", "png"], false),
                    extensions(&["png"], true)
                ],
                "a.jpg"
            ),
            (true, false)
        );
    }
}
