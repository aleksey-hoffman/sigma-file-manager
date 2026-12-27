// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { recordMovedPaths } from '@/composables/record-moved-paths';
import { recordRenamedPaths } from '@/composables/record-renamed-path';
import { runFileJob } from '@/composables/run-file-job';
import { i18n } from '@/localization';
import type { MovedPathPair } from '@/stores/runtime/clipboard';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { explainFailures, type FailedItem } from '@/stores/runtime/failed-items';
import type { HistoryDirection, HistoryStep, HistoryStepResult } from '@/stores/runtime/operation-history';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { normalizePathForComparison } from '@/utils/file-operation-paths';
import { getParentDirectory } from '@/utils/normalize-path';
import { summarizeMovedPaths, type OperationToastPaths } from '@/utils/operation-toast';

interface UndoOutcome {
  cancelled: boolean;
  movedPaths: MovedPathPair[];
  removedPaths: string[];
  restoredPaths: string[];
  changedFolders: string[];
  failures: FailedItem[];
  failedCount: number;
  reverseId: number | null;
  remainingId: number | null;
}

/** Keeps something else in step with a move while it is undone and redone. */
export interface MoveFollower {
  movedBack: (originalPaths: string[]) => Promise<void>;
  /** Runs before the app points its saved paths at the new location. */
  movedAgain: (originalPaths: string[]) => Promise<void>;
}

export interface UndoRecord {
  recordId: number;
  hasReplacedItems?: boolean;
}

interface RecordStepOptions {
  title: string;
  isRename?: boolean;
  follower?: MoveFollower;
  /** What the app knew about the items before they were removed. */
  storedData?: StoredPathData;
}

type StoredPathData = ReturnType<typeof getStoredData>;

export async function refreshDirectories(directoryPaths: string[]) {
  const uniquePaths = [...new Set(directoryPaths)];
  await useDirSizesStore().invalidate(uniquePaths);
  useWorkspacesStore().handleDirectoryContentsChanged(uniquePaths);
}

/** The favorites, tags, folder settings and so on, which go when an item is deleted. */
export function getStoredData(paths: string[]) {
  return {
    items: useUserStatsStore().getItemsUnderPaths(paths),
    folderSettings: useUserSettingsStore().getFolderSettingsUnderPaths(paths),
  };
}

async function restoreStoredData(storedData: StoredPathData, restoredPaths: string[]) {
  await useUserStatsStore().restoreItems(storedData.items, restoredPaths);
  await useUserSettingsStore().restoreFolderSettings(storedData.folderSettings, restoredPaths);
}

async function forgetRemovedPaths(paths: string[]) {
  useWorkspacesStore().handlePathsDeleted(paths);
  await useUserStatsStore().handlePathsDeleted(paths);
  await useUserSettingsStore().handlePathsDeleted(paths);
}

async function followMovedPaths(
  movedPaths: MovedPathPair[],
  direction: HistoryDirection,
  options: RecordStepOptions,
) {
  if (options.isRename) {
    await recordRenamedPaths(movedPaths);
    return;
  }

  if (direction === 'redo') {
    await options.follower?.movedAgain(movedPaths.map(pair => pair.from));
  }

  await recordMovedPaths(movedPaths);

  if (direction === 'undo') {
    await options.follower?.movedBack(movedPaths.map(pair => pair.to));
  }
}

/** Renames refresh their folders themselves. Doing it twice would clear the selection. */
function getFoldersToRefresh({ changedFolders, movedPaths }: UndoOutcome, { isRename }: RecordStepOptions) {
  if (!isRename) {
    return changedFolders;
  }

  const refreshedFolders = new Set(movedPaths.map(({ to }) => normalizePathForComparison(getParentDirectory(to))));
  return changedFolders.filter(path => !refreshedFolders.has(normalizePathForComparison(path)));
}

function getChangedPaths(outcome: UndoOutcome): OperationToastPaths | undefined {
  if (outcome.movedPaths.length > 0) {
    return summarizeMovedPaths(outcome.movedPaths);
  }

  const paths = [...outcome.removedPaths, ...outcome.restoredPaths];
  return paths.length > 0 ? { sources: paths } : undefined;
}

export function createRecordStep(
  record: UndoRecord | null | undefined,
  options: RecordStepOptions,
): HistoryStep | null {
  if (!record) {
    return null;
  }

  async function run(direction: HistoryDirection): Promise<HistoryStepResult> {
    const outcome = await runFileJob(direction, options.title, jobId => invoke<UndoOutcome>('undo_file_operation', {
      recordId: record!.recordId,
      jobId,
    }));
    const { movedPaths, removedPaths, restoredPaths } = outcome;
    let { storedData } = options;

    if (movedPaths.length > 0) {
      await followMovedPaths(movedPaths, direction, options);
    }

    if (removedPaths.length > 0) {
      storedData = getStoredData(removedPaths);
      await forgetRemovedPaths(removedPaths);
    }

    if (restoredPaths.length > 0 && storedData) {
      await restoreStoredData(storedData, restoredPaths);
    }

    await useDirSizesStore().invalidate([...removedPaths, ...restoredPaths]);
    const foldersToRefresh = getFoldersToRefresh(outcome, options);

    if (foldersToRefresh.length > 0) {
      await refreshDirectories(foldersToRefresh);
    }

    function createNextStep(recordId: number | null) {
      const nextRecord = recordId === null
        ? null
        : {
            ...record,
            recordId,
          };
      return createRecordStep(nextRecord, {
        ...options,
        storedData,
      });
    }

    return {
      isCancelled: outcome.cancelled,
      reverse: createNextStep(outcome.reverseId),
      remaining: createNextStep(outcome.remainingId),
      paths: getChangedPaths(outcome),
      note: direction === 'undo' && record!.hasReplacedItems
        ? i18n.global.t('notifications.replacedItemsNotRestored')
        : undefined,
      failedItems: explainFailures(outcome.failures, outcome.failedCount),
    };
  }

  return {
    title: options.title,
    run,
  };
}
