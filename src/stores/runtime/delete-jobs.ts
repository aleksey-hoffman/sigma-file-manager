// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { Trash2Icon } from '@lucide/vue';
import { shallowRef } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { i18n } from '@/localization';
import type { FailedItem, FailedItems } from '@/stores/runtime/failed-items';
import {
  describeFailedItems,
  showOperationErrorToast,
  showOperationToast,
  type UndoAction,
} from '@/utils/operation-toast';
import { listRecycleBinUnavailablePaths } from '@/utils/recycle-bin-delete';
import uniqueId from '@/utils/unique-id';
import { sourceDisplayNameFromPaths } from '@/utils/source-display-name';
import { useStatusCenterStore } from './status-center';

const TRASH_CHECK_INDICATOR_DELAY_MS = 300;

interface DeleteJobProgressPayload {
  jobId: string;
  percent: number;
  detail: string;
  processedCount?: number | null;
  totalCount?: number | null;
}

interface DeleteJobFinishedPayload {
  jobId: string;
  success: boolean;
  cancelled: boolean;
  useTrash: boolean;
  error: string | null;
  deletedPaths: string[];
  failedCount: number;
  failures: FailedItem[];
}

export interface DeleteJobResult {
  success: boolean;
  cancelled: boolean;
  error: string | null;
  deletedPaths: string[];
}

export interface StartDeleteJobOptions {
  label: string;
  displayPath: string;
  getUndo?: (trashedPaths: string[]) => UndoAction | null;
}

interface JobRequest {
  command: string;
  args: Record<string, unknown>;
  useTrash: boolean;
  /** The files that the unlock dialog offers to close when the job fails. */
  paths: string[];
  sourceDisplayName: string;
}

function toastDeleteSuccess(
  payload: DeleteJobFinishedPayload,
  getUndo: StartDeleteJobOptions['getUndo'],
) {
  const deletedCount = payload.deletedPaths.length;
  const titleKey = payload.useTrash
    ? 'notifications.trashedNItems'
    : 'notifications.deletedNItems';

  showOperationToast({
    icon: Trash2Icon,
    title: i18n.global.t(titleKey, deletedCount),
    paths: { sources: payload.deletedPaths },
    duration: 2500,
    undo: payload.useTrash ? getUndo?.(payload.deletedPaths) : null,
  });
}

export const useDeleteJobsStore = defineStore('delete-jobs', () => {
  const eventUnlisteners = shallowRef<UnlistenFn[]>([]);
  const registrations = new Map<string, Promise<void>>();
  const trashCheckIds = new Set<string>();
  const completionHandlers = new Map<
    string,
    {
      resolve: (result: DeleteJobResult) => void;
      getUndo: StartDeleteJobOptions['getUndo'];
      paths: string[];
    }
  >();

  async function ensureEventListeners() {
    if (eventUnlisteners.value.length > 0) {
      return;
    }

    const statusCenterStore = useStatusCenterStore();

    const progressUnlisten = await listen<DeleteJobProgressPayload>(
      'delete-job-progress',
      (event) => {
        const payload = event.payload;
        const existing = statusCenterStore.getOperation(payload.jobId);

        if (existing?.status === 'cancelling') {
          return;
        }

        statusCenterStore.updateOperation(payload.jobId, {
          status: 'in-progress',
          progress: payload.percent,
          message: payload.detail,
          processedCount: payload.processedCount ?? undefined,
          totalCount: payload.totalCount ?? undefined,
        });
      },
    );

    const finishedUnlisten = await listen<DeleteJobFinishedPayload>(
      'delete-job-finished',
      (event) => {
        const payload = event.payload;
        const handlers = completionHandlers.get(payload.jobId);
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

        if (payload.cancelled) {
          statusCenterStore.completeOperation(payload.jobId, 'cancelled');
          handlers.resolve({
            success: false,
            cancelled: true,
            error: null,
            deletedPaths: payload.deletedPaths,
          });
        }
        else if (payload.success) {
          statusCenterStore.completeOperation(payload.jobId, 'completed');
          toastDeleteSuccess(payload, handlers.getUndo);
          handlers.resolve({
            success: true,
            cancelled: false,
            error: null,
            deletedPaths: payload.deletedPaths,
          });
        }
        else {
          const fallbackError = payload.useTrash
            ? i18n.global.t('notifications.errorTrashItems')
            : i18n.global.t('notifications.errorDeleteItems');
          const failedItems: FailedItems = {
            items: payload.failures,
            count: payload.failedCount,
          };
          const failureText = describeFailedItems(failedItems, payload.error);
          const errorText = failureText || fallbackError;
          statusCenterStore.updateOperation(payload.jobId, { failedItems });
          statusCenterStore.completeOperation(
            payload.jobId,
            'error',
            errorText,
          );
          showOperationErrorToast({
            title: fallbackError,
            error: failureText,
            paths: handlers.paths,
            failedItems,
            duration: 5000,
          });
          handlers.resolve({
            success: false,
            cancelled: false,
            error: errorText,
            deletedPaths: payload.deletedPaths,
          });
        }
      },
    );

    eventUnlisteners.value = [progressUnlisten, finishedUnlisten];
  }

  async function runJob(request: JobRequest, options: StartDeleteJobOptions): Promise<DeleteJobResult> {
    await ensureEventListeners();
    const statusCenterStore = useStatusCenterStore();
    const jobId = uniqueId();

    return new Promise((resolve, reject) => {
      completionHandlers.set(jobId, {
        resolve,
        getUndo: options.getUndo,
        paths: request.paths,
      });
      statusCenterStore.addOperation({
        id: jobId,
        type: request.useTrash ? 'deleteTrash' : 'deletePermanent',
        status: 'in-progress',
        label: options.label,
        path: options.displayPath,
        progress: 0,
        sourceDisplayName: request.sourceDisplayName,
      });

      const registration = invoke<void>(request.command, {
        ...request.args,
        jobId,
      });

      registrations.set(jobId, registration);
      registration.finally(() => registrations.delete(jobId)).catch((error: unknown) => {
        completionHandlers.delete(jobId);
        statusCenterStore.removeOperation(jobId);
        reject(error);
      });
    });
  }

  function startJob(
    paths: string[],
    useTrash: boolean,
    options: StartDeleteJobOptions,
  ): Promise<DeleteJobResult> {
    return runJob({
      command: 'start_delete_job',
      args: {
        paths,
        useTrash,
      },
      useTrash,
      paths,
      sourceDisplayName: sourceDisplayNameFromPaths(paths),
    }, options);
  }

  /** Deletes items that are already in the recycle bin. Without `itemIds` it empties the bin. */
  function startRecycleBinJob(
    itemIds: string[] | null,
    source: Pick<JobRequest, 'paths' | 'sourceDisplayName'>,
    options: StartDeleteJobOptions,
  ): Promise<DeleteJobResult> {
    return runJob({
      ...source,
      command: 'start_recycle_bin_delete_job',
      args: { itemIds },
      useTrash: false,
    }, options);
  }

  /** Returns null when the user cancels the check. */
  async function checkTrash(paths: string[]): Promise<string[] | null> {
    const statusCenterStore = useStatusCenterStore();
    const checkId = uniqueId();
    trashCheckIds.add(checkId);
    const indicatorTimer = setTimeout(() => {
      statusCenterStore.addOperation({
        id: checkId,
        type: 'deleteTrash',
        status: 'pending',
        label: i18n.global.t('notifications.trashingItems'),
        path: '',
        message: i18n.global.t('statusCenter.preparing'),
        sourceDisplayName: sourceDisplayNameFromPaths(paths),
      });
    }, TRASH_CHECK_INDICATOR_DELAY_MS);

    try {
      const unavailablePaths = await listRecycleBinUnavailablePaths(paths);
      return trashCheckIds.has(checkId) ? unavailablePaths : null;
    }
    catch (error) {
      if (!trashCheckIds.has(checkId)) return null;
      throw error;
    }
    finally {
      clearTimeout(indicatorTimer);
      trashCheckIds.delete(checkId);
      statusCenterStore.removeOperation(checkId);
    }
  }

  async function cancelJob(jobId: string) {
    if (trashCheckIds.delete(jobId)) {
      return true;
    }

    await registrations.get(jobId);
    return invoke<boolean>('cancel_delete_job', { jobId });
  }

  return {
    ensureEventListeners,
    startJob,
    startRecycleBinJob,
    checkTrash,
    cancelJob,
  };
});
