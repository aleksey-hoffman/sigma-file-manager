<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { nextTick, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { PlusIcon, XIcon } from '@lucide/vue';
import {
  getDirectoryIconComponent,
  useUserDirectories,
} from '@/modules/home/composables/use-user-directories';
import type { Tab } from '@/types/workspaces';
import { getPathDisplayName, getPathDisplayValue } from '@/utils/normalize-path';

const props = defineProps<{
  tabs: Tab[];
  activeTabId: string;
}>();

const emit = defineEmits<{
  select: [tabId: string];
  close: [tabId: string];
  add: [];
}>();

const { t } = useI18n();
const { userDirectories } = useUserDirectories();
const listRef = ref<HTMLElement | null>(null);

function handleMouseDown(event: MouseEvent, tab: Tab) {
  if (event.button === 1) {
    event.preventDefault();
    emit('close', tab.id);
  }
}

function handleWheel(event: WheelEvent) {
  listRef.value?.scrollBy({ left: event.deltaY || event.deltaX });
}

watch(() => [props.activeTabId, props.tabs.length], async () => {
  await nextTick();
  listRef.value?.querySelector('[aria-selected="true"]')?.scrollIntoView({
    block: 'nearest',
    inline: 'nearest',
  });
});
</script>

<template>
  <div class="file-dialog-tabs">
    <div
      ref="listRef"
      class="file-dialog-tabs__list"
      role="tablist"
      @wheel.prevent="handleWheel"
    >
      <div
        v-for="tab in tabs"
        :key="tab.id"
        class="file-dialog-tabs__tab"
        :class="{ 'file-dialog-tabs__tab--active': tab.id === activeTabId }"
      >
        <button
          type="button"
          role="tab"
          class="file-dialog-tabs__select"
          :aria-selected="tab.id === activeTabId"
          :title="getPathDisplayValue(tab.path)"
          @mousedown="handleMouseDown($event, tab)"
          @click="emit('select', tab.id)"
        >
          <component
            :is="getDirectoryIconComponent(tab.path, userDirectories)"
            :size="14"
            class="file-dialog-tabs__icon"
          />
          <span class="file-dialog-tabs__name">{{ getPathDisplayName(tab.path, t) || t('tabs.newTab') }}</span>
        </button>
        <button
          v-if="tabs.length > 1"
          type="button"
          class="file-dialog-tabs__close"
          tabindex="-1"
          :aria-label="t('common.close')"
          @click="emit('close', tab.id)"
        >
          <XIcon :size="12" />
        </button>
      </div>
    </div>
    <button
      type="button"
      class="file-dialog-tabs__add"
      :aria-label="t('tabs.newTab')"
      :title="t('tabs.newTab')"
      @click="emit('add')"
    >
      <PlusIcon :size="14" />
    </button>
  </div>
</template>

<style scoped>
.file-dialog-tabs {
  display: flex;
  min-width: 0;
  flex: 0 1 auto;
  align-items: center;
  gap: 4px;
}

.file-dialog-tabs__list {
  display: flex;
  overflow: auto hidden;
  min-width: 0;
  gap: 4px;
  scrollbar-width: none;
}

.file-dialog-tabs__tab {
  position: relative;
  display: flex;
  max-width: 150px;
  height: 30px;
  flex-shrink: 0;
  align-items: center;
  border: 1px solid transparent;
  border-radius: var(--radius-md);
  color: hsl(var(--muted-foreground));
  transition: border-color var(--motion-quick) var(--motion-ease), background-color var(--motion-quick) var(--motion-ease);

  --file-dialog-tab-accent: color-mix(in oklch, hsl(var(--primary)), white 35%);
}

.file-dialog-tabs__tab:hover {
  background-color: hsl(var(--foreground) / 5%);
}

.file-dialog-tabs__tab--active {
  border-color: hsl(var(--primary) / 55%);
  background-color: hsl(var(--primary) / 16%);
  color: hsl(var(--foreground) / 90%);
}

.file-dialog-tabs__select {
  display: flex;
  min-width: 0;
  height: 100%;
  align-items: center;
  border-radius: inherit;
  font-size: 12px;
  gap: 7px;
  padding-inline: 10px 26px;
}

.file-dialog-tabs__tab:only-child .file-dialog-tabs__select {
  padding-inline-end: 10px;
}

.file-dialog-tabs__icon {
  flex-shrink: 0;
}

.file-dialog-tabs__tab--active .file-dialog-tabs__icon {
  color: var(--file-dialog-tab-accent);
}

.file-dialog-tabs__name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-dialog-tabs__close {
  position: absolute;
  display: flex;
  width: 18px;
  height: 18px;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
  inset-inline-end: 4px;
  opacity: 0;
}

.file-dialog-tabs__tab:hover .file-dialog-tabs__close,
.file-dialog-tabs__tab--active .file-dialog-tabs__close {
  opacity: 0.8;
}

.file-dialog-tabs__close:hover,
.file-dialog-tabs__add:hover {
  background-color: hsl(var(--foreground) / 8%);
}

.file-dialog-tabs__add {
  display: flex;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
  color: hsl(var(--muted-foreground));
}

.file-dialog-tabs__select:focus-visible,
.file-dialog-tabs__add:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: -2px;
}
</style>
