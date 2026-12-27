// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

//! Shows an archive as if it were a folder. The path of a file in it is the path of the archive
//! followed by the path inside: `/home/me/photos.zip/2024/beach.jpg`.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use crate::dir_reader::{
    get_mime_type, DirContents, DirEntry, DirEntryLinkStatus, DirEntryLinkType,
    OpenedDirectoryTimes,
};
use crate::utils::normalize_path;

use super::format::is_archive_file_name;
use super::listing::{read_listing, ArchiveListing, CachedArchive};
use super::session;

const ROOT: u32 = 0;

struct Node {
    name: String,
    is_dir: bool,
    /// Missing for a folder that is only known from the paths of its files.
    entry_index: Option<usize>,
    parent: u32,
    children: Vec<u32>,
    size: u64,
}

pub struct ArchiveTree {
    nodes: Vec<Node>,
    nodes_by_name: HashMap<(u32, String), u32>,
}

impl ArchiveTree {
    pub fn new(listing: &ArchiveListing) -> Self {
        let mut tree = Self {
            nodes: vec![Node {
                name: String::new(),
                is_dir: true,
                entry_index: None,
                parent: ROOT,
                children: Vec::new(),
                size: 0,
            }],
            nodes_by_name: HashMap::with_capacity(listing.entries.len()),
        };
        let encoding = listing.browsing_encoding();

        for (entry_index, entry) in listing.entries.iter().enumerate() {
            // An entry that leads out of the archive has no place in it.
            if let Ok(path) = entry.relative_path(encoding.as_deref()) {
                tree.add(&path, entry_index, entry.is_dir);
            }
        }
        tree.add_up_sizes(listing);
        tree
    }

    fn add(&mut self, path: &Path, entry_index: usize, is_dir: bool) {
        let mut parent = ROOT;
        let mut components = path.components().peekable();

        while let Some(component) = components.next() {
            let name = component.as_os_str().to_string_lossy().into_owned();
            let is_last = components.peek().is_none();
            let key = (parent, name);

            let node = match self.nodes_by_name.get(&key) {
                Some(node) => *node,
                None => {
                    let node = self.nodes.len() as u32;
                    self.nodes.push(Node {
                        name: key.1.clone(),
                        is_dir: false,
                        entry_index: None,
                        parent,
                        children: Vec::new(),
                        size: 0,
                    });
                    self.nodes[parent as usize].children.push(node);
                    self.nodes_by_name.insert(key, node);
                    node
                }
            };
            let entry = &mut self.nodes[node as usize];
            entry.is_dir |= !is_last || is_dir;
            if is_last {
                entry.entry_index = Some(entry_index);
            }
            parent = node;
        }
    }

    fn add_up_sizes(&mut self, listing: &ArchiveListing) {
        // A folder is always added before what it holds.
        for node in (1..self.nodes.len()).rev() {
            if !self.nodes[node].is_dir {
                self.nodes[node].size = self.nodes[node]
                    .entry_index
                    .and_then(|entry_index| listing.entries[entry_index].size)
                    .unwrap_or(0);
            }
            let parent = self.nodes[node].parent as usize;
            self.nodes[parent].size = self.nodes[parent]
                .size
                .saturating_add(self.nodes[node].size);
        }
    }

    fn find(&self, inner_path: &Path) -> Option<u32> {
        let mut node = ROOT;
        for component in inner_path.components() {
            match component {
                Component::Normal(name) => {
                    let key = (node, name.to_string_lossy().into_owned());
                    node = *self.nodes_by_name.get(&key)?;
                }
                Component::CurDir => {}
                _ => return None,
            }
        }
        Some(node)
    }

    fn describe(&self, node: u32, path: String, archive: &CachedArchive) -> DirEntry {
        let node = &self.nodes[node as usize];
        let entry = node
            .entry_index
            .map(|entry_index| &archive.listing.entries[entry_index]);
        let extension = (!node.is_dir)
            .then(|| Path::new(&node.name).extension())
            .flatten()
            .map(|extension| extension.to_string_lossy().to_lowercase());
        let modified_time = entry.and_then(|entry| entry.modified_ms).unwrap_or(0);
        let is_symlink = entry.is_some_and(|entry| entry.is_link);

        DirEntry {
            name: node.name.clone(),
            path,
            size: node.size,
            item_count: node.is_dir.then_some(node.children.len() as u32),
            modified_time,
            accessed_time: 0,
            created_time: 0,
            mime: if node.is_dir {
                None
            } else {
                get_mime_type(&extension)
            },
            ext: extension,
            is_file: !node.is_dir,
            is_dir: node.is_dir,
            is_symlink,
            is_hidden: node.name.starts_with('.'),
            is_online_only: false,
            link_type: is_symlink.then_some(DirEntryLinkType::Symlink),
            link_target: entry
                .and_then(|entry| entry.link_target.as_ref())
                .map(|target| String::from_utf8_lossy(target).into_owned()),
            link_status: is_symlink.then_some(DirEntryLinkStatus::Unknown),
            hard_link_count: None,
            trash_metadata: None,
        }
    }
}

/// Tells the interface where the archive ends and the path inside begins.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLocation {
    pub archive_path: String,
    pub inner_path: String,
    /// The content can't be read until the user gives the password.
    pub needs_password: bool,
}

pub struct PathInArchive {
    pub archive_path: PathBuf,
    /// Empty for the archive itself.
    pub inner_path: PathBuf,
}

/// Returns `None` for everything that is on the disk, apart from the archive files themselves.
pub fn split_archive_path(path: &Path) -> Option<PathInArchive> {
    path.ancestors()
        .find(|ancestor| is_archive_file_name(ancestor))?;

    for ancestor in path.ancestors() {
        match std::fs::metadata(ancestor) {
            Ok(metadata) => {
                return (metadata.is_file() && is_archive_file_name(ancestor)).then(|| {
                    PathInArchive {
                        archive_path: ancestor.to_path_buf(),
                        inner_path: path
                            .strip_prefix(ancestor)
                            .unwrap_or(Path::new(""))
                            .to_path_buf(),
                    }
                });
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) => {}
            Err(_) => return None,
        }
    }
    None
}

fn open(location: &PathInArchive) -> Result<Arc<CachedArchive>, String> {
    read_listing(
        &location.archive_path,
        session::password_for(&location.archive_path).as_deref(),
    )
}

/// `None` when the path has nothing to do with an archive.
pub fn read_archive_dir(
    path: &Path,
    directories_only: bool,
) -> Option<Result<DirContents, String>> {
    let location = split_archive_path(path)?;
    Some(read_dir_in_archive(path, &location, directories_only))
}

fn read_dir_in_archive(
    path: &Path,
    location: &PathInArchive,
    directories_only: bool,
) -> Result<DirContents, String> {
    let archive = open(location)?;
    let tree = archive.tree();
    let node = tree
        .find(&location.inner_path)
        .ok_or_else(|| format!("Path does not exist: {}", path.display()))?;
    if !tree.nodes[node as usize].is_dir {
        return Err(format!("Path is not a directory: {}", path.display()));
    }

    let path = normalize_path(&path.to_string_lossy())
        .trim_end_matches('/')
        .to_string();
    let mut entries: Vec<DirEntry> = tree.nodes[node as usize]
        .children
        .iter()
        .filter(|child| !directories_only || tree.nodes[**child as usize].is_dir)
        .map(|child| {
            let entry_path = format!("{path}/{}", tree.nodes[*child as usize].name);
            tree.describe(*child, entry_path, &archive)
        })
        .collect();
    entries.sort_by_cached_key(|entry| (!entry.is_dir, entry.name.to_lowercase()));

    let dir_count = entries.iter().filter(|entry| entry.is_dir).count();
    let modified_time = tree.describe(node, String::new(), &archive).modified_time;

    Ok(DirContents {
        total_count: entries.len(),
        dir_count,
        file_count: entries.len() - dir_count,
        entries,
        opened_directory_times: OpenedDirectoryTimes {
            modified_time,
            accessed_time: 0,
            created_time: 0,
        },
        archive: Some(ArchiveLocation {
            archive_path: normalize_path(&location.archive_path.to_string_lossy()),
            inner_path: normalize_path(&location.inner_path.to_string_lossy()),
            needs_password: archive.listing.is_encrypted()
                && session::password_for(&location.archive_path).is_none(),
        }),
        path,
    })
}

/// Only for paths inside of an archive. The archive itself is a file like any other.
pub fn archive_dir_entry(path: &Path) -> Option<Result<DirEntry, String>> {
    let location = split_archive_path(path)?;
    if location.inner_path.as_os_str().is_empty() {
        return None;
    }

    Some(open(&location).and_then(|archive| {
        let tree = archive.tree();
        let node = tree
            .find(&location.inner_path)
            .ok_or_else(|| format!("Path does not exist: {}", path.display()))?;
        Ok(tree.describe(node, normalize_path(&path.to_string_lossy()), &archive))
    }))
}

pub fn exists_in_archive(path: &Path) -> bool {
    archive_dir_entry(path).is_some_and(|entry| entry.is_ok())
}

/// Folders are read from the list, so a big archive never has to be asked for each of them.
pub fn is_archive_dir_accessible(path: &Path) -> bool {
    read_archive_dir(path, true).is_some_and(|contents| contents.is_ok())
}
