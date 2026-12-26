<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { FolderOpenIcon, ImageIcon, XIcon } from '@lucide/vue';
import { DirEntryInteractive } from '@/components/dir-entry-interactive';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { getClipboardItemSizeLabel } from '@/modules/navigator/components/clipboard-toolbar/clipboard-toolbar-items';
import FileBrowserEntryIcon from '@/modules/navigator/components/file-browser/file-browser-entry-icon.vue';
import type { DirEntry } from '@/types/dir-entry';
import { getParentDirectory, getPathDisplayValue } from '@/utils/normalize-path';
import { shortenPath } from '@/utils/shorten-path';
import type { ShelfEntry } from '../composables/use-shelf-entries';

const props = defineProps<{
  shelfEntry: ShelfEntry;
  isSelected: boolean;
  menuEntries: DirEntry[];
  previewSrc?: string;
  showImageFallback: boolean;
}>();

const emit = defineEmits<{
  toggle: [extendRange: boolean];
  dragMouseDown: [event: MouseEvent];
  openLocation: [];
  remove: [];
}>();

const { t } = useI18n();

const entry = computed(() => props.shelfEntry.entry);
const hasPreviewFailed = ref(false);
const details = computed(() => {
  if (props.shelfEntry.isMissing) {
    return t('common.pathDoesNotExist');
  }

  return [
    shortenPath(getParentDirectory(props.shelfEntry.path), 32),
    getClipboardItemSizeLabel('file', entry.value),
  ].filter(Boolean).join(' · ');
});

watch(() => props.previewSrc, () => {
  hasPreviewFailed.value = false;
});

function handleContextMenu(event: MouseEvent) {
  if (props.shelfEntry.isMissing) {
    event.preventDefault();
    event.stopPropagation();
  }
}
</script>

<template>
  <DirEntryInteractive
    :path="props.shelfEntry.path"
    :is-file="entry.is_file"
    :menu-entries="props.menuEntries"
    disable-drop-target
  >
    <div
      class="shelf-item-card"
      :class="{
        'shelf-item-card--selected': props.isSelected,
        'shelf-item-card--missing': props.shelfEntry.isMissing,
      }"
      :title="getPathDisplayValue(props.shelfEntry.path)"
      @click="emit('toggle', $event.shiftKey)"
      @mousedown="emit('dragMouseDown', $event)"
      @contextmenu="handleContextMenu"
    >
      <Checkbox
        :model-value="props.isSelected"
        :aria-label="entry.name"
        class="shelf-item-card__checkbox"
        @click.stop="emit('toggle', $event.shiftKey)"
      />
      <span class="shelf-item-card__preview">
        <img
          v-if="props.previewSrc && !hasPreviewFailed"
          :src="props.previewSrc"
          alt=""
          class="shelf-item-card__preview-image"
          draggable="false"
          @error="hasPreviewFailed = true"
        >
        <ImageIcon
          v-else-if="props.showImageFallback || hasPreviewFailed"
          :size="18"
        />
        <FileBrowserEntryIcon
          v-else
          :entry="entry"
          :size="20"
        />
      </span>
      <span class="shelf-item-card__text">
        <span class="shelf-item-card__name">{{ entry.name }}</span>
        <span
          class="shelf-item-card__details"
          :dir="props.shelfEntry.isMissing ? undefined : 'ltr'"
        >{{ details }}</span>
      </span>
      <span class="shelf-item-card__actions">
        <Button
          v-if="!props.shelfEntry.isMissing"
          variant="ghost"
          size="icon"
          class="shelf-item-card__action"
          :title="t('dashboard.actions.openContainingFolder')"
          :aria-label="t('dashboard.actions.openContainingFolder')"
          @click.stop="emit('openLocation')"
        >
          <FolderOpenIcon :size="14" />
        </Button>
        <Button
          variant="ghost"
          size="icon"
          class="shelf-item-card__action"
          :title="t('shelf.removeFromShelf')"
          :aria-label="t('shelf.removeFromShelf')"
          @click.stop="emit('remove')"
        >
          <XIcon :size="14" />
        </Button>
      </span>
    </div>
  </DirEntryInteractive>
</template>

<style scoped>
.shelf-item-card {
  display: flex;
  min-width: 0;
  align-items: center;
  padding: 6px 6px 6px 8px;
  border-radius: var(--radius-sm);
  cursor: grab;
  gap: 10px;
  user-select: none;
}

.shelf-item-card:hover {
  background-color: hsl(var(--foreground) / 5%);
}

.shelf-item-card--selected,
.shelf-item-card--selected:hover {
  background-color: hsl(var(--primary) / 14%);
}

.shelf-item-card--missing .shelf-item-card__preview,
.shelf-item-card--missing .shelf-item-card__name {
  opacity: 0.45;
}

.shelf-item-card__checkbox:not([data-state="checked"]) {
  border-color: hsl(var(--muted-foreground) / 50%);
}

.shelf-item-card__preview {
  display: flex;
  overflow: hidden;
  width: 30px;
  height: 30px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: 6px;
  color: hsl(var(--muted-foreground));
}

.shelf-item-card__preview-image {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.shelf-item-card__text {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 1px;
  line-height: 1.3;
}

.shelf-item-card__name,
.shelf-item-card__details {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.shelf-item-card__name {
  font-size: 12.5px;
  font-weight: 500;
}

.shelf-item-card__details {
  color: hsl(var(--muted-foreground));
  font-size: 11px;
  text-align: start;
}

.shelf-item-card__actions {
  display: flex;
  flex-shrink: 0;
  opacity: 0;
}

.shelf-item-card:hover .shelf-item-card__actions,
.shelf-item-card__actions:focus-within {
  opacity: 1;
}

.shelf-item-card__action {
  width: 26px;
  height: 26px;
}
</style>
