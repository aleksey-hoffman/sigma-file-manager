<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { computed, onBeforeUnmount } from 'vue';
import { getFileBrowserGridEntryVariant } from './file-browser-entry-groups';
import { useFileBrowserContext } from './composables/use-file-browser-context';
import type {
  FileBrowserGridItemsVirtualRow,
  FileBrowserGridSectionVirtualRow,
} from './composables/use-file-browser-virtual-layout';
import { getPathDisplayName } from '@/utils/normalize-path';
import FileBrowserGridSectionBar from './file-browser-grid-section-bar.vue';
import FileBrowserGridCard from './file-browser-grid-card.vue';

const ctx = useFileBrowserContext();
const { t } = useI18n();
const visibleRows = computed(() => {
  return ctx.visibleVirtualRows.value.filter((row): row is FileBrowserGridSectionVirtualRow | FileBrowserGridItemsVirtualRow => {
    return row.type === 'grid-section' || row.type === 'grid-items';
  });
});

function handleGridContextMenu(event: MouseEvent) {
  if (event.target instanceof Element && event.target.closest('.file-browser-grid-card')) {
    return;
  }

  ctx.handleBackgroundContextMenu();
}

let pendingFolderMeterPointer: {
  card: HTMLElement;
  clientX: number;
  clientY: number;
} | null = null;
let folderMeterPointerFrame: number | null = null;

function applyFolderMeterPointer(): void {
  folderMeterPointerFrame = null;
  const pointer = pendingFolderMeterPointer;
  pendingFolderMeterPointer = null;

  if (!pointer) {
    return;
  }

  const rect = pointer.card.getBoundingClientRect();
  pointer.card.style.setProperty('--folder-meter-pointer-x', `${pointer.clientX - rect.left}px`);
  pointer.card.style.setProperty('--folder-meter-pointer-y', `${pointer.clientY - rect.top}px`);
}

function handleGridPointerMove(event: PointerEvent): void {
  if (!(event.target instanceof Element)) {
    return;
  }

  const card = event.target.closest<HTMLElement>('.file-browser-grid-card--folder-meter');

  if (!card) {
    return;
  }

  pendingFolderMeterPointer = {
    card,
    clientX: event.clientX,
    clientY: event.clientY,
  };

  if (folderMeterPointerFrame === null) {
    folderMeterPointerFrame = window.requestAnimationFrame(applyFolderMeterPointer);
  }
}

onBeforeUnmount(() => {
  if (folderMeterPointerFrame !== null) {
    window.cancelAnimationFrame(folderMeterPointerFrame);
    folderMeterPointerFrame = null;
  }

  pendingFolderMeterPointer = null;
});

function getSectionLabel(section: {
  labelKey: string | null;
}): string {
  return section.labelKey ? t(section.labelKey) : '';
}

function getGridRowStyle(row: FileBrowserGridItemsVirtualRow): Record<string, string> {
  const style: Record<string, string> = {
    height: `${row.size}px`,
    gridTemplateColumns: `repeat(${ctx.virtualGridColumnCount.value}, minmax(0, 1fr))`,
  };

  if (row.contentPaddingTop > 0) {
    style.paddingTop = `${row.contentPaddingTop}px`;
  }

  if (row.cardHeight === 'file') {
    style['--navigator-grid-view-dir-entry-height'] = 'var(--navigator-grid-view-entry-height)';
  }

  return style;
}

function shouldShowInlineSectionBar(row: FileBrowserGridSectionVirtualRow): boolean {
  return row.sectionKey !== ctx.activeGridSectionRow.value?.sectionKey;
}

function getSectionRowStyle(row: FileBrowserGridSectionVirtualRow): Record<string, string> {
  return {
    height: `${row.size}px`,
    paddingTop: `${row.contentPaddingTop}px`,
  };
}
</script>

<template>
  <div
    :key="ctx.currentPath.value"
    role="listbox"
    aria-multiselectable="true"
    :aria-label="getPathDisplayName(ctx.currentPath.value, t) || ctx.currentPath.value"
    class="file-browser-grid-view file-browser-grid-view--animate"
    @contextmenu="handleGridContextMenu"
    @pointermove="handleGridPointerMove"
  >
    <div
      class="file-browser-grid-view__spacer"
      :style="ctx.virtualSpacerStyle.value"
      :data-virtual-total-rows="ctx.virtualRows.value.length"
      :data-virtual-visible-rows="visibleRows.length"
      :data-virtual-total-size="ctx.virtualTotalSize.value"
      :data-virtual-grid-columns="ctx.virtualGridColumnCount.value"
    >
      <div
        v-if="ctx.activeGridSectionRow.value"
        class="file-browser-grid-view__sticky-section-overlay"
        aria-hidden="true"
        :style="{ zIndex: ctx.activeGridSectionRow.value.stickyIndex }"
      >
        <div
          class="file-browser-grid-view__sticky-section-content"
          :style="{ paddingTop: `${ctx.activeGridSectionRow.value.contentPaddingTop}px` }"
        >
          <FileBrowserGridSectionBar
            :label="getSectionLabel(ctx.activeGridSectionRow.value)"
            :count="ctx.activeGridSectionRow.value.count"
            :icon="ctx.activeGridSectionRow.value.icon"
          />
        </div>
      </div>

      <div
        class="file-browser-grid-view__virtual-window"
        :style="ctx.virtualWindowStyle.value"
      >
        <template
          v-for="row in visibleRows"
          :key="row.key"
        >
          <div
            v-if="row.type === 'grid-section'"
            class="file-browser-grid-view__section-bar-wrapper"
            aria-hidden="true"
            :style="getSectionRowStyle(row)"
          >
            <FileBrowserGridSectionBar
              v-if="shouldShowInlineSectionBar(row)"
              :label="getSectionLabel(row)"
              :count="row.count"
              :icon="row.icon"
            />
          </div>
          <div
            v-else
            class="file-browser-grid-view__grid-row"
            :style="getGridRowStyle(row)"
          >
            <FileBrowserGridCard
              v-for="(entry, entryIndex) in row.entries"
              :key="entry.path"
              :entry="entry"
              :aria-posinset="row.firstEntryIndex + entryIndex + 1"
              :aria-setsize="ctx.entries.value.length"
              :variant="getFileBrowserGridEntryVariant(entry)"
              :dir-card-size="row.cardHeight === 'file' ? 'large' : 'compact'"
            />
          </div>
        </template>
      </div>
    </div>
  </div>
</template>

<style scoped>
.file-browser-grid-view {
  position: relative;
  display: flex;
  flex: 1;
  flex-direction: column;
  padding: 0 0 8px;
}

.file-browser-grid-view__spacer {
  position: relative;
  flex-shrink: 0;
}

.file-browser-grid-view--animate {
  animation: sigma-ui-fade-in var(--motion-standard) var(--motion-ease);
}

.file-browser-grid-view__virtual-window {
  position: absolute;
  display: flex;
  flex-direction: column;
  inset-inline: 0;
  will-change: transform;
}

.file-browser-grid-view__section-bar-wrapper,
.file-browser-grid-view__sticky-section-content {
  margin-inline: calc(-1 * var(--file-browser-grid-section-header-bleed));
  padding-inline: var(--file-browser-grid-section-header-bleed);
}

.file-browser-grid-view__section-bar-wrapper {
  padding-bottom: 2px;
  backdrop-filter: blur(var(--backdrop-filter-blur));
  background-color: hsl(var(--background-3));
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  font-weight: 500;
  text-transform: uppercase;
}

.file-browser-grid-view__sticky-section-overlay {
  position: sticky;
  z-index: 10;
  top: 0;
  height: 0;
  pointer-events: none;
}

.file-browser-grid-view__sticky-section-content {
  padding-bottom: 2px;
  backdrop-filter: blur(var(--backdrop-filter-blur));
  background-color: hsl(var(--background-3));
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  font-weight: 500;
  text-transform: uppercase;
}

.file-browser-grid-view__grid-row {
  display: grid;
  gap: var(--file-browser-grid-gap, 12px);
}
</style>
