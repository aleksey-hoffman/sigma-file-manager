// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { refreshDirectories } from '@/composables/file-operation-undo';
import { onPathsMoved } from '@/composables/record-moved-paths';
import { useFileDropOperation } from '@/composables/use-file-drop-operation';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import type { CopyMoveOperationType } from '@/utils/copy-move-operation';
import {
  arePathsEquivalent,
  isDestinationInsideAnySourceDirectory,
  normalizePathForComparison,
} from '@/utils/file-operation-paths';
import { getParentDirectory, getParentPath } from '@/utils/normalize-path';
import type { DirEntry } from '@/types/dir-entry';
import type { ShelfItem } from '@/types/user-stats';

function isInsideAnyPath(path: string, pathKeys: Set<string>): boolean {
  let parentPath = getParentPath(path);

  while (parentPath) {
    if (pathKeys.has(normalizePathForComparison(parentPath))) {
      return true;
    }

    parentPath = getParentPath(parentPath);
  }

  return false;
}

/** Leaves out the items that can't go to the folder, so that they don't stop the rest of the shelf. */
export function getTransferablePaths(
  entries: Pick<DirEntry, 'path' | 'is_dir'>[],
  destinationPath: string,
  operation: CopyMoveOperationType,
): string[] {
  const paths = entries
    .filter(entry => !isDestinationInsideAnySourceDirectory(destinationPath, [entry.path], [entry.is_dir]))
    .map(entry => entry.path);

  if (operation === 'copy') {
    return paths;
  }

  const pathKeys = new Set(paths.map(normalizePathForComparison));

  return paths.filter(path => (
    !arePathsEquivalent(getParentDirectory(path), destinationPath)
    && !isInsideAnyPath(path, pathKeys)
  ));
}

async function getMissingPaths(paths: string[]): Promise<string[]> {
  const existenceFlags = await Promise.all(paths.map(path => (
    invoke<boolean | null>('path_exists_with_timeout', { path }).catch(() => null)
  )));

  return paths.filter((_path, pathIndex) => existenceFlags[pathIndex] === false);
}

export function useShelfTransfer() {
  const userStatsStore = useUserStatsStore();
  const { performDrop, ...dialogs } = useFileDropOperation();

  async function movePaths(sourcePaths: string[], destinationPath: string) {
    const itemsTakenOff: ShelfItem[] = [];

    async function takeOffShelf(paths: string[]) {
      itemsTakenOff.push(...await userStatsStore.removeFromShelf(paths));
    }

    async function putBackOnShelf(originalPaths: string[]) {
      const pathKeys = new Set(originalPaths.map(normalizePathForComparison));
      await userStatsStore.addToShelf(
        itemsTakenOff.filter(item => pathKeys.has(normalizePathForComparison(item.path))),
      );
    }

    // Runs before saved paths are pointed at the new location, so moved items leave the shelf
    // instead of following their files.
    const { off } = onPathsMoved(async (movedPathKeys) => {
      await takeOffShelf(
        sourcePaths.filter(path => movedPathKeys.has(normalizePathForComparison(path))),
      );
    });

    let didTransfer = false;

    try {
      didTransfer = await performDrop(sourcePaths, destinationPath, 'move', {
        movedBack: putBackOnShelf,
        movedAgain: takeOffShelf,
      });
    }
    finally {
      off();
    }

    if (didTransfer) {
      // A folder merged into an existing one is reported by its content, not by its own path.
      const pathsOnShelf = sourcePaths.filter(path => userStatsStore.isOnShelf(path));
      await takeOffShelf(await getMissingPaths(pathsOnShelf));
      await refreshDirectories([destinationPath, ...sourcePaths.map(getParentDirectory)]);
    }
  }

  async function transferEntries(entries: DirEntry[], destinationPath: string, operation: CopyMoveOperationType) {
    const transferablePaths = getTransferablePaths(entries, destinationPath, operation);
    // With nothing to transfer, the operation itself tells the user why.
    const paths = transferablePaths.length > 0 ? transferablePaths : entries.map(entry => entry.path);

    if (paths.length === 0) {
      return;
    }

    if (operation === 'move') {
      await movePaths(paths, destinationPath);
      return;
    }

    if (await performDrop(paths, destinationPath, 'copy')) {
      await refreshDirectories([destinationPath]);
    }
  }

  return {
    ...dialogs,
    transferEntries,
  };
}
