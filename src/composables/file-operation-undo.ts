// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { PencilLineIcon } from '@lucide/vue';
import { recordMovedPaths } from '@/composables/record-moved-paths';
import { recordRenamedPath, recordStrandedRename } from '@/composables/record-renamed-path';
import { i18n } from '@/localization';
import type { FileOperationResult, MovedPathPair } from '@/stores/runtime/clipboard';
import { useCopyMoveJobsStore } from '@/stores/runtime/copy-move-jobs';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { getParentDirectory, getPathLeafName } from '@/utils/normalize-path';
import { showOperationToast, type UndoAction } from '@/utils/operation-toast';

interface RestoreOutcome {
  restoredPaths: string[];
  error: string | null;
}

export async function refreshDirectories(directoryPaths: string[]) {
  const uniquePaths = [...new Set(directoryPaths)];
  await useDirSizesStore().invalidate(uniquePaths);
  useWorkspacesStore().handleDirectoryContentsChanged(uniquePaths);
}

export function createRenameUndo(oldPath: string, newPath: string, expectedVersion: string): UndoAction {
  return async () => {
    const result = await invoke<FileOperationResult>('rename_item', {
      sourcePath: newPath,
      expectedVersion,
      newName: getPathLeafName(oldPath),
    });

    if (!result.success) {
      await recordStrandedRename(result);
      throw new Error(result.error ?? i18n.global.t('notifications.failedToRenameItem'));
    }

    await recordRenamedPath(newPath, oldPath);
  };
}

export function showRenamedToast(oldPath: string, newPath: string, version?: string | null) {
  showOperationToast({
    icon: PencilLineIcon,
    title: i18n.global.t('notifications.renamed'),
    paths: {
      sources: [oldPath],
      destination: newPath,
    },
    undo: version ? createRenameUndo(oldPath, newPath, version) : null,
  });
}

export type MovedBackHandler = (originalPaths: string[]) => Promise<void>;

export function createMoveUndo(movedPaths: MovedPathPair[], onMovedBack?: MovedBackHandler): UndoAction | null {
  const someItemWasRenamed = movedPaths.some(
    movedPath => getPathLeafName(movedPath.from) !== getPathLeafName(movedPath.to),
  );

  if (movedPaths.length === 0 || someItemWasRenamed || movedPaths.some(pair => !pair.version)) {
    return null;
  }

  return async () => {
    const pathsByOriginalDirectory = new Map<string, MovedPathPair[]>();

    for (const movedPath of movedPaths) {
      const originalDirectory = getParentDirectory(movedPath.from);
      const paths = pathsByOriginalDirectory.get(originalDirectory) ?? [];
      paths.push(movedPath);
      pathsByOriginalDirectory.set(originalDirectory, paths);
    }

    for (const [originalDirectory, paths] of pathsByOriginalDirectory) {
      const result = await useCopyMoveJobsStore().startJob(
        'move',
        paths.map(pair => pair.to),
        originalDirectory,
        'skip',
        undefined,
        {
          label: i18n.global.t('notifications.movingItems'),
          displayPath: getPathLeafName(originalDirectory),
          getUndo: pathsMovedBack => createMoveUndo(pathsMovedBack),
          expectedSources: Object.fromEntries(paths.map(pair => [pair.to, pair.version!])),
        },
      );

      if (result.moved_paths?.length) {
        await recordMovedPaths(result.moved_paths);
        await onMovedBack?.(result.moved_paths.map(pair => pair.to));
      }
    }

    await refreshDirectories(movedPaths.flatMap(movedPath => [
      getParentDirectory(movedPath.from),
      getParentDirectory(movedPath.to),
    ]));
  };
}

export function createTrashUndo(trashedPaths: string[]): UndoAction | null {
  if (trashedPaths.length === 0) {
    return null;
  }

  const userStatsStore = useUserStatsStore();
  const userSettingsStore = useUserSettingsStore();
  const storedItems = userStatsStore.getItemsUnderPaths(trashedPaths);
  const folderSettings = userSettingsStore.getFolderSettingsUnderPaths(trashedPaths);

  return async () => {
    const { restoredPaths, error } = await invoke<RestoreOutcome>('restore_trashed_items', {
      paths: trashedPaths,
    });
    await userStatsStore.restoreItems(storedItems, restoredPaths);
    await userSettingsStore.restoreFolderSettings(folderSettings, restoredPaths);
    await refreshDirectories(restoredPaths.map(path => getParentDirectory(path)));

    if (error) {
      throw new Error(error);
    }
  };
}
