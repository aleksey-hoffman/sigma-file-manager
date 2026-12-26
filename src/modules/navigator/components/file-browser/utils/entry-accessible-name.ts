// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { DirEntry } from '@/types/dir-entry';
import { getDirEntryKindKey } from '@/utils/dir-entry-link-metadata';
import { UNKNOWN_DIR_SIZE } from '@/utils/dir-size-display';

/** What a screen reader says for a file or folder. The states are otherwise shown only by color or an icon. */
export function getEntryAccessibleName(options: {
  entry: DirEntry;
  clipboardType: string | undefined;
  size: string | null;
  date: string;
  tags?: string[];
  description?: string;
  translate: (key: string) => string;
}): string {
  const { entry, translate } = options;

  return [
    entry.name,
    translate(getDirEntryKindKey(entry)),
    entry.is_hidden && translate('fileProperties.hidden'),
    options.clipboardType === 'move' && translate('fileBrowser.entryStates.cut'),
    options.clipboardType === 'copy' && translate('fileBrowser.entryStates.copied'),
    entry.is_online_only && translate('fileBrowser.onlineOnly'),
    entry.link_status === 'broken' && translate('fileBrowser.linkStatuses.broken'),
    options.size !== UNKNOWN_DIR_SIZE && options.size,
    options.date,
    ...(options.tags ?? []),
    options.description,
  ].filter(Boolean).join(', ');
}
