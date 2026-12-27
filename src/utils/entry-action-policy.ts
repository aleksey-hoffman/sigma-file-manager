// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { DirEntry } from '@/types/dir-entry';
import type { ContextMenuAction } from '@/modules/navigator/components/file-browser/types';
import { isProtectedSystemPath } from '@/utils/is-protected-system-path';
import { getParentPath, isUncShareRootPath } from '@/utils/normalize-path';
import { isTrashedEntry } from '@/utils/trash-entry';
import { getUncServerName, isVirtualDirectoryPath } from '@/utils/virtual-path-constants';
import { isArchiveEntry } from '@/utils/archive-paths';

export type EntryActionPolicy = 'virtual-location' | 'system-mount-root' | 'normal';

const TRASHED_ENTRY_ACTIONS = new Set<ContextMenuAction>([
  'restore',
  'open-original-location',
  'quick-view',
  'copy',
  'cut',
  'delete',
  'delete-permanently',
]);

const VIRTUAL_LOCATION_BLOCKED_ACTIONS = new Set<ContextMenuAction>([
  'toggle-pin',
  'toggle-shelf',
  'rename',
  'copy',
  'cut',
  'link',
  'paste',
  'delete',
  'delete-permanently',
  'open-with',
  'properties',
  'quick-view',
  'print',
  'share',
  'unlock',
]);

/** The content of an archive can be read and copied out, but not changed. */
const ARCHIVE_BLOCKED_ACTIONS = new Set<ContextMenuAction>([
  'toggle-pin',
  'toggle-favorite',
  'toggle-shelf',
  'edit-tags',
  'rename',
  'cut',
  'link',
  'paste',
  'delete',
  'delete-permanently',
  'properties',
  'share',
  'unlock',
]);

const SYSTEM_MOUNT_ROOT_BLOCKED_ACTIONS = new Set<ContextMenuAction>([
  'toggle-pin',
  'rename',
  'cut',
  'link',
  'delete',
  'delete-permanently',
]);

export function getEntryActionPolicy(path: string, platform: string | null): EntryActionPolicy {
  if (isVirtualDirectoryPath(path)) {
    return 'virtual-location';
  }

  const isShareRoot = platform === 'windows' && isUncShareRootPath(path) && getUncServerName(getParentPath(path) ?? '');

  if (isShareRoot || isProtectedSystemPath(path, platform)) {
    return 'system-mount-root';
  }

  return 'normal';
}

/** Whether the selection has entries that are not regular items of a folder on a drive. */
export function hasVirtualOrTrashedEntry(entries: DirEntry[]): boolean {
  return entries.some(entry => (
    isTrashedEntry(entry) || isVirtualDirectoryPath(entry.path) || isArchiveEntry(entry)
  ));
}

export function isActionBlockedByEntryPolicy(
  action: ContextMenuAction,
  entries: DirEntry[],
  platform: string | null,
  options?: {
    disableDestructiveActions?: boolean;
  },
): boolean {
  if (options?.disableDestructiveActions && SYSTEM_MOUNT_ROOT_BLOCKED_ACTIONS.has(action)) {
    return true;
  }

  for (const entry of entries) {
    if (isTrashedEntry(entry) && !TRASHED_ENTRY_ACTIONS.has(action)) {
      return true;
    }

    if (isArchiveEntry(entry) && ARCHIVE_BLOCKED_ACTIONS.has(action)) {
      return true;
    }

    const policy = getEntryActionPolicy(entry.path, platform);

    if (policy === 'virtual-location' && VIRTUAL_LOCATION_BLOCKED_ACTIONS.has(action)) {
      return true;
    }

    if (policy === 'system-mount-root' && SYSTEM_MOUNT_ROOT_BLOCKED_ACTIONS.has(action)) {
      return true;
    }
  }

  return false;
}
