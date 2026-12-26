<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, type Component } from 'vue';
import { useI18n } from 'vue-i18n';
import { ArrowRightIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { ScrollArea } from '@/components/ui/scroll-area';
import type { OperationToastPaths } from '@/utils/operation-toast';
import { getPathDisplayValue } from '@/utils/normalize-path';
import { shortenPath } from '@/utils/shorten-path';
import ToastCard from './toast-card.vue';
import { summarizeToastPaths } from './toast-paths';
import type { ToastType } from './types';

type ToastStaticItem = {
  data: {
    title: string;
    subtitle?: string;
    description?: string;
    type?: ToastType;
    icon?: Component;
    paths?: OperationToastPaths;
    actionText?: string;
    actionIcon?: Component;
    onAction?: () => void;
    secondaryActionText?: string;
    onSecondaryAction?: () => void;
    itemCount?: number;
    extensionId?: string;
    extensionIconPath?: string;
  };
};

const props = defineProps<ToastStaticItem>();
const emit = defineEmits<{
  closeToast: [];
}>();
const { t } = useI18n();

const pathSummary = computed(() => props.data.paths && summarizeToastPaths(props.data.paths));
</script>

<template>
  <ToastCard
    class="sigma-ui-toast-static"
    :title="props.data.title"
    :subtitle="props.data.subtitle"
    :type="props.data.type"
    :icon="props.data.icon"
    :item-count="props.data.itemCount"
    :extension-id="props.data.extensionId"
    :extension-icon-path="props.data.extensionIconPath"
    is-closable
    @close="emit('closeToast')"
  >
    <ScrollArea
      v-if="props.data.description"
      class="sigma-ui-toast-static__description-scroll"
    >
      <div class="sigma-ui-toast-static__description">
        {{ props.data.description }}
      </div>
    </ScrollArea>
    <template
      v-if="props.data.actionText || props.data.secondaryActionText"
      #actions
    >
      <Button
        v-if="props.data.secondaryActionText"
        size="sm"
        variant="ghost"
        @click="props.data.onSecondaryAction?.()"
      >
        {{ props.data.secondaryActionText }}
      </Button>
      <Button
        v-if="props.data.actionText"
        size="sm"
        variant="secondary"
        @click="props.data.onAction?.()"
      >
        <component
          :is="props.data.actionIcon"
          v-if="props.data.actionIcon"
          :size="14"
        />
        {{ props.data.actionText }}
      </Button>
    </template>
    <template
      v-if="pathSummary"
      #details
    >
      <div class="sigma-ui-toast-static__paths">
        <div
          v-for="item in pathSummary.items"
          :key="item.path"
          class="sigma-ui-toast-static__route"
          dir="ltr"
        >
          <span
            class="sigma-ui-toast-static__path"
            :class="{ 'sigma-ui-toast-static__path--strong': !item.newName }"
            :title="getPathDisplayValue(item.path)"
          >{{ item.name }}</span>
          <span
            v-if="item.newName"
            class="sigma-ui-toast-static__destination"
          >
            <ArrowRightIcon :size="12" />
            <span
              class="sigma-ui-toast-static__path sigma-ui-toast-static__path--strong"
              :title="getPathDisplayValue(props.data.paths!.destination!)"
            >{{ item.newName }}</span>
          </span>
        </div>
        <div v-if="pathSummary.hiddenItemCount > 0">
          {{ t('topLevelConflictDialog.moreItems', { count: pathSummary.hiddenItemCount }, pathSummary.hiddenItemCount) }}
        </div>
        <div
          v-if="pathSummary.sourceDirectory || pathSummary.destinationDirectory"
          class="sigma-ui-toast-static__route sigma-ui-toast-static__route--directories"
          dir="ltr"
        >
          <span
            v-if="pathSummary.sourceDirectory"
            class="sigma-ui-toast-static__path"
            :title="getPathDisplayValue(pathSummary.sourceDirectory)"
          >{{ shortenPath(pathSummary.sourceDirectory) }}</span>
          <span
            v-if="pathSummary.destinationDirectory"
            class="sigma-ui-toast-static__destination"
          >
            <ArrowRightIcon :size="12" />
            <span
              class="sigma-ui-toast-static__path sigma-ui-toast-static__path--strong"
              :title="getPathDisplayValue(pathSummary.destinationDirectory)"
            >{{ shortenPath(pathSummary.destinationDirectory) }}</span>
          </span>
        </div>
      </div>
    </template>
  </ToastCard>
</template>

<style>
.sigma-ui-toast-static__description-scroll {
  width: 100%;
  max-height: 200px;
}

.sigma-ui-toast-static__description {
  width: 100%;
  color: hsl(var(--muted-foreground));
  font-size: 0.8125rem;
  line-height: 1.4;
  overflow-wrap: anywhere;
  white-space: pre-wrap;
}

.sigma-ui-toast-static__paths {
  display: flex;
  width: 100%;
  flex-direction: column;
  color: hsl(var(--muted-foreground));
  font-size: 0.8125rem;
  gap: 0.125rem;
  line-height: 1.4;
}

.sigma-ui-toast-static__route {
  display: flex;
  min-width: 0;
  flex-wrap: wrap;
  align-items: center;
  column-gap: 0.375rem;
}

[dir='rtl'] .sigma-ui-toast-static__route {
  justify-content: flex-end;
}

.sigma-ui-toast-static__route--directories {
  margin-top: 0.25rem;
  font-size: 0.75rem;
}

.sigma-ui-toast-static__destination {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 0.375rem;
}

.sigma-ui-toast-static__destination svg {
  flex-shrink: 0;
}

.sigma-ui-toast-static__path {
  overflow: hidden;
  min-width: 0;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.sigma-ui-toast-static__path--strong {
  color: hsl(var(--foreground));
}
</style>
