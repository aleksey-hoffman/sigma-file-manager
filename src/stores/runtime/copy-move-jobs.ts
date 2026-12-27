// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { CopyIcon, FolderInputIcon, SkipForwardIcon } from '@lucide/vue';
import { markRaw, shallowRef, watch } from 'vue';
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
  ConflictItem,
  ConflictResolution,
  FileOperationResult,
  PathResolutionEntry,
} from '@/stores/runtime/clipboard';
import { recordTransferResult } from '@/composables/record-transfer-result';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useInterruptedTransfersStore } from '@/stores/runtime/interrupted-transfers';
import { useTransferReviewStore } from '@/stores/runtime/transfer-review';
import { useStatusCenterStore, type Operation } from './status-center';

const BYTES_PER_MEGABYTE = 1024 * 1024;

interface CopyMoveJobProgressPayload {
  jobId: string;
  percent: number | null;
  currentItem: string;
  isRemovingSources: boolean;
  isPaused: boolean;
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
  /** Came up while the job waited for its turn. Nothing was written yet. */
  newConflicts?: ConflictItem[];
  /** A drive is gone, and the transfer can go on when it is back. */
  isInterrupted?: boolean;
  undo?: UndoRecord | null;
  /** Set when administrator rights could help with some of the failures. */
  administratorRetryId?: number | null;
}

interface CopyMoveQueuePayload {
  version: number;
  jobs: {
    jobId: string;
    state: JobState;
  }[];
}

/** A held job was paused before its turn. */
type JobState = 'waiting' | 'held' | 'running' | 'paused';

interface ActiveJob {
  jobId: string;
  state: JobState;
  kind: 'copy' | 'move' | 'rename' | 'undo';
  sourcePaths: string[];
  destinationPath: string;
}

export interface JobRequest {
  kind: 'copy' | 'move';
  sourcePaths: string[];
  destinationPath: string;
  conflictResolution: ConflictResolution | null;
  perPathResolutions: PathResolutionEntry[] | null;
  ignoreFreeSpace?: boolean;
  /** The job already had its turn and only stopped for a question. */
  isAnswered?: boolean;
  /** Goes on with the interrupted transfer that has this id. */
  resumeId?: string | null;
}

interface JobHandlers {
  request?: JobRequest;
  resolve: (result: FileOperationResult) => void;
  reject: (error: unknown) => void;
  follower?: MoveFollower;
  involvedPaths: string[];
}

function isWaitingState(state: JobState) {
  return state === 'waiting' || state === 'held';
}

function getInvolvedPaths(sourcePaths: string[], destinationPath: string) {
  return [
    ...sourcePaths,
    ...sourcePaths.map(sourcePath => joinPath(destinationPath, basenameFromPath(sourcePath))),
  ];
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
  resumeId?: string | null;
  ignoreFreeSpace?: boolean;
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
  const completionHandlers = new Map<string, JobHandlers>();
  let queueVersion = 0;

  function applyQueue({ version, jobs }: CopyMoveQueuePayload) {
    // Events can overtake each other.
    if (version <= queueVersion) {
      return;
    }

    queueVersion = version;
    const waitingIds = jobs.filter(job => isWaitingState(job.state)).map(job => job.jobId);

    for (const job of jobs) {
      applyJobState(job.jobId, job.state, waitingIds.indexOf(job.jobId));
    }
  }

  function applyJobState(jobId: string, state: JobState, waitingIndex: number) {
    const statusCenterStore = useStatusCenterStore();
    const operation = statusCenterStore.getOperation(jobId);

    if (!operation || operation.status === 'cancelling') {
      return;
    }

    const hasJustStarted = operation.queuePosition !== undefined && !isWaitingState(state);
    statusCenterStore.updateOperation(jobId, {
      status: state === 'waiting' ? 'pending' : state === 'running' ? 'in-progress' : 'paused',
      queuePosition: waitingIndex >= 0 ? waitingIndex : undefined,
      ...(waitingIndex >= 0 && { message: state === 'waiting' ? i18n.global.t('transferQueue.waitingForDrive') : '' }),
      ...(hasJustStarted && { message: i18n.global.t('statusCenter.preparing') }),
      ...(state !== 'running' && {
        bytesPerSecond: undefined,
        remainingSeconds: undefined,
      }),
    });
  }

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
          status: payload.isPaused ? 'paused' : 'in-progress',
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

        statusCenterStore.updateOperation(payload.jobId, { queuePosition: undefined });

        if (handlers?.request && payload.newConflicts?.length) {
          void reviewNewConflicts(payload, handlers, handlers.request);
          return;
        }

        if (handlers?.request && payload.missingSpace?.canIgnore) {
          statusCenterStore.updateOperation(payload.jobId, {
            status: 'pending',
            message: i18n.global.t('missingSpace.title'),
          });
          const { request } = handlers;
          void useMissingSpaceStore().ask(payload.jobId, payload.missingSpace).then((shouldContinue) => {
            continueAfterQuestion(payload, handlers, shouldContinue
              ? {
                  ...request,
                  ignoreFreeSpace: true,
                }
              : null);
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
          const errorText = [failureText || fallbackTitle, summary].filter(Boolean).join(' · ');
          reportFailure(payload.jobId, {
            title: payload.isInterrupted
              ? i18n.global.t(isMove
                  ? 'interruptedTransfers.moveInterrupted'
                  : 'interruptedTransfers.copyInterrupted')
              : fallbackTitle,
            error: errorText,
            paths: handlers.involvedPaths,
            failedItems,
          });

          if (payload.isInterrupted) {
            // It is listed with the other transfers that can go on.
            statusCenterStore.removeOperation(payload.jobId);
            void useInterruptedTransfersStore().refresh();
          }

          handlers.resolve(finishedPayloadToResult(payload));
        }
      },
    );

    const queueUnlisten = await listen<CopyMoveQueuePayload>(
      'copy-move-queue-changed',
      event => applyQueue(event.payload),
    );

    eventUnlisteners.value = [progressUnlisten, finishedUnlisten, queueUnlisten];
  }

  /** Runs the job again with the answer, unless it was cancelled while the question was open. */
  function continueAfterQuestion(
    payload: CopyMoveJobFinishedPayload,
    handlers: JobHandlers,
    request: JobRequest | null,
  ) {
    const statusCenterStore = useStatusCenterStore();

    if (request && statusCenterStore.getOperation(payload.jobId)?.status === 'pending') {
      statusCenterStore.updateOperation(payload.jobId, {
        status: 'in-progress',
        message: i18n.global.t('statusCenter.preparing'),
      });
      startRequest(payload.jobId, handlers, {
        ...request,
        isAnswered: true,
      });
      return;
    }

    completionHandlers.delete(payload.jobId);
    statusCenterStore.completeOperation(payload.jobId, 'cancelled');
    handlers.resolve({
      ...finishedPayloadToResult(payload),
      cancelled: true,
    });
  }

  async function reviewNewConflicts(
    payload: CopyMoveJobFinishedPayload,
    handlers: JobHandlers,
    request: JobRequest,
  ) {
    const conflicts = payload.newConflicts ?? [];
    useStatusCenterStore().updateOperation(payload.jobId, {
      status: 'pending',
      message: i18n.global.t('transferQueue.needsAnswer'),
    });
    const answer = await useTransferReviewStore().ask({
      jobId: payload.jobId,
      operationType: request.kind,
      conflicts,
    });
    const reviewedPaths = new Set(conflicts.map(conflict => conflict.destination_path));
    const earlierAnswers = request.perPathResolutions?.filter(
      entry => !reviewedPaths.has(entry.destination_path),
    ) ?? [];

    continueAfterQuestion(payload, handlers, answer && {
      ...request,
      conflictResolution: null,
      perPathResolutions: [...earlierAnswers, ...answer.perPathResolutions],
    });
  }

  function startRequest(jobId: string, handlers: JobHandlers, request: JobRequest) {
    const statusCenterStore = useStatusCenterStore();
    handlers.request = request;

    invoke<string | null>('start_copy_move_job', {
      request: {
        ...request,
        jobId,
      },
    }).then((sourceName) => {
      if (sourceName && request.sourcePaths.length === 1) {
        statusCenterStore.updateOperation(jobId, { sourceDisplayName: sourceName });
      }
    }).catch((error: unknown) => {
      completionHandlers.delete(jobId);
      statusCenterStore.removeOperation(jobId);
      handlers.reject(error);
    });
  }

  /** The window was loaded again while transfers were running. */
  async function showRunningJobs() {
    await ensureEventListeners();
    const statusCenterStore = useStatusCenterStore();
    const jobs = await invoke<ActiveJob[]>('list_copy_move_jobs');
    const waitingIds = jobs.filter(job => isWaitingState(job.state)).map(job => job.jobId);

    for (const job of jobs) {
      if (statusCenterStore.getOperation(job.jobId)) {
        continue;
      }

      const { kind, sourcePaths, destinationPath } = job;
      const isTransfer = kind === 'copy' || kind === 'move';
      statusCenterStore.addOperation({
        id: job.jobId,
        type: kind,
        status: 'in-progress',
        label: i18n.global.t(`statusCenter.operationTypeShort.${kind}`),
        path: basenameFromPath(destinationPath),
        message: i18n.global.t('statusCenter.preparing'),
        sourceDisplayName: isTransfer ? sourceDisplayNameFromPaths(sourcePaths) : undefined,
        isPausable: true,
      });
      applyJobState(job.jobId, job.state, waitingIds.indexOf(job.jobId));

      if (isTransfer) {
        completionHandlers.set(job.jobId, {
          resolve: result => void recordTransferResult(sourcePaths, destinationPath, kind === 'move', result),
          reject: () => {},
          involvedPaths: getInvolvedPaths(sourcePaths, destinationPath),
        });
      }
    }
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
      const handlers: JobHandlers = {
        resolve,
        reject,
        follower: options.follower,
        involvedPaths: getInvolvedPaths(sourcePaths, destinationPath),
      };
      completionHandlers.set(jobId, handlers);
      statusCenterStore.addOperation({
        id: jobId,
        type: kind,
        status: 'in-progress',
        label: options.label,
        path: options.displayPath,
        message: i18n.global.t('statusCenter.preparing'),
        sourceDisplayName: sourceDisplayNameFromPaths(sourcePaths),
        isPausable: true,
      });
      startRequest(jobId, handlers, {
        kind,
        sourcePaths,
        destinationPath,
        conflictResolution,
        perPathResolutions: perPathResolutions ?? null,
        ignoreFreeSpace: options.ignoreFreeSpace,
        resumeId: options.resumeId,
      });
    });
  }

  /** Goes on with a transfer that an earlier run of the app did not finish. */
  async function continueJob(request: JobRequest) {
    const { kind, sourcePaths, destinationPath, conflictResolution, perPathResolutions } = request;
    const result = await startJob(kind, sourcePaths, destinationPath, conflictResolution, perPathResolutions ?? undefined, {
      label: i18n.global.t(`statusCenter.operationTypeShort.${kind}`),
      displayPath: basenameFromPath(destinationPath),
      resumeId: request.resumeId,
      ignoreFreeSpace: request.ignoreFreeSpace,
    });
    await recordTransferResult(sourcePaths, destinationPath, kind === 'move', result);
    return result;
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
    const isRunning = await invoke<boolean>('cancel_copy_move_job', { jobId });

    if (!isRunning) {
      useMissingSpaceStore().withdraw(jobId);
      useTransferReviewStore().withdraw(jobId);
    }
  }

  async function setJobsPaused(jobIds: string[], isPaused: boolean) {
    await invoke('set_copy_move_jobs_paused', {
      jobIds,
      isPaused,
    });
  }

  async function moveQueuedJob(jobId: string, isUp: boolean) {
    await invoke('move_queued_copy_move_job', {
      jobId,
      isUp,
    });
  }

  async function startQueuedJob(jobId: string) {
    await invoke('start_queued_copy_move_job', { jobId });
  }

  /** Passes the settings on, now and whenever they change. */
  function followSettings() {
    const userSettingsStore = useUserSettingsStore();

    watch(() => userSettingsStore.userSettings.transfers, ({ isQueueEnabled, isSpeedLimited, speedLimit }) => {
      void invoke('configure_transfers', {
        isQueueEnabled,
        speedLimitBytesPerSecond: isSpeedLimited ? Math.round(speedLimit * BYTES_PER_MEGABYTE) : 0,
      });
    }, {
      deep: true,
      immediate: true,
    });
  }

  return {
    ensureEventListeners,
    showRunningJobs,
    followSettings,
    startJob,
    continueJob,
    cancelJob,
    setJobsPaused,
    moveQueuedJob,
    startQueuedJob,
  };
});
