// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { formatBytes } from '@/modules/navigator/components/file-browser/utils';
import type { DirEntry } from '@/types/dir-entry';
import { getDriveEntryVolumeSizeBytes } from '@/utils/drive-icon';
import type { DirSizeInfo } from '@/stores/runtime/dir-sizes';
import { isInsideArchive } from '@/utils/archive-paths';

export const UNKNOWN_DIR_SIZE = '—';

export type DirSizeHint = 'partial' | 'unreadable' | 'skipped' | 'outdated';

export interface SettledDirSizeDisplay {
  text: string;
  hint: DirSizeHint | null;
}

export const DIR_SIZE_HINT_MESSAGE_KEYS: Record<DirSizeHint, string> = {
  partial: 'dirSizeHints.partial',
  unreadable: 'dirSizeHints.unreadable',
  skipped: 'dirSizeHints.skipped',
  outdated: 'dirSizeHints.outdated',
};

/** The size of a folder that came with its listing, so it doesn't have to be measured. */
export function getKnownDirSizeBytes(entry: DirEntry): number | null {
  if (entry.is_dir && isInsideArchive(entry.path)) {
    return entry.size;
  }

  return entry.trash_metadata?.size ?? getDriveEntryVolumeSizeBytes(entry);
}

export function getSettledDirSizeDisplay(
  sizeInfo: Pick<DirSizeInfo, 'status' | 'size' | 'skippedCount' | 'isOutdated'> | null | undefined,
): SettledDirSizeDisplay | null {
  if (!sizeInfo) {
    return null;
  }

  if (sizeInfo.status === 'Complete') {
    const settledHint = (sizeInfo.skippedCount ?? 0) > 0 ? 'skipped' : null;

    return {
      text: formatBytes(sizeInfo.size),
      hint: sizeInfo.isOutdated ? 'outdated' : settledHint,
    };
  }

  if (sizeInfo.status === 'Partial') {
    return {
      text: `${formatBytes(sizeInfo.size)}+`,
      hint: 'partial',
    };
  }

  if (sizeInfo.status === 'Error') {
    return {
      text: UNKNOWN_DIR_SIZE,
      hint: 'unreadable',
    };
  }

  return null;
}
