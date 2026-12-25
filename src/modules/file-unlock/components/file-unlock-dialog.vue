<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, toRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { useWindowFocus } from '@vueuse/core';
import {
  CircleCheckIcon,
  InfoIcon,
  Loader2Icon,
  LockOpenIcon,
  RefreshCwIcon,
} from '@lucide/vue';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Button } from '@/components/ui/button';
import { EmptyState } from '@/components/ui/empty-state';
import { useFileUnlockStore } from '@/stores/runtime/file-unlock';
import { getPathDisplayValue } from '@/utils/normalize-path';
import { useFileUnlock } from '@/modules/file-unlock/composables/use-file-unlock';
import { useConfirmStep } from '@/modules/file-unlock/composables/use-confirm-step';
import FileUnlockProcessRow from './file-unlock-process-row.vue';
import FileUnlockPathText from './file-unlock-path-text.vue';

const { t } = useI18n();
const fileUnlockStore = useFileUnlockStore();
const isWindowFocused = useWindowFocus();
const { confirmOrArm, isArmed } = useConfirmStep();

const {
  result,
  isScanning,
  scanError,
  busyActions,
  isBusy,
  scan,
  reset,
  endProcesses,
  closeHandles,
} = useFileUnlock(toRef(fileUnlockStore, 'paths'));

const targetDescription = computed(() => {
  if (fileUnlockStore.paths.length === 1) {
    return getPathDisplayValue(fileUnlockStore.paths[0]);
  }

  return t('fileUnlock.selectedItems', { count: fileUnlockStore.paths.length });
});

const processes = computed(() => result.value?.processes ?? []);

const endableProcesses = computed(() => processes.value.filter(process => process.canEnd));

const statusText = computed(() => {
  if (isScanning.value) {
    return t('fileUnlock.scanning');
  }

  if (!result.value || processes.value.length === 0) {
    return '';
  }

  return t('fileUnlock.processCount', { count: processes.value.length });
});

function handleOpenChange(open: boolean) {
  if (!open) {
    fileUnlockStore.close();
  }
}

function focusDialogInsteadOfCloseButton(event: Event) {
  event.preventDefault();

  if (event.target instanceof HTMLElement) {
    event.target.focus();
  }
}

function handleEndAll() {
  confirmOrArm('end-all', () => {
    void endProcesses(endableProcesses.value, false);
  });
}

watch(
  () => [fileUnlockStore.isOpen, fileUnlockStore.paths] as const,
  ([isOpen]) => {
    reset();

    if (isOpen) {
      void scan();
    }
  },
);

watch(isWindowFocused, (isFocused) => {
  if (isFocused && fileUnlockStore.isOpen && !isScanning.value && !isBusy.value) {
    void scan();
  }
});
</script>

<template>
  <Dialog
    :open="fileUnlockStore.isOpen"
    @update:open="handleOpenChange"
  >
    <DialogContent
      class="file-unlock-dialog"
      @open-auto-focus="focusDialogInsteadOfCloseButton"
    >
      <DialogHeader>
        <DialogTitle class="file-unlock-dialog__title">
          <LockOpenIcon :size="18" />
          {{ t('fileUnlock.title') }}
        </DialogTitle>
        <DialogDescription
          class="file-unlock-dialog__target"
          :title="fileUnlockStore.paths.map(getPathDisplayValue).join('\n')"
        >
          <FileUnlockPathText :text="targetDescription" />
        </DialogDescription>
      </DialogHeader>

      <div class="file-unlock-dialog__toolbar">
        <span class="file-unlock-dialog__status">{{ statusText }}</span>
        <Button
          variant="ghost"
          size="sm"
          :disabled="isScanning || isBusy"
          data-testid="file-unlock-refresh"
          @click="scan"
        >
          <RefreshCwIcon
            :size="14"
            :class="{ 'file-unlock-dialog__spinner': isScanning }"
          />
          {{ t('fileUnlock.refresh') }}
        </Button>
      </div>

      <div
        class="file-unlock-dialog__body"
        :class="{ 'file-unlock-dialog__body--refreshing': isScanning && result }"
      >
        <div
          v-if="!result && isScanning"
          class="file-unlock-dialog__message"
        >
          <Loader2Icon
            :size="18"
            class="file-unlock-dialog__spinner"
          />
          {{ t('fileUnlock.scanning') }}
        </div>
        <div
          v-else-if="!result && scanError"
          class="file-unlock-dialog__message file-unlock-dialog__message--error"
        >
          {{ t('fileUnlock.scanFailed') }}
          <span class="file-unlock-dialog__error-details">{{ scanError }}</span>
        </div>
        <EmptyState
          v-else-if="result && processes.length === 0"
          :icon="CircleCheckIcon"
          :icon-size="36"
          :bordered="false"
          :title="t('fileUnlock.notInUse')"
          :description="t('fileUnlock.notInUseDescription')"
          class="file-unlock-dialog__empty"
        />
        <div
          v-else-if="result"
          class="file-unlock-dialog__list"
        >
          <FileUnlockProcessRow
            v-for="process in processes"
            :key="`${process.pid}:${process.startTime}`"
            :process="process"
            :target-paths="fileUnlockStore.paths"
            :can-elevate="result.canElevate"
            :busy-action="busyActions.get(process.pid) ?? null"
            :disabled="isBusy"
            @end="elevated => endProcesses([process], elevated)"
            @close-handles="closeHandles(process)"
          />
        </div>
      </div>

      <p
        v-if="result && !result.isComplete && processes.length > 0"
        class="file-unlock-dialog__notice"
      >
        <InfoIcon :size="14" />
        {{ t('fileUnlock.incompleteNotice') }}
      </p>
      <p
        v-else-if="result && !result.isComplete"
        class="file-unlock-dialog__notice"
      >
        <InfoIcon :size="14" />
        {{ t('fileUnlock.incompleteEmptyNotice') }}
      </p>

      <DialogFooter
        v-if="endableProcesses.length > 1"
        class="file-unlock-dialog__footer"
      >
        <Button
          :variant="isArmed('end-all') ? 'destructive' : 'outline'"
          :disabled="isBusy"
          data-testid="file-unlock-end-all"
          @click="handleEndAll"
        >
          {{ isArmed('end-all') ? t('fileUnlock.confirm') : t('fileUnlock.endAll', { count: endableProcesses.length }) }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>

<style>
.file-unlock-dialog.sigma-ui-dialog-content {
  max-width: 640px;
  max-height: min(720px, calc(100vh - 64px));
  grid-template-columns: minmax(0, 1fr);
  grid-template-rows: auto auto minmax(0, 1fr);
}

.file-unlock-dialog__title {
  display: flex;
  align-items: center;
  gap: 8px;
}

.file-unlock-dialog__target {
  font-family: var(--font-mono);
  font-size: 12px;
}

.file-unlock-dialog__toolbar {
  display: flex;
  min-height: 28px;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.file-unlock-dialog__status {
  color: hsl(var(--muted-foreground));
  font-size: 13px;
}

.file-unlock-dialog__body {
  overflow: hidden auto;
  scrollbar-color: hsl(var(--border)) transparent;
  scrollbar-width: thin;
  transition: opacity var(--motion-quick) var(--motion-ease);
}

.file-unlock-dialog__body--refreshing {
  opacity: 0.6;
}

.file-unlock-dialog__list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.file-unlock-dialog__message {
  display: flex;
  min-height: 120px;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  color: hsl(var(--muted-foreground));
  font-size: 13px;
  gap: 8px;
  text-align: center;
}

.file-unlock-dialog__message--error {
  color: hsl(var(--destructive));
}

.file-unlock-dialog__error-details {
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  overflow-wrap: anywhere;
}

.file-unlock-dialog__empty.empty-state {
  padding: 24px 16px;
}

.file-unlock-dialog__notice {
  display: flex;
  align-items: flex-start;
  margin: 0;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  gap: 6px;
}

.file-unlock-dialog__notice svg {
  flex-shrink: 0;
  margin-top: 1px;
}

.file-unlock-dialog__spinner {
  animation: file-unlock-spin 1s linear infinite;
}

.file-unlock-dialog__footer {
  gap: 8px;
}
</style>
