// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { i18n } from '@/localization';
import { useCopyMoveJobsStore } from '@/stores/runtime/copy-move-jobs';
import { explainFailures, type FailedItem } from '@/stores/runtime/failed-items';
import { useStatusCenterStore, type OperationType } from '@/stores/runtime/status-center';
import uniqueId from '@/utils/unique-id';

const STATUS_DELAY_MS = 300;

interface FileJobOutcome {
  cancelled: boolean;
  failures: FailedItem[];
  failedCount: number;
}

/** Shows an operation that takes longer than a moment in the status center, where it can be cancelled. */
export async function runFileJob<Outcome extends FileJobOutcome>(
  type: OperationType,
  title: string,
  start: (jobId: string) => Promise<Outcome>,
): Promise<Outcome> {
  const statusCenterStore = useStatusCenterStore();
  const jobId = uniqueId();
  await useCopyMoveJobsStore().ensureEventListeners();
  const statusTimer = setTimeout(() => {
    statusCenterStore.addOperation({
      id: jobId,
      type,
      status: 'in-progress',
      label: title,
      path: '',
      message: i18n.global.t('statusCenter.preparing'),
      sourceDisplayName: title,
      isPausable: true,
    });
  }, STATUS_DELAY_MS);

  try {
    const outcome = await start(jobId);
    statusCenterStore.updateOperation(jobId, {
      failedItems: explainFailures(outcome.failures, outcome.failedCount),
    });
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
