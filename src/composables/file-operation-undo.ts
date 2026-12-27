// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { recordMovedPaths } from '@/composables/record-moved-paths';
import { recordRenamedPath } from '@/composables/record-renamed-path';
import { i18n } from '@/localization';
import type { MovedPathPair } from '@/stores/runtime/clipboard';
import { useCopyMoveJobsStore } from '@/stores/runtime/copy-move-jobs';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { explainFailures, type FailedItem } from '@/stores/runtime/failed-items';
import type { HistoryDirection, HistoryStep, HistoryStepResult } from '@/stores/runtime/operation-history';
import { useStatusCenterStore } from '@/stores/runtime/status-center';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { summarizeMovedPaths, type OperationToastPaths } from '@/utils/operation-toast';
import uniqueId from '@/utils/unique-id';

const STATUS_DELAY_MS = 300;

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
    for (const { from, to } of movedPaths) {
      await recordRenamedPath(from, to);
    }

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

function getChangedPaths(outcome: UndoOutcome): OperationToastPaths | undefined {
  if (outcome.movedPaths.length > 0) {
    return summarizeMovedPaths(outcome.movedPaths);
  }

  const paths = [...outcome.removedPaths, ...outcome.restoredPaths];
  return paths.length > 0 ? { sources: paths } : undefined;
}

/** Shows an undo that takes longer than a moment in the status center, where it can be cancelled. */
async function runRecord(recordId: number, direction: HistoryDirection, title: string): Promise<UndoOutcome> {
  const statusCenterStore = useStatusCenterStore();
  const jobId = uniqueId();
  await useCopyMoveJobsStore().ensureEventListeners();
  const statusTimer = setTimeout(() => {
    statusCenterStore.addOperation({
      id: jobId,
      type: direction,
      status: 'in-progress',
      label: title,
      path: '',
      message: i18n.global.t('statusCenter.preparing'),
      sourceDisplayName: title,
      isPausable: true,
    });
  }, STATUS_DELAY_MS);

  try {
    const outcome = await invoke<UndoOutcome>('undo_file_operation', {
      recordId,
      jobId,
    });
    const failedItems = explainFailures(outcome.failures, outcome.failedCount);
    statusCenterStore.updateOperation(jobId, { failedItems });
    statusCenterStore.completeOperation(
      jobId,
      outcome.cancelled ? 'cancelled' : outcome.failedCount > 0 ? 'error' : 'completed',
    );
    return outcome;
  }
  catch (error) {
    statusCenterStore.completeOperation(jobId, 'error', String(error));
    throw error;
  }
  finally {
    clearTimeout(statusTimer);
  }
}

export function createRecordStep(
  record: UndoRecord | null | undefined,
  options: RecordStepOptions,
): HistoryStep | null {
  if (!record) {
    return null;
  }

  async function run(direction: HistoryDirection): Promise<HistoryStepResult> {
    const outcome = await runRecord(record!.recordId, direction, options.title);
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
    await refreshDirectories(outcome.changedFolders);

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
