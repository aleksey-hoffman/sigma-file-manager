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
import { getParentDirectory, joinPath } from '@/utils/normalize-path';
import { describeMissingSpace } from '@/modules/status-center/describe-missing-space';
import type { FailedItem, FailedItems } from '@/stores/runtime/failed-items';
import { useMissingSpaceStore, type MissingSpace } from '@/stores/runtime/missing-space';
import {
  describeFailedItems,
  showOperationErrorToast,
  showOperationToast,
  type OperationToastPaths,
  type UndoAction,
} from '@/utils/operation-toast';
import type {
  ConflictResolution,
  FileOperationResult,
  MovedPathPair,
  PathResolutionEntry,
} from '@/stores/runtime/clipboard';
import { useStatusCenterStore } from './status-center';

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
}

function partialMoveSummary(payload: CopyMoveJobFinishedPayload) {
  const moved = payload.movedPaths?.length ?? 0;
  const copied = payload.retainedCopies ?? 0;
  if (!moved && !copied) return '';

  return [
    i18n.global.t('notifications.movedNItems', moved),
    copied ? i18n.global.t('notifications.copiedNItems', copied) : '',
  ].filter(Boolean).join(' · ');
}

export interface StartCopyMoveJobOptions {
  label: string;
  displayPath: string;
  expectedSources?: Record<string, string>;
  getUndo?: (movedPaths: MovedPathPair[]) => UndoAction | null;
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

export function getMovedPathsForToast(movedPaths: MovedPathPair[]): OperationToastPaths | undefined {
  if (movedPaths.length === 0) {
    return undefined;
  }

  const [firstMovedPath] = movedPaths;

  return {
    sources: movedPaths.map(movedPath => movedPath.displayFrom ?? movedPath.from),
    destination: movedPaths.length === 1
      ? firstMovedPath.to
      : getParentDirectory(firstMovedPath.to),
  };
}

function toastCopyMoveSuccess(
  payload: CopyMoveJobFinishedPayload,
  operationType: 'copy' | 'move' | undefined,
  getUndo: StartCopyMoveJobOptions['getUndo'],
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

  showOperationToast({
    icon: isMove ? FolderInputIcon : CopyIcon,
    title,
    description,
    paths: isMove ? getMovedPathsForToast(payload.movedPaths ?? []) : undefined,
    duration: 2500,
    undo: isMove ? getUndo?.(payload.movedPaths ?? []) : null,
  });
}

export const useCopyMoveJobsStore = defineStore('copy-move-jobs', () => {
  const eventUnlisteners = shallowRef<UnlistenFn[]>([]);
  const completionHandlers = new Map<
    string,
    {
      resolve: (result: FileOperationResult) => void;
      getUndo: StartCopyMoveJobOptions['getUndo'];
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

        const summary = existingOp?.type === 'move' ? partialMoveSummary(payload) : '';
        const failedItems: FailedItems = {
          items: payload.failures ?? [],
          count: payload.failedCount ?? 0,
        };
        statusCenterStore.updateOperation(payload.jobId, { failedItems });

        if (payload.cancelled) {
          statusCenterStore.completeOperation(payload.jobId, 'cancelled', summary);

          if (summary) {
            showOperationToast({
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
          toastCopyMoveSuccess(payload, copyMoveKind, handlers.getUndo);
          handlers.resolve(finishedPayloadToResult(payload));
        }
        else {
          const fallbackTitle = existingOp?.type === 'move'
            ? i18n.global.t('fileBrowser.moveFailed')
            : i18n.global.t('fileBrowser.copyFailed');
          const failureText = payload.missingSpace
            ? `${i18n.global.t('missingSpace.title')}: ${describeMissingSpace(payload.missingSpace)}`
            : describeFailedItems(failedItems, payload.error);
          const errorText = [failureText || fallbackTitle, summary].filter(Boolean).join(' · ');
          statusCenterStore.completeOperation(
            payload.jobId,
            'error',
            errorText,
          );
          showOperationErrorToast({
            title: fallbackTitle,
            error: errorText,
            paths: handlers.involvedPaths,
            failedItems,
            duration: 5000,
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
        getUndo: options.getUndo,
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
            expectedSources: options.expectedSources,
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

  async function cancelJob(jobId: string) {
    await invoke<boolean>('cancel_copy_move_job', { jobId });
  }

  return {
    ensureEventListeners,
    startJob,
    cancelJob,
  };
});
