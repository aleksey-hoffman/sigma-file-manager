// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { DirEntry } from '@/types/dir-entry';
import type { DriveEntryMetadata } from '@/types/drive-info';
import { getPathDisplayName } from '@/utils/normalize-path';

export function createPathDirEntry(
  path: string,
  isFile: boolean,
  driveMetadata: DriveEntryMetadata | null = null,
): DirEntry {
  const name = getPathDisplayName(path) || path;
  const lastDotIndex = name.lastIndexOf('.');

  return {
    name,
    ext: isFile && lastDotIndex > 0 ? name.substring(lastDotIndex + 1) : null,
    path,
    size: 0,
    item_count: null,
    modified_time: 0,
    accessed_time: 0,
    created_time: 0,
    mime: null,
    is_file: isFile,
    is_dir: !isFile,
    is_symlink: false,
    is_hidden: name.startsWith('.'),
    drive_metadata: driveMetadata,
  };
}
