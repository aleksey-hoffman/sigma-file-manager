<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue';
import { useI18n } from 'vue-i18n';
import { CircleAlertIcon, PlayIcon, RefreshCwIcon, Trash2Icon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { formatBytes } from '@/modules/navigator/components/file-browser/utils';
import { useInterruptedTransfersStore, type InterruptedTransfer } from '@/stores/runtime/interrupted-transfers';
import { getPathDisplayValue } from '@/utils/normalize-path';
import { sourceDisplayNameFromPaths } from '@/utils/source-display-name';

const DRIVE_CHECK_INTERVAL_MS = 3000;

const { t } = useI18n();
const interruptedTransfersStore = useInterruptedTransfersStore();
let driveCheck: ReturnType<typeof setInterval> | undefined;

onMounted(() => {
  void interruptedTransfersStore.refresh();
  driveCheck = setInterval(() => {
    if (interruptedTransfersStore.isAnyMissing) {
      void interruptedTransfersStore.refresh();
    }
  }, DRIVE_CHECK_INTERVAL_MS);
});

onUnmounted(() => clearInterval(driveCheck));

function describeProgress(transfer: InterruptedTransfer) {
  if (!transfer.hasStarted) {
    return t('interruptedTransfers.notStarted');
  }

  const { processedBytes, totalBytes, processedCount, totalCount } = transfer;

  return [
    totalBytes
      ? `${formatBytes(processedBytes)} / ${formatBytes(totalBytes)}`
      : processedBytes ? formatBytes(processedBytes) : '',
    totalCount && totalCount > 1
      ? `${processedCount.toLocaleString()} / ${totalCount.toLocaleString()}`
      : '',
  ].filter(Boolean).join(' · ');
}
</script>

<template>
  <ul class="interrupted-transfers">
    <li
      v-for="transfer in interruptedTransfersStore.transfers"
      :key="transfer.id"
      class="interrupted-transfers__item"
    >
      <span class="interrupted-transfers__title">
        {{ transfer.request.kind === 'move'
          ? t('interruptedTransfers.moveInterrupted')
          : t('interruptedTransfers.copyInterrupted') }}
      </span>
      <span class="interrupted-transfers__name">
        {{ sourceDisplayNameFromPaths(transfer.request.sourcePaths) }}
      </span>
      <span
        class="interrupted-transfers__details"
        :title="getPathDisplayValue(transfer.request.destinationPath)"
      >
        <bdi>{{ getPathDisplayValue(transfer.request.destinationPath) }}</bdi>
      </span>
      <span
        v-if="describeProgress(transfer)"
        class="interrupted-transfers__details"
      >
        {{ describeProgress(transfer) }}
      </span>
      <span
        v-if="transfer.missingPath"
        class="interrupted-transfers__missing"
        role="status"
      >
        <CircleAlertIcon
          :size="12"
          class="interrupted-transfers__missing-icon"
        />
        {{ t('interruptedTransfers.notAvailable', { path: getPathDisplayValue(transfer.missingPath) }) }}
      </span>
      <div class="interrupted-transfers__actions">
        <Button
          v-if="transfer.missingPath"
          size="sm"
          variant="secondary"
          class="interrupted-transfers__action"
          @click="interruptedTransfersStore.refresh()"
        >
          <RefreshCwIcon :size="12" />
          {{ t('interruptedTransfers.checkAgain') }}
        </Button>
        <Button
          v-else
          size="sm"
          class="interrupted-transfers__action"
          :disabled="interruptedTransfersStore.busyIds.has(transfer.id)"
          @click="interruptedTransfersStore.continueTransfer(transfer)"
        >
          <PlayIcon :size="12" />
          {{ t('interruptedTransfers.continue') }}
        </Button>
        <Tooltip>
          <TooltipTrigger as-child>
            <Button
              size="sm"
              variant="ghost"
              class="interrupted-transfers__action"
              :disabled="interruptedTransfersStore.busyIds.has(transfer.id)"
              @click="interruptedTransfersStore.discard(transfer)"
            >
              <Trash2Icon :size="12" />
              {{ t('interruptedTransfers.discard') }}
            </Button>
          </TooltipTrigger>
          <TooltipContent>{{ t('interruptedTransfers.discardHint') }}</TooltipContent>
        </Tooltip>
      </div>
    </li>
  </ul>
</template>

<style scoped>
.interrupted-transfers {
  display: flex;
  flex-direction: column;
  padding: 8px 0 0;
  margin: 0;
  gap: 3px;
  list-style: none;
}

.interrupted-transfers__item {
  display: flex;
  min-width: 0;
  flex-direction: column;
  padding: 6px 8px;
  border-radius: 5px;
  background: hsl(var(--muted) / 30%);
  gap: 3px;
}

.interrupted-transfers__title {
  font-size: 11px;
  font-weight: 600;
}

.interrupted-transfers__name,
.interrupted-transfers__details {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.interrupted-transfers__name {
  color: hsl(var(--foreground) / 72%);
  font-size: 12px;
}

.interrupted-transfers__details {
  color: hsl(var(--muted-foreground));
  font-size: 10px;
}

.interrupted-transfers__missing {
  display: flex;
  font-size: 11px;
  gap: 4px;
  line-height: 1.4;
  overflow-wrap: anywhere;
}

.interrupted-transfers__missing-icon {
  flex-shrink: 0;
  margin-top: 2px;
}

.interrupted-transfers__actions {
  display: flex;
  flex-wrap: wrap;
  margin-top: 4px;
  gap: 4px;
}

.interrupted-transfers__action {
  height: 24px;
  padding: 0 8px;
  font-size: 11px;
}
</style>
