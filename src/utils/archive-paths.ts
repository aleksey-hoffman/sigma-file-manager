// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { shallowReactive } from 'vue';
import type { DirContents, DirEntry } from '@/types/dir-entry';
import { normalizePathForComparison } from '@/utils/file-operation-paths';
import { getParentPath } from '@/utils/normalize-path';

/**
 * Archives that were opened as folders, by their path for comparison. Nothing in a path like
 * `/files/photos.zip/2024` tells it from a folder with that name, so only the listing knows.
 */
const openedArchives = shallowReactive(new Map<string, string>());

export function rememberArchiveListing(contents: DirContents): void {
  if (contents.archive) {
    openedArchives.set(normalizePathForComparison(contents.archive.archivePath), contents.archive.archivePath);
    return;
  }

  const replacedArchive = getContainingArchive(contents.path);

  if (replacedArchive) {
    openedArchives.delete(normalizePathForComparison(replacedArchive));
  }
}

/** The archive that the path leads into, or the archive itself when the path is its top folder. */
export function getContainingArchive(path: string): string | null {
  if (openedArchives.size === 0) {
    return null;
  }

  const comparedPath = normalizePathForComparison(path);

  for (const [comparedArchive, archivePath] of openedArchives) {
    if (comparedPath === comparedArchive || comparedPath.startsWith(`${comparedArchive}/`)) {
      return archivePath;
    }
  }

  return null;
}

/** Whether the folder that is shown under this path is an archive or a folder inside of one. */
export function isArchiveLocation(folderPath: string): boolean {
  return getContainingArchive(folderPath) !== null;
}

/** Whether the item is in an archive. The archive file itself is a regular file. */
export function isInsideArchive(path: string): boolean {
  const archivePath = getContainingArchive(path);

  return archivePath !== null && normalizePathForComparison(path) !== normalizePathForComparison(archivePath);
}

export function isArchiveEntry(entry: Pick<DirEntry, 'path' | 'is_dir'>): boolean {
  return entry.is_dir ? isArchiveLocation(entry.path) : isInsideArchive(entry.path);
}

/** The folder itself, or the one where the archive is when the folder is inside of an archive. */
export function getFolderOnDisk(path: string): string {
  const archivePath = getContainingArchive(path);

  return (archivePath && getParentPath(archivePath)) ?? path;
}
