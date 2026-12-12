<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  AppWindowIcon,
  Loader2Icon,
  ShieldIcon,
  SquareXIcon,
  UnlinkIcon,
} from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useSystemIcon } from '@/composables/use-system-icon';
import { usePlatformStore } from '@/stores/runtime/platform';
import { getPathDisplayValue } from '@/utils/normalize-path';
import { getPathOrUrlExtension } from '@/utils/remote-file';
import type { LockKind, LockingProcess } from '@/modules/file-unlock/types';
import type { ProcessAction } from '@/modules/file-unlock/composables/use-file-unlock';
import { useConfirmStep } from '@/modules/file-unlock/composables/use-confirm-step';
import { lockedPathLabel } from '@/modules/file-unlock/utils/locked-path-label';
import FileUnlockPathText from './file-unlock-path-text.vue';

const COLLAPSED_ITEM_COUNT = 3;

const props = defineProps<{
  process: LockingProcess;
  targetPaths: string[];
  canElevate: boolean;
  busyAction: ProcessAction | null;
  disabled: boolean;
}>();

const emit = defineEmits<{
  end: [elevated: boolean];
  closeHandles: [];
}>();

const { t } = useI18n();
const platformStore = usePlatformStore();
const { confirmOrArm, isArmed } = useConfirmStep();
const isExpanded = ref(false);

const { systemIconSrc } = useSystemIcon({
  path: () => props.process.executablePath ?? '',
  isDir: () => false,
  extension: () => getPathOrUrlExtension(props.process.executablePath ?? '') || null,
  size: () => 32,
  enabled: () => Boolean(props.process.executablePath),
});

const canEndElevated = computed(() => {
  return !props.process.canEnd
    && !props.process.isProtected
    && !props.process.isCurrentApp
    && props.canElevate;
});

const visibleItems = computed(() => {
  return isExpanded.value
    ? props.process.items
    : props.process.items.slice(0, COLLAPSED_ITEM_COUNT);
});

const hiddenItemCount = computed(() => props.process.itemCount - visibleItems.value.length);

const details = computed(() => {
  return [
    `PID ${props.process.pid}`,
    props.process.userName,
  ].filter(Boolean).join(' · ');
});

const kindLabels: Record<LockKind, string | null> = {
  'handle': 'fileUnlock.kinds.handle',
  'mapped': 'fileUnlock.kinds.mapped',
  'working-directory': 'fileUnlock.kinds.workingDirectory',
  'in-use': null,
};

function itemLabel(path: string) {
  return lockedPathLabel(path, props.targetPaths, !platformStore.isLinux);
}

function kindLabel(kind: LockKind) {
  const key = kindLabels[kind];
  return key ? t(key) : '';
}

function handleEnd() {
  const elevated = canEndElevated.value;
  confirmOrArm(elevated ? 'end-elevated' : 'end', () => emit('end', elevated));
}

function handleCloseHandles() {
  confirmOrArm('close-handles', () => emit('closeHandles'));
}
</script>

<template>
  <div
    class="file-unlock-process-row"
    :class="{ 'file-unlock-process-row--muted': process.isProtected || process.isCurrentApp }"
  >
    <div class="file-unlock-process-row__header">
      <div class="file-unlock-process-row__icon">
        <img
          v-if="systemIconSrc"
          :src="systemIconSrc"
          alt=""
          class="file-unlock-process-row__icon-image"
        >
        <AppWindowIcon
          v-else
          :size="20"
        />
      </div>
      <div class="file-unlock-process-row__identity">
        <div class="file-unlock-process-row__name-line">
          <span class="file-unlock-process-row__name">{{ process.name }}</span>
          <span
            v-if="process.isCurrentApp"
            class="file-unlock-process-row__badge"
          >{{ t('fileUnlock.badges.thisApp') }}</span>
          <span
            v-else-if="process.isProtected"
            class="file-unlock-process-row__badge"
          >{{ t('fileUnlock.badges.system') }}</span>
          <span
            v-else-if="canEndElevated"
            class="file-unlock-process-row__badge"
          >{{ t('fileUnlock.badges.administrator') }}</span>
        </div>
        <div
          class="file-unlock-process-row__details"
          :title="process.executablePath ? getPathDisplayValue(process.executablePath) : undefined"
        >
          {{ details }}
        </div>
      </div>
      <div class="file-unlock-process-row__actions">
        <Tooltip v-if="process.canCloseHandles">
          <TooltipTrigger as-child>
            <Button
              variant="ghost"
              size="xs"
              :disabled="disabled"
              data-testid="file-unlock-close-handles"
              @click="handleCloseHandles"
            >
              <Loader2Icon
                v-if="busyAction === 'close-handles'"
                :size="14"
                class="file-unlock-process-row__spinner"
              />
              <UnlinkIcon
                v-else
                :size="14"
              />
              {{ isArmed('close-handles') ? t('fileUnlock.confirm') : t('fileUnlock.closeHandles') }}
            </Button>
          </TooltipTrigger>
          <TooltipContent class="file-unlock-process-row__tooltip">
            {{ t('fileUnlock.closeHandlesHint') }}
          </TooltipContent>
        </Tooltip>
        <Tooltip v-if="process.canEnd || canEndElevated">
          <TooltipTrigger as-child>
            <Button
              :variant="isArmed('end') || isArmed('end-elevated') ? 'destructive' : 'outline'"
              size="xs"
              :disabled="disabled"
              data-testid="file-unlock-end-process"
              @click="handleEnd"
            >
              <Loader2Icon
                v-if="busyAction === 'end'"
                :size="14"
                class="file-unlock-process-row__spinner"
              />
              <ShieldIcon
                v-else-if="canEndElevated"
                :size="14"
              />
              <SquareXIcon
                v-else
                :size="14"
              />
              {{ isArmed('end') || isArmed('end-elevated') ? t('fileUnlock.confirm') : t('fileUnlock.endProcess') }}
            </Button>
          </TooltipTrigger>
          <TooltipContent class="file-unlock-process-row__tooltip">
            {{ canEndElevated ? t('fileUnlock.endProcessElevatedHint') : t('fileUnlock.endProcessHint') }}
          </TooltipContent>
        </Tooltip>
      </div>
    </div>
    <p
      v-if="process.isCurrentApp"
      class="file-unlock-process-row__hint"
    >
      {{ t('fileUnlock.thisAppHint') }}
    </p>
    <ul class="file-unlock-process-row__items">
      <li
        v-for="item in visibleItems"
        :key="`${item.kind}:${item.path}`"
        class="file-unlock-process-row__item"
      >
        <FileUnlockPathText
          class="file-unlock-process-row__item-path"
          :title="getPathDisplayValue(item.path)"
          :text="itemLabel(item.path)"
        />
        <span
          v-if="kindLabel(item.kind)"
          class="file-unlock-process-row__item-kind"
        >{{ kindLabel(item.kind) }}</span>
      </li>
    </ul>
    <button
      v-if="hiddenItemCount > 0 || isExpanded"
      type="button"
      class="file-unlock-process-row__toggle"
      @click="isExpanded = !isExpanded"
    >
      {{ isExpanded ? t('fileUnlock.showLess') : t('fileUnlock.showAll', { count: process.itemCount }) }}
    </button>
  </div>
</template>

<style>
.file-unlock-process-row {
  display: flex;
  min-width: 0;
  flex-direction: column;
  padding: 10px 12px;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-md);
  background-color: hsl(var(--background) / 40%);
  gap: 6px;
}

.file-unlock-process-row--muted {
  background-color: transparent;
}

.file-unlock-process-row__header {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 10px;
}

.file-unlock-process-row__icon {
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  color: hsl(var(--muted-foreground));
}

.file-unlock-process-row__icon-image {
  width: 28px;
  height: 28px;
  object-fit: contain;
}

.file-unlock-process-row__identity {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 2px;
}

.file-unlock-process-row__name-line {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 6px;
}

.file-unlock-process-row__name {
  overflow: hidden;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-unlock-process-row__badge {
  flex-shrink: 0;
  padding: 1px 6px;
  border-radius: var(--radius-sm);
  background-color: hsl(var(--muted));
  color: hsl(var(--muted-foreground));
  font-size: 11px;
}

.file-unlock-process-row__details {
  overflow: hidden;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-unlock-process-row__actions {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  gap: 4px;
}

.file-unlock-process-row__tooltip {
  max-width: 280px;
}

.file-unlock-process-row__spinner {
  animation: file-unlock-spin 1s linear infinite;
}

.file-unlock-process-row__hint {
  margin: 0;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
}

.file-unlock-process-row__items {
  display: flex;
  flex-direction: column;
  padding: 0;
  margin: 0;
  gap: 2px;
  list-style: none;
}

.file-unlock-process-row__item {
  display: flex;
  min-width: 0;
  align-items: center;
  justify-content: space-between;
  font-size: 12px;
  gap: 8px;
}

.file-unlock-process-row__item-path {
  color: hsl(var(--foreground) / 85%);
  font-family: var(--font-mono);
}

.file-unlock-process-row__item-kind {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
  font-size: 11px;
}

.file-unlock-process-row__toggle {
  align-self: flex-start;
  padding: 0;
  border: none;
  background: none;
  color: hsl(var(--primary));
  cursor: pointer;
  font-size: 12px;
}

.file-unlock-process-row__toggle:hover {
  text-decoration: underline;
}

@keyframes file-unlock-spin {
  from {
    transform: rotate(0deg);
  }

  to {
    transform: rotate(360deg);
  }
}
</style>
