<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, type Component } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  ActivityIcon,
  BanIcon,
  CheckIcon,
  ChevronDownIcon,
  ChevronUpIcon,
  ClockIcon,
  LoaderCircleIcon,
  PauseIcon,
  PlayIcon,
  XIcon,
} from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useCopyMoveJobsStore } from '@/stores/runtime/copy-move-jobs';
import {
  isActiveOperationStatus, useStatusCenterStore, type Operation, type OperationStatus, type OperationType,
} from '@/stores/runtime/status-center';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { useFailedItemsStore } from '@/stores/runtime/failed-items';
import { formatBytes } from '@/modules/navigator/components/file-browser/utils';
import { formatRemainingTime } from '@/utils/date-time';
import { useCancelOperation } from './use-cancel-operation';

interface Props {
  operation: Operation;
}

const props = defineProps<Props>();

const { t, locale } = useI18n();
const statusCenterStore = useStatusCenterStore();
const dirSizesStore = useDirSizesStore();
const copyMoveJobsStore = useCopyMoveJobsStore();
const failedItemsStore = useFailedItemsStore();
const { cancelOperation } = useCancelOperation();

const isTransfer = computed(() => ['copy', 'move', 'rename', 'undo', 'redo'].includes(props.operation.type));

const isActive = computed(() => isActiveOperationStatus(props.operation.status));
const isCancelling = computed(() => props.operation.status === 'cancelling');
const isPaused = computed(() => props.operation.status === 'paused');
const isQueued = computed(() => props.operation.queuePosition !== undefined);
const isWaitingForDrive = computed(() => isQueued.value && !isPaused.value);

type RowAction = {
  key: string;
  label: string;
  icon: Component;
  isDisabled?: boolean;
  run: () => unknown;
};

const actions = computed<RowAction[]>(() => {
  const { id, status, queuePosition } = props.operation;

  if (!isActive.value) {
    return [{
      key: 'dismiss',
      label: t('common.close'),
      icon: XIcon,
      run: () => statusCenterStore.removeOperation(id),
    }];
  }

  if (isCancelling.value) {
    return [];
  }

  const rowActions: RowAction[] = [];

  if (queuePosition !== undefined) {
    rowActions.push({
      key: 'up',
      label: t('transferQueue.moveUp'),
      icon: ChevronUpIcon,
      isDisabled: queuePosition === 0,
      run: () => copyMoveJobsStore.moveQueuedJob(id, true),
    }, {
      key: 'down',
      label: t('transferQueue.moveDown'),
      icon: ChevronDownIcon,
      isDisabled: queuePosition === statusCenterStore.queuedOperations.length - 1,
      run: () => copyMoveJobsStore.moveQueuedJob(id, false),
    });
  }

  if (isPaused.value) {
    rowActions.push({
      key: 'pause',
      label: t('transferQueue.resume'),
      icon: PlayIcon,
      run: () => copyMoveJobsStore.setJobsPaused([id], false),
    });
  }
  else if (isQueued.value) {
    rowActions.push({
      key: 'start',
      label: t('transferQueue.startNow'),
      icon: PlayIcon,
      run: () => copyMoveJobsStore.startQueuedJob(id),
    });
  }
  else if (props.operation.isPausable && status === 'in-progress') {
    rowActions.push({
      key: 'pause',
      label: t('transferQueue.pause'),
      icon: PauseIcon,
      run: () => copyMoveJobsStore.setJobsPaused([id], true),
    });
  }

  rowActions.push({
    key: 'cancel',
    label: t('common.cancel'),
    icon: BanIcon,
    run: () => cancelOperation(props.operation),
  });
  return rowActions;
});

function operationTypeShortKey(type: OperationType): string {
  if (type === 'deleteTrash') {
    return 'trash';
  }

  if (type === 'dir-size') {
    return 'dirSize';
  }

  return type;
}

function operationStatusShortKey(status: OperationStatus): string {
  if (status === 'in-progress') {
    return 'inProgress';
  }

  return status;
}

const statusLabel = computed(() => {
  if (isPaused.value) {
    return t('transferQueue.paused');
  }

  if (isWaitingForDrive.value) {
    return t('transferQueue.waiting');
  }

  return t(`statusCenter.operationStatusShort.${operationStatusShortKey(props.operation.status)}`);
});

const operationSummaryLine = computed(() =>
  t('statusCenter.operationSummary', {
    operationType: t(`statusCenter.operationTypeShort.${operationTypeShortKey(props.operation.type)}`),
    operationStatus: statusLabel.value,
  }),
);

const showProgressBar = computed(() =>
  props.operation.progress != null && isActive.value,
);

const statusIcon = computed(() => {
  if (isWaitingForDrive.value) {
    return ClockIcon;
  }

  switch (props.operation.status) {
    case 'paused':
      return PauseIcon;
    case 'in-progress':
    case 'pending':
    case 'cancelling':
      return LoaderCircleIcon;
    case 'completed':
      return CheckIcon;
    case 'cancelled':
    case 'error':
      return BanIcon;
    default:
      return ActivityIcon;
  }
});

const operationLabel = computed(() => {
  if (
    isTransfer.value
    || props.operation.type === 'deleteTrash'
    || props.operation.type === 'deletePermanent'
  ) {
    return primaryLabelForTransferOperation(props.operation);
  }

  if (props.operation.type === 'archive') {
    return props.operation.label;
  }

  return formatPath(props.operation.path);
});

const operationDetails = computed(() => buildOperationDetails(props.operation));

function formatPath(path: string): string {
  const parts = path.split(/[/\\]/);
  return parts[parts.length - 1] || path;
}

function primaryLabelForTransferOperation(operation: Operation): string {
  const source = operation.sourceDisplayName?.trim();

  if (source) {
    return source;
  }

  const pathHint = operation.path?.trim();

  if (pathHint) {
    return pathHint;
  }

  return operation.label;
}

function transferOperationLocationSubtitle(operation: Operation): string {
  const primary = primaryLabelForTransferOperation(operation);
  const pathHint = operation.path?.trim() ?? '';

  if (pathHint && pathHint !== primary) {
    return pathHint;
  }

  return '';
}

function formatItemCountLine(processed: number | undefined, total: number | undefined): string | null {
  if (processed === undefined && total === undefined) {
    return null;
  }

  if (processed !== undefined && total !== undefined) {
    return `${processed.toLocaleString()} / ${total.toLocaleString()}`;
  }

  if (processed !== undefined) {
    return `${processed.toLocaleString()} / …`;
  }

  return null;
}

function transferProgressSegments(operation: Operation): string[] {
  const segments: string[] = [];
  const itemCountLine = formatItemCountLine(operation.processedCount, operation.totalCount);

  if (operation.progress != null) {
    segments.push(`${operation.progress}%`);
  }

  if (operation.totalBytes) {
    segments.push(`${formatBytes(operation.processedBytes ?? 0)} / ${formatBytes(operation.totalBytes)}`);
  }
  else if (operation.processedBytes) {
    segments.push(formatBytes(operation.processedBytes));
  }

  if (operation.bytesPerSecond) {
    segments.push(t('statusCenter.speed', { size: formatBytes(operation.bytesPerSecond) }));
  }

  if (itemCountLine && operation.totalCount !== 1) {
    segments.push(itemCountLine);
  }

  return segments;
}

const secondaryDetails = computed(() => {
  const { operation } = props;

  if (!isActive.value || !isTransfer.value) {
    return '';
  }

  return [
    operation.remainingSeconds == null
      ? ''
      : t('statusCenter.timeLeft', { time: formatRemainingTime(operation.remainingSeconds, locale.value) }),
    operation.message === operation.sourceDisplayName ? '' : operation.message,
  ].filter(Boolean).join(' · ');
});

const canShowFailedItems = computed(() => (props.operation.failedItems?.count ?? 0) > 1);

function showFailedItems() {
  if (props.operation.failedItems) {
    statusCenterStore.close();
    failedItemsStore.open(props.operation.failedItems);
  }
}

function isRedundantDeleteProgressMessage(
  sourceDisplayName: string,
  currentItemMessage: string,
): boolean {
  if (!currentItemMessage) {
    return true;
  }

  if (currentItemMessage === sourceDisplayName) {
    return true;
  }

  if (sourceDisplayName.startsWith(`${currentItemMessage} (`)) {
    return true;
  }

  return false;
}

function buildOperationDetails(operation: Operation): string {
  if (operation.type === 'dir-size') {
    if (operation.status === 'error') {
      return formatPath(operation.path);
    }

    const sizeInfo = dirSizesStore.getSize(operation.path);

    if (sizeInfo && sizeInfo.size > 0) {
      return formatBytes(sizeInfo.size);
    }

    return '';
  }

  if (isTransfer.value) {
    if (operation.status === 'error') {
      const primary = primaryLabelForTransferOperation(operation);
      const pathHint = operation.path?.trim() ?? '';

      if (pathHint && pathHint !== primary) {
        return pathHint;
      }

      return '';
    }

    if (isActive.value) {
      const segments = transferProgressSegments(operation);

      if (segments.length > 0) {
        return segments.join(' · ');
      }
    }

    return transferOperationLocationSubtitle(operation);
  }

  if (operation.type === 'deleteTrash' || operation.type === 'deletePermanent') {
    if (operation.status === 'error') {
      const primary = primaryLabelForTransferOperation(operation);
      const pathHint = operation.path?.trim() ?? '';

      if (pathHint && pathHint !== primary) {
        return pathHint;
      }

      return '';
    }

    if (isActive.value) {
      const sourceName = operation.sourceDisplayName ?? '';
      const segments: string[] = [];

      if (operation.progress != null) {
        segments.push(`${operation.progress}%`);
      }

      const itemCountLine = formatItemCountLine(operation.processedCount, operation.totalCount);

      if (itemCountLine) {
        segments.push(itemCountLine);
      }

      if (
        operation.message
        && !isRedundantDeleteProgressMessage(sourceName, operation.message)
      ) {
        segments.push(operation.message);
      }

      if (segments.length > 0) {
        return segments.join(' · ');
      }
    }

    return transferOperationLocationSubtitle(operation);
  }

  if (operation.type === 'archive') {
    const pathLeaf = formatPath(operation.path);
    const label = operation.label?.trim() ?? '';

    if (operation.status === 'error') {
      return pathLeaf;
    }

    if (isActive.value) {
      const segments: string[] = [];

      if (operation.progress != null) {
        segments.push(`${operation.progress}%`);
      }

      const itemCountLine = formatItemCountLine(operation.processedCount, operation.totalCount);

      if (itemCountLine) {
        segments.push(itemCountLine);
      }

      if (operation.message) {
        segments.push(operation.message);
      }

      if (segments.length > 0) {
        return `${pathLeaf} · ${segments.join(' · ')}`;
      }

      return pathLeaf;
    }

    if (pathLeaf && pathLeaf !== label) {
      return pathLeaf;
    }

    return '';
  }

  return operation.message || '';
}

</script>

<template>
  <div
    class="status-center-operation-row"
    :class="`status-center-operation-row--${operation.status}`"
  >
    <div class="status-center-operation-row__status-icon">
      <component
        :is="statusIcon"
        :size="14"
        :class="{
          'status-center-operation-row__spinner': isActive && !isPaused && !isWaitingForDrive,
          'status-center-operation-row__idle': isPaused || isWaitingForDrive,
          'status-center-operation-row__check': operation.status === 'completed',
          'status-center-operation-row__error':
            operation.status === 'cancelled' || operation.status === 'error',
        }"
      />
    </div>

    <div class="status-center-operation-row__info">
      <div class="status-center-operation-row__meta-line">
        {{ operationSummaryLine }}
      </div>
      <div class="status-center-operation-row__label-line">
        <span class="status-center-operation-row__label">{{ operationLabel }}</span>
      </div>

      <div
        v-if="showProgressBar"
        class="status-center-operation-row__progress"
      >
        <div
          class="status-center-operation-row__progress-bar"
          :style="{ width: `${Math.min(100, Math.max(0, operation.progress ?? 0))}%` }"
        />
      </div>

      <span
        v-if="operationDetails"
        class="status-center-operation-row__details"
      >
        {{ operationDetails }}
      </span>
      <span
        v-if="secondaryDetails"
        class="status-center-operation-row__details"
        :class="{ 'status-center-operation-row__details--wrapping': isQueued }"
      >
        {{ secondaryDetails }}
      </span>

      <span
        v-if="(operation.status === 'error' || operation.status === 'cancelled') && operation.message"
        class="status-center-operation-row__error-message"
      >
        {{ operation.message }}
      </span>
      <Button
        v-if="canShowFailedItems"
        variant="link"
        class="status-center-operation-row__failed-items"
        @click="showFailedItems"
      >
        {{ t('failedItems.show') }}
      </Button>
      <Button
        v-if="operation.failedItems?.retryAsAdministrator"
        variant="link"
        class="status-center-operation-row__failed-items"
        @click="operation.failedItems.retryAsAdministrator"
      >
        {{ t('failedItems.retryAsAdministrator') }}
      </Button>
    </div>

    <div class="status-center-operation-row__actions">
      <Tooltip
        v-for="action in actions"
        :key="action.key"
      >
        <TooltipTrigger as-child>
          <Button
            variant="ghost"
            class="status-center-operation-row__action"
            :class="{ 'status-center-operation-row__action--destructive': action.key === 'cancel' }"
            :aria-label="action.label"
            :disabled="action.isDisabled"
            @click="action.run"
          >
            <component
              :is="action.icon"
              :size="12"
            />
          </Button>
        </TooltipTrigger>
        <TooltipContent>{{ action.label }}</TooltipContent>
      </Tooltip>
    </div>
  </div>
</template>

<style scoped>
.status-center-operation-row {
  display: flex;
  align-items: center;
  padding: 6px 8px;
  border-radius: 5px;
  background: hsl(var(--muted) / 30%);
  gap: 8px;
  transition: background var(--motion-quick) var(--motion-ease);
}

.status-center-operation-row:hover {
  background: hsl(var(--muted) / 50%);
}

.status-center-operation-row--completed {
  opacity: 0.7;
}

.status-center-operation-row--cancelled,
.status-center-operation-row--error {
  opacity: 0.6;
}

.status-center-operation-row__status-icon {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
}

.status-center-operation-row__spinner {
  animation: spin 1s linear infinite;
  color: hsl(var(--primary));
}

.status-center-operation-row__idle {
  color: hsl(var(--muted-foreground));
}

.status-center-operation-row__check {
  color: hsl(var(--success, 142 76% 36%));
}

.status-center-operation-row__error {
  color: hsl(var(--muted-foreground));
}

.status-center-operation-row__info {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 3px;
}

.status-center-operation-row__meta-line {
  overflow: hidden;
  min-width: 0;
  color: hsl(var(--foreground) / 94%);
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.02em;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.status-center-operation-row__label-line {
  display: flex;
  min-width: 0;
  align-items: center;
}

.status-center-operation-row__label {
  overflow: hidden;
  min-width: 0;
  color: hsl(var(--foreground) / 72%);
  font-size: 12px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.status-center-operation-row__progress {
  overflow: hidden;
  width: 100%;
  height: 3px;
  flex-shrink: 0;
  border-radius: 2px;
  margin-top: 2px;
  background: hsl(var(--muted) / 60%);
}

.status-center-operation-row__progress-bar {
  height: 100%;
  border-radius: 2px;
  background: hsl(var(--primary));
  transition: width var(--motion-layout) var(--motion-ease);
}

.status-center-operation-row__details {
  display: block;
  overflow: hidden;
  min-width: 0;
  max-width: 100%;
  color: hsl(var(--muted-foreground));
  font-size: 10px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.status-center-operation-row__details--wrapping {
  white-space: normal;
}

.status-center-operation-row__error-message {
  display: block;
  min-width: 0;
  max-width: 100%;
  margin-top: 2px;
  color: hsl(var(--destructive));
  font-size: 10px;
  line-height: 1.4;
  overflow-wrap: anywhere;
}

.status-center-operation-row__failed-items {
  height: auto;
  align-self: flex-start;
  padding: 0;
  font-size: 11px;
}

.status-center-operation-row__actions {
  display: flex;
  min-width: 20px;
  flex-shrink: 0;
  gap: 2px;
}

.status-center-operation-row__action {
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  padding: 0;
  color: hsl(var(--muted-foreground));
}

.status-center-operation-row__action:hover {
  color: hsl(var(--foreground));
}

.status-center-operation-row__action--destructive:hover {
  color: hsl(var(--destructive));
}

@keyframes spin {
  from {
    transform: rotate(0deg);
  }

  to {
    transform: rotate(360deg);
  }
}
</style>
