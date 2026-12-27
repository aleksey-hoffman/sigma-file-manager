// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { CopyIcon, FolderInputIcon, SkipForwardIcon } from '@lucide/vue';
import { markRaw, shallowRef } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { i18n } from '@/localization';
import uniqueId from '@/utils/unique-id';
import { basenameFromPath, sourceDisplayNameFromPaths } from '@/utils/source-display-name';
import { joinPath } from '@/utils/normalize-path';
import { describeMissingSpace } from '@/modules/status-center/describe-missing-space';
import { createRecordStep, type MoveFollower, type UndoRecord } from '@/composables/file-operation-undo';
import { recordMovedPaths } from '@/composables/record-moved-paths';
import { explainFailures, type FailedItem, type FailedItems } from '@/stores/runtime/failed-items';
import { useMissingSpaceStore, type MissingSpace } from '@/stores/runtime/missing-space';
import { useOperationHistoryStore, type HistoryStep } from '@/stores/runtime/operation-history';
import {
  describeFailedItems,
  showOperationErrorToast,
  summarizeMovedPaths,
} from '@/utils/operation-toast';
import type {
  ConflictResolution,
  FileOperationResult,
  PathResolutionEntry,
} from '@/stores/runtime/clipboard';
import { useStatusCenterStore, type Operation } from './status-center';

interface CopyMoveJobProgressPayload {
  jobId: string;
  percent: number | null;
  currentItem: string;
  isRemovingSources: boolean;
  processedCount: number;
  totalCount: number | null;
  processedBytes: number;
  totalBytes: number | null;
  bytesPerSecond: number | null;
  remainingSeconds: number | null;
}

interface CopyMoveJobFinishedPayload {
  jobId: string;
  cancelled: boolean;
  success: boolean;
  error: string | null;
  copiedCount?: number;
  retainedCopies?: number;
  failedCount?: number;
  skippedCount?: number;
  movedPaths?: FileOperationResult['moved_paths'];
  failures?: FailedItem[];
  missingSpace?: MissingSpace & {
    /** Nothing was written yet, so the job can run again without the check. */
    canIgnore: boolean;
  } | null;
  undo?: UndoRecord | null;
  /** Set when administrator rights could help with some of the failures. */
  administratorRetryId?: number | null;
}

/** What was done before the job failed or was cancelled. */
function partialSummary(payload: CopyMoveJobFinishedPayload, isMove: boolean) {
  const moved = payload.movedPaths?.length ?? 0;
  const copied = (isMove ? payload.retainedCopies : payload.copiedCount) ?? 0;
  if (!moved && !copied) return '';

  return [
    isMove ? i18n.global.t('notifications.movedNItems', moved) : '',
    copied ? i18n.global.t('notifications.copiedNItems', copied) : '',
  ].filter(Boolean).join(' · ');
}

export interface StartCopyMoveJobOptions {
  label: string;
  displayPath: string;
  follower?: MoveFollower;
}

function finishedPayloadToResult(payload: CopyMoveJobFinishedPayload): FileOperationResult {
  return {
    success: payload.success && !payload.cancelled,
    cancelled: payload.cancelled,
    error: payload.error ?? undefined,
    copied_count: payload.copiedCount,
    retained_copies: payload.retainedCopies,
    failed_count: payload.failedCount,
    skipped_count: payload.skippedCount,
    moved_paths: payload.movedPaths,
    fromStatusCenterJob: true,
  };
}

function toastCopyMoveSuccess(
  payload: CopyMoveJobFinishedPayload,
  operationType: 'copy' | 'move' | undefined,
  undoStep: HistoryStep | null,
) {
  const copied = payload.copiedCount ?? 0;
  const skipped = payload.skippedCount ?? 0;
  const isMove = operationType === 'move';

  if (copied === 0 && skipped > 0) {
    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          icon: SkipForwardIcon,
          title: i18n.global.t('notifications.skippedAll'),
          description: '',
        },
      },
      duration: 2500,
    });
    return;
  }

  const titleKey = isMove ? 'notifications.movedNItems' : 'notifications.copiedNItems';
  const title = i18n.global.t(titleKey, copied);
  const description
    = skipped > 0
      ? i18n.global.t('notifications.skippedCount', skipped)
      : '';

  useOperationHistoryStore().record(undoStep, {
    icon: isMove ? FolderInputIcon : CopyIcon,
    title,
    description,
    paths: isMove ? summarizeMovedPaths(payload.movedPaths ?? []) : undefined,
    duration: 2500,
  });
}

export const useCopyMoveJobsStore = defineStore('copy-move-jobs', () => {
  const eventUnlisteners = shallowRef<UnlistenFn[]>([]);
  const completionHandlers = new Map<
    string,
    {
      resolve: (result: FileOperationResult) => void;
      follower: StartCopyMoveJobOptions['follower'];
      involvedPaths: string[];
      start: (ignoreFreeSpace: boolean) => void;
    }
  >();

  async function ensureEventListeners() {
    if (eventUnlisteners.value.length > 0) {
      return;
    }

    const statusCenterStore = useStatusCenterStore();

    const progressUnlisten = await listen<CopyMoveJobProgressPayload>(
      'copy-move-job-progress',
      (event) => {
        const payload = event.payload;
        const existing = statusCenterStore.getOperation(payload.jobId);

        if (existing?.status === 'cancelling') {
          return;
        }

        statusCenterStore.updateOperation(payload.jobId, {
          status: 'in-progress',
          progress: payload.percent ?? undefined,
          message: payload.isRemovingSources
            ? i18n.global.t('statusCenter.removingOriginals')
            : payload.currentItem || i18n.global.t('statusCenter.preparing'),
          processedCount: payload.processedCount,
          totalCount: payload.totalCount ?? undefined,
          processedBytes: payload.processedBytes,
          totalBytes: payload.totalBytes ?? undefined,
          bytesPerSecond: payload.bytesPerSecond ?? undefined,
          remainingSeconds: payload.remainingSeconds ?? undefined,
        });
      },
    );

    const finishedUnlisten = await listen<CopyMoveJobFinishedPayload>(
      'copy-move-job-finished',
      (event) => {
        const payload = event.payload;
        const handlers = completionHandlers.get(payload.jobId);

        if (handlers && payload.missingSpace?.canIgnore) {
          statusCenterStore.updateOperation(payload.jobId, {
            status: 'pending',
            message: i18n.global.t('missingSpace.title'),
          });
          void useMissingSpaceStore().ask(payload.missingSpace).then((shouldContinue) => {
            if (shouldContinue && statusCenterStore.getOperation(payload.jobId)?.status === 'pending') {
              handlers.start(true);
              return;
            }

            completionHandlers.delete(payload.jobId);
            statusCenterStore.completeOperation(payload.jobId, 'cancelled');
            handlers.resolve(finishedPayloadToResult(payload));
          });
          return;
        }

        completionHandlers.delete(payload.jobId);
        const existingOp = statusCenterStore.getOperation(payload.jobId);

        if (!handlers) {
          if (
            existingOp
            && (
              existingOp.status === 'in-progress'
              || existingOp.status === 'pending'
              || existingOp.status === 'cancelling'
            )
          ) {
            statusCenterStore.removeOperation(payload.jobId);
          }

          return;
        }

        const isMove = existingOp?.type === 'move';
        const summary = payload.success ? '' : partialSummary(payload, isMove);
        const failedItems = explainFailures(payload.failures ?? [], payload.failedCount ?? 0);

        if (payload.administratorRetryId && existingOp) {
          offerAdministratorRetry(failedItems, payload.administratorRetryId, existingOp, handlers.involvedPaths);
        }

        const undoStep = createRecordStep(payload.undo, {
          title: payload.success
            ? i18n.global.t(
                isMove ? 'notifications.movedNItems' : 'notifications.copiedNItems',
                payload.copiedCount ?? 0,
              )
            : summary || existingOp?.label || '',
          follower: handlers.follower,
        });
        statusCenterStore.updateOperation(payload.jobId, { failedItems });

        if (payload.cancelled) {
          statusCenterStore.completeOperation(payload.jobId, 'cancelled', summary);

          // Something can be left even when no item was finished, like a part of a folder.
          if (summary || undoStep) {
            useOperationHistoryStore().record(undoStep, {
              title: i18n.global.t('statusCenter.operationStatusShort.cancelled'),
              description: summary,
              duration: 6000,
            });
          }

          handlers.resolve(finishedPayloadToResult(payload));
        }
        else if (payload.success) {
          statusCenterStore.completeOperation(payload.jobId, 'completed');
          const copyMoveKind: 'copy' | 'move' | undefined
            = existingOp?.type === 'copy' || existingOp?.type === 'move'
              ? existingOp.type
              : undefined;
          toastCopyMoveSuccess(payload, copyMoveKind, undoStep);
          handlers.resolve(finishedPayloadToResult(payload));
        }
        else {
          useOperationHistoryStore().record(undoStep);
          const fallbackTitle = isMove
            ? i18n.global.t('fileBrowser.moveFailed')
            : i18n.global.t('fileBrowser.copyFailed');
          const failureText = payload.missingSpace
            ? `${i18n.global.t('missingSpace.title')}: ${describeMissingSpace(payload.missingSpace)}`
            : describeFailedItems(failedItems, payload.error);
          reportFailure(payload.jobId, {
            title: fallbackTitle,
            error: [failureText || fallbackTitle, summary].filter(Boolean).join(' · '),
            paths: handlers.involvedPaths,
            failedItems,
          });
          handlers.resolve(finishedPayloadToResult(payload));
        }
      },
    );

    eventUnlisteners.value = [progressUnlisten, finishedUnlisten];
  }

  async function startJob(
    kind: 'copy' | 'move',
    sourcePaths: string[],
    destinationPath: string,
    conflictResolution: ConflictResolution | null,
    perPathResolutions: PathResolutionEntry[] | undefined,
    options: StartCopyMoveJobOptions,
  ): Promise<FileOperationResult> {
    await ensureEventListeners();
    const statusCenterStore = useStatusCenterStore();
    const jobId = uniqueId();

    return new Promise((resolve, reject) => {
      completionHandlers.set(jobId, {
        resolve,
        start,
        follower: options.follower,
        involvedPaths: [
          ...sourcePaths,
          ...sourcePaths.map(sourcePath => joinPath(destinationPath, basenameFromPath(sourcePath))),
        ],
      });
      statusCenterStore.addOperation({
        id: jobId,
        type: kind,
        status: 'in-progress',
        label: options.label,
        path: options.displayPath,
        message: i18n.global.t('statusCenter.preparing'),
        sourceDisplayName: sourceDisplayNameFromPaths(sourcePaths),
      });
      start(false);

      function start(ignoreFreeSpace: boolean) {
        invoke<string | null>('start_copy_move_job', {
          request: {
            kind,
            sourcePaths,
            destinationPath,
            conflictResolution,
            perPathResolutions: perPathResolutions
              ? perPathResolutions.map(entry => ({
                  destination_path: entry.destination_path,
                  destination_version: entry.destination_version,
                  resolution: entry.resolution,
                }))
              : null,
            jobId,
            ignoreFreeSpace,
          },
        }).then((sourceName) => {
          if (sourceName && sourcePaths.length === 1) {
            statusCenterStore.updateOperation(jobId, { sourceDisplayName: sourceName });
          }
        }).catch((error: unknown) => {
          completionHandlers.delete(jobId);
          statusCenterStore.removeOperation(jobId);
          reject(error);
        });
      }
    });
  }

  function reportFailure(jobId: string, failure: Parameters<typeof showOperationErrorToast>[0]) {
    useStatusCenterStore().completeOperation(jobId, 'error', failure.error ?? failure.title);
    showOperationErrorToast({
      ...failure,
      duration: 5000,
    });
  }

  function offerAdministratorRetry(
    failedItems: FailedItems,
    retryId: number,
    operation: Operation,
    involvedPaths: string[],
  ) {
    let isRunning = false;

    failedItems.retryAsAdministrator = () => {
      if (isRunning) {
        return;
      }

      isRunning = true;
      void retryAsAdministrator(retryId, operation, involvedPaths).then((wasTried) => {
        isRunning = false;

        if (wasTried) {
          useStatusCenterStore().updateOperation(operation.id, {
            failedItems: {
              ...failedItems,
              retryAsAdministrator: undefined,
            },
          });
        }
      });
    };
  }

  /** Returns false when the helper did not do its work, so the user can try once more. */
  async function retryAsAdministrator(
    retryId: number,
    failedOperation: Operation,
    involvedPaths: string[],
  ): Promise<boolean> {
    const statusCenterStore = useStatusCenterStore();
    const { type, label, path, sourceDisplayName } = failedOperation;
    const isMove = type === 'move';
    const title = i18n.global.t(isMove ? 'fileBrowser.moveFailed' : 'fileBrowser.copyFailed');
    const jobId = uniqueId();
    statusCenterStore.addOperation({
      id: jobId,
      type,
      status: 'in-progress',
      label,
      path,
      message: i18n.global.t('failedItems.waitingForAdministrator'),
      sourceDisplayName,
    });

    try {
      const payload = await invoke<CopyMoveJobFinishedPayload>('retry_as_administrator', {
        retryId,
        jobId,
      });
      const summary = payload.success ? '' : partialSummary(payload, isMove);
      const movedPaths = payload.movedPaths ?? [];

      if (payload.cancelled && payload.copiedCount == null) {
        // The user declined the prompt of Windows.
        statusCenterStore.removeOperation(jobId);
        return false;
      }

      if (movedPaths.length > 0) {
        await recordMovedPaths(movedPaths);
      }

      if (payload.cancelled) {
        statusCenterStore.completeOperation(jobId, 'cancelled', summary);
      }
      else if (payload.success) {
        statusCenterStore.completeOperation(jobId, 'completed');
        toastCopyMoveSuccess(payload, isMove ? 'move' : 'copy', null);
      }
      else {
        const failedItems = explainFailures(payload.failures ?? [], payload.failedCount ?? 0);
        statusCenterStore.updateOperation(jobId, { failedItems });
        reportFailure(jobId, {
          title,
          error: [describeFailedItems(failedItems, payload.error), summary].filter(Boolean).join(' · '),
          paths: involvedPaths,
          failedItems,
        });
      }

      return payload.copiedCount != null;
    }
    catch (error) {
      reportFailure(jobId, {
        title,
        error: String(error),
        paths: [],
      });
      return false;
    }
  }

  async function cancelJob(jobId: string) {
    await invoke<boolean>('cancel_copy_move_job', { jobId });
  }

  return {
    ensureEventListeners,
    startJob,
    cancelJob,
  };
});
