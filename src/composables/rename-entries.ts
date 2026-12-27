// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import { PencilLineIcon } from '@lucide/vue';
import { createRecordStep } from '@/composables/file-operation-undo';
import { recordRenamedPaths } from '@/composables/record-renamed-path';
import { runFileJob } from '@/composables/run-file-job';
import { i18n } from '@/localization';
import type { MovedPathPair } from '@/stores/runtime/clipboard';
import { explainFailures, type FailedItem } from '@/stores/runtime/failed-items';
import { useOperationHistoryStore } from '@/stores/runtime/operation-history';
import { describeFailedItems, showOperationErrorToast, summarizeMovedPaths } from '@/utils/operation-toast';

export interface EntryRename {
  path: string;
  newName: string;
  /** What the item was when its new name was chosen. */
  version: string | null;
}

interface RenameOutcome {
  cancelled: boolean;
  movedPaths: MovedPathPair[];
  failures: FailedItem[];
  failedCount: number;
  undoId: number | null;
}

/** Renames all items as one step of the history. They can also trade their names. */
export async function renameEntries(renames: EntryRename[]): Promise<void> {
  const { t } = i18n.global;
  let outcome: RenameOutcome;

  try {
    outcome = await runFileJob(
      'rename',
      t('notifications.renamingNItems', renames.length),
      jobId => invoke<RenameOutcome>('rename_items', {
        items: renames,
        jobId,
      }),
    );
  }
  catch (error) {
    showOperationErrorToast({
      title: t('notifications.failedToRenameItems'),
      error: String(error),
      paths: [],
    });
    return;
  }

  const { movedPaths, undoId, cancelled } = outcome;
  const summary = movedPaths.length > 0 ? t('notifications.renamedNItems', movedPaths.length) : '';
  const undoStep = undoId === null
    ? null
    : createRecordStep({ recordId: undoId }, {
        title: summary,
        isRename: true,
      });

  if (outcome.failedCount > 0) {
    const failedItems = explainFailures(outcome.failures, outcome.failedCount);
    useOperationHistoryStore().record(undoStep);
    showOperationErrorToast({
      title: t('notifications.failedToRenameItems'),
      error: [describeFailedItems(failedItems, null), summary].filter(Boolean).join(' · '),
      paths: failedItems.items.map(item => item.path),
      failedItems,
    });
  }
  else if (cancelled || movedPaths.length > 0) {
    useOperationHistoryStore().record(undoStep, {
      icon: PencilLineIcon,
      title: cancelled ? t('statusCenter.operationStatusShort.cancelled') : summary,
      description: cancelled ? summary : undefined,
      paths: cancelled ? undefined : summarizeMovedPaths(movedPaths),
    });
  }

  if (movedPaths.length > 0) {
    await recordRenamedPaths(movedPaths);
  }
}
