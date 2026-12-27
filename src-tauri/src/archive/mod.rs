// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

mod browse;
pub mod compress;
pub mod encoding;
mod errors;
pub mod extract;
mod extract_output;
mod format;
pub mod jobs;
mod listing;
mod readers;
pub mod session;
mod times;

pub use browse::{
    archive_dir_entry, exists_in_archive, is_archive_dir_accessible, read_archive_dir,
    ArchiveLocation,
};
#[cfg(unix)]
pub use extract::safe_unix_mode;
pub use extract::{extract_zip_to_directory, is_safe_archive_relative_path, shared_root_directory};

#[cfg(test)]
mod tests;
