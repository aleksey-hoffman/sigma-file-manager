// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { DirEntry, TrashMetadata } from '@/types/dir-entry';
import { getPathDisplayValue } from '@/utils/normalize-path';

export type TrashedDirEntry = DirEntry & { trash_metadata: TrashMetadata };

export function isTrashedEntry(entry: DirEntry): entry is TrashedDirEntry {
  return !!entry.trash_metadata;
}

export function getOriginalLocationDisplay(entry: DirEntry, translate: (key: string) => string): string {
  const originalFolder = entry.trash_metadata?.original_folder;

  return originalFolder ? getPathDisplayValue(originalFolder) : translate('recycleBin.unknownLocation');
}
