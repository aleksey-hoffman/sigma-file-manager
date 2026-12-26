// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AssociatedProgram {
    pub name: String,
    pub path: String,
    pub icon: Option<String>,
    pub is_default: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OpenWithResult {
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GetAssociatedProgramsResult {
    pub success: bool,
    pub recommended_programs: Vec<AssociatedProgram>,
    pub other_programs: Vec<AssociatedProgram>,
    pub default_program: Option<AssociatedProgram>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ShellContextMenuItem {
    pub id: u32,
    pub name: String,
    pub verb: Option<String>,
    pub icon: Option<String>,
    pub children: Option<Vec<ShellContextMenuItem>>,
}

/// The order in which a viewer goes through the pictures of a folder.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(not(windows), allow(dead_code))]
pub struct NeighborOrder {
    pub column: NeighborOrderColumn,
    pub is_ascending: bool,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NeighborOrderColumn {
    Name,
    Kind,
    Size,
    Modified,
    Created,
}

#[cfg(windows)]
impl NeighborOrderColumn {
    pub fn property_name(self) -> &'static str {
        match self {
            Self::Name => "System.ItemNameDisplay",
            Self::Kind => "System.ItemTypeText",
            Self::Size => "System.Size",
            Self::Modified => "System.DateModified",
            Self::Created => "System.DateCreated",
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ShellExtension {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GetShellContextMenuResult {
    pub success: bool,
    pub items: Vec<ShellContextMenuItem>,
    pub error: Option<String>,
    /// Extensions that did not answer in time and are left out of the menu.
    pub stuck_extensions: Vec<ShellExtension>,
}
