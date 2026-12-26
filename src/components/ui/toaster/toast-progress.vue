<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script lang="ts" setup>
import { computed, type Component } from 'vue';
import { DownloadIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import ToastCard from './toast-card.vue';
import type { ToastType } from './types';

export type ToastItem = {
  data: {
    id: number | string;
    title: string;
    subtitle?: string;
    description: string;
    downloadSize?: string;
    progress: number;
    timer: number;
    type?: ToastType;
    icon?: Component;
    actionText?: string;
    cleanup: () => void;
    itemCount?: number;
    extensionId?: string;
    extensionIconPath?: string;
  };
};

const props = defineProps<ToastItem>();

const isInProgress = computed(() => props.data.progress > 0 && props.data.progress < 100);
const icon = computed(() => props.data.icon ?? (props.data.type ? undefined : DownloadIcon));
const descriptionText = computed(() => (
  [props.data.description, props.data.downloadSize].filter(Boolean).join(' • ')
));
</script>

<template>
  <ToastCard
    class="sigma-ui-toast-progress"
    :title="props.data.title"
    :subtitle="props.data.subtitle"
    :type="props.data.type"
    :icon="icon"
    :item-count="props.data.itemCount"
    :extension-id="props.data.extensionId"
    :extension-icon-path="props.data.extensionIconPath"
  >
    <div
      v-if="descriptionText"
      class="sigma-ui-toast-progress__description"
      :class="{ 'sigma-ui-toast-progress__description--wrapped': props.data.type }"
    >
      {{ descriptionText }}
    </div>
    <template
      v-if="props.data.actionText"
      #actions
    >
      <Button
        size="sm"
        variant="secondary"
        @click="props.data.cleanup"
      >
        {{ props.data.actionText }}
      </Button>
    </template>
    <template
      v-if="isInProgress"
      #details
    >
      <div class="sigma-ui-toast-progress__status">
        <div class="sigma-ui-toast-progress__bar">
          <div
            class="sigma-ui-toast-progress__bar-fill"
            :style="{ width: `${props.data.progress}%` }"
          />
        </div>
        <div class="sigma-ui-toast-progress__percentage">
          {{ props.data.progress }}%
        </div>
      </div>
    </template>
  </ToastCard>
</template>

<style>
.sigma-ui-toast-progress__description {
  overflow: hidden;
  color: hsl(var(--muted-foreground));
  font-size: 0.8125rem;
  line-height: 1.4;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.sigma-ui-toast-progress__description--wrapped {
  overflow-wrap: anywhere;
  white-space: normal;
}

.sigma-ui-toast-progress__status {
  display: flex;
  align-items: center;
  gap: 0.625rem;
}

.sigma-ui-toast-progress__percentage {
  min-width: 2rem;
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
  font-size: 0.75rem;
  font-variant-numeric: tabular-nums;
  text-align: end;
}

.sigma-ui-toast-progress__bar {
  overflow: hidden;
  height: 4px;
  flex: 1;
  border-radius: var(--radius-full);
  background-color: hsl(var(--foreground) / 10%);
}

.sigma-ui-toast-progress__bar-fill {
  height: 100%;
  border-radius: inherit;
  background-color: hsl(var(--primary));
  transition: width var(--motion-layout) var(--motion-ease);
}
</style>
