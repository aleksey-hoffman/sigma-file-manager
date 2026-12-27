// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { useI18n } from 'vue-i18n';
import { isActiveOperationStatus, useStatusCenterStore, type Operation } from '@/stores/runtime/status-center';
import { useArchiveJobsStore } from '@/stores/runtime/archive-jobs';
import { useCopyMoveJobsStore } from '@/stores/runtime/copy-move-jobs';
import { useDeleteJobsStore } from '@/stores/runtime/delete-jobs';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';

export function useCancelOperation() {
  const { t } = useI18n();
  const statusCenterStore = useStatusCenterStore();
  const archiveJobsStore = useArchiveJobsStore();
  const copyMoveJobsStore = useCopyMoveJobsStore();
  const deleteJobsStore = useDeleteJobsStore();
  const dirSizesStore = useDirSizesStore();

  async function cancelOperation(operation: Operation) {
    if (operation.type === 'dir-size') {
      await dirSizesStore.cancelSize(operation.path);
      return;
    }

    if (operation.status === 'cancelling') {
      return;
    }

    if (operation.type === 'deleteTrash' || operation.type === 'deletePermanent') {
      const accepted = await deleteJobsStore.cancelJob(operation.id);
      const current = statusCenterStore.getOperation(operation.id);

      if (!accepted || (current?.status !== 'in-progress' && current?.status !== 'pending')) {
        return;
      }
    }

    statusCenterStore.updateOperation(operation.id, {
      status: 'cancelling',
      message: t('statusCenter.operationStatusShort.cancelling'),
    });

    if (operation.type === 'archive') {
      await archiveJobsStore.cancelJob(operation.id);
    }
    else if (operation.type !== 'deleteTrash' && operation.type !== 'deletePermanent') {
      await copyMoveJobsStore.cancelJob(operation.id);
    }
  }

  async function cancelOperations(operations: Operation[]) {
    const cancellableOperations = operations.filter(
      operation => isActiveOperationStatus(operation.status) && operation.status !== 'cancelling',
    );

    await Promise.all(cancellableOperations.map(operation => cancelOperation(operation)));
  }

  return {
    cancelOperation,
    cancelOperations,
  };
}
