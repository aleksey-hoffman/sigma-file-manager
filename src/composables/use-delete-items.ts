// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { useI18n } from 'vue-i18n';
import { createTrashUndo } from '@/composables/file-operation-undo';
import { useDeleteConfirm } from '@/composables/use-delete-confirm';
import { useDeleteJobsStore } from '@/stores/runtime/delete-jobs';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { getSharedSourceDirectory } from '@/utils/file-operation-paths';
import { getParentDirectory } from '@/utils/normalize-path';
import { showOperationErrorToast } from '@/utils/operation-toast';
import type { PlannedDeleteJob } from '@/utils/recycle-bin-delete';
import { basenameFromPath } from '@/utils/source-display-name';

export function useDeleteItems() {
  const { t } = useI18n();
  const deleteConfirm = useDeleteConfirm();
  const deleteJobsStore = useDeleteJobsStore();
  const dirSizesStore = useDirSizesStore();
  const userSettingsStore = useUserSettingsStore();
  const userStatsStore = useUserStatsStore();
  const workspacesStore = useWorkspacesStore();

  async function runJob(
    job: PlannedDeleteJob,
    onDeleted?: (deletedPaths: string[]) => void,
  ): Promise<boolean> {
    const sharedParentDirectory = getSharedSourceDirectory(job.paths);
    const parentDirectories = [...new Set(job.paths.map(path => getParentDirectory(path)))];

    try {
      const result = await deleteJobsStore.startJob(job.paths, job.useTrash, {
        label: job.useTrash ? t('notifications.trashingItems') : t('notifications.deletingItems'),
        displayPath: sharedParentDirectory ? basenameFromPath(sharedParentDirectory) : '',
        getUndo: createTrashUndo,
      });

      // A cancelled or failed job can still have removed a part of a folder.
      dirSizesStore.invalidate([...parentDirectories, ...job.paths]);

      if (result.deletedPaths.length > 0) {
        workspacesStore.handlePathsDeleted(result.deletedPaths);
        userStatsStore.handlePathsDeleted(result.deletedPaths);
        userSettingsStore.handlePathsDeleted(result.deletedPaths);
        workspacesStore.handleDirectoryContentsChanged(parentDirectories);
        onDeleted?.(result.deletedPaths);
      }

      return result.success && !result.cancelled;
    }
    catch (error) {
      showOperationErrorToast({
        title: job.useTrash ? t('notifications.errorTrashItems') : t('notifications.errorDeleteItems'),
        error: String(error),
        paths: job.paths,
      });
      return false;
    }
  }

  async function deleteItems(
    entries: { path: string }[],
    useTrash: boolean = true,
    onDeleted?: (deletedPaths: string[]) => void,
  ): Promise<boolean> {
    const jobs = await deleteConfirm.planDeletion(entries, useTrash);

    if (!jobs) {
      return false;
    }

    let allSucceeded = true;

    for (const job of jobs) {
      const succeeded = await runJob(job, onDeleted);
      allSucceeded = allSucceeded && succeeded;
    }

    return allSucceeded;
  }

  return {
    deleteConfirm,
    deleteItems,
  };
}
