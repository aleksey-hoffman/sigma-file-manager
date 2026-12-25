<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { FolderIcon, TriangleAlertIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import FileBrowserEntryIcon from '@/modules/navigator/components/file-browser/file-browser-entry-icon.vue';
import { isImageFile } from '@/modules/navigator/components/file-browser';
import { useNavigatorImageThumbnails } from '@/modules/navigator/composables/use-navigator-image-thumbnails';
import type { DirEntry } from '@/types/dir-entry';
import { getParentPath, getPathDisplayName, getPathLeafName } from '@/utils/normalize-path';
import { fileTypeLabel } from '../utils/file-dialog-names';
import type {
  FileDialogControl,
  FileDialogControlValue,
  FileDialogMode,
  FileTypeFilter,
} from '../types';
import FileDialogControls from './file-dialog-controls.vue';

const MAX_STACKED_FILES = 4;
const STACK_THUMBNAIL_SIZE = 64;

const props = defineProps<{
  mode: FileDialogMode;
  nameLabel: string;
  okLabel: string;
  filters: FileTypeFilter[];
  controls: FileDialogControl[];
  controlValues: Map<number, FileDialogControlValue>;
  selectedFiles: DirEntry[];
  conflict: {
    path: string;
    freePath: string;
  } | null;
  canConfirm: boolean;
  isAnswered: boolean;
}>();

const emit = defineEmits<{
  confirm: [];
  cancel: [];
  useFreeName: [];
  changeControl: [value: FileDialogControlValue];
}>();

const nameText = defineModel<string>('nameText', { required: true });
const filterIndex = defineModel<number>('filterIndex', { required: true });

const { t } = useI18n();
const { getImageThumbnail } = useNavigatorImageThumbnails();
const nameInputRef = ref<HTMLInputElement | null>(null);

const hasControls = computed(() => props.controls.some(control => control.visible));
const showFileTypes = computed(() => props.mode !== 'folder' && props.filters.length > 0);
const currentFilter = computed(() => props.filters[filterIndex.value - 1]);
const stackedFiles = computed(() => props.selectedFiles.slice(0, MAX_STACKED_FILES).map(entry => ({
  entry,
  thumbnail: isImageFile(entry) ? getImageThumbnail(entry, STACK_THUMBNAIL_SIZE) : undefined,
})));

function focusName() {
  const input = nameInputRef.value;

  if (!input) {
    return;
  }

  input.focus();

  if (props.mode === 'save') {
    const dotIndex = input.value.lastIndexOf('.');
    input.setSelectionRange(0, dotIndex > 0 ? dotIndex : input.value.length);
  }
  else {
    input.select();
  }
}

function handleUseFreeName() {
  emit('useFreeName');
  nameInputRef.value?.focus();
}

defineExpose({ focusName });
</script>

<template>
  <footer class="file-dialog-footer">
    <FileDialogControls
      v-if="hasControls"
      :controls="controls"
      :values="controlValues"
      @change="emit('changeControl', $event)"
    />
    <div
      v-if="conflict"
      class="file-dialog-footer__conflict"
      role="status"
    >
      <TriangleAlertIcon
        :size="16"
        class="file-dialog-footer__conflict-icon"
      />
      <span class="file-dialog-footer__conflict-text">{{ t('fileDialog.nameExists', {
        name: getPathLeafName(conflict.path),
        folder: getPathDisplayName(getParentPath(conflict.path) ?? ''),
      }) }}</span>
      <button
        type="button"
        class="file-dialog-footer__link"
        @click="handleUseFreeName"
      >
        {{ t('fileDialog.useFreeName', { name: getPathLeafName(conflict.freePath) }) }}
      </button>
    </div>
    <div class="file-dialog-footer__row">
      <div
        class="file-dialog-footer__name"
        :class="{ 'file-dialog-footer__name--conflict': conflict }"
      >
        <FolderIcon
          v-if="mode === 'folder'"
          :size="16"
          class="file-dialog-footer__name-icon"
        />
        <span
          v-else-if="stackedFiles.length > 0"
          class="file-dialog-footer__stack"
        >
          <span
            v-for="file in stackedFiles"
            :key="file.entry.path"
            class="file-dialog-footer__stack-item"
          >
            <img
              v-if="file.thumbnail"
              :src="file.thumbnail"
              alt=""
              class="file-dialog-footer__stack-image"
              draggable="false"
            >
            <FileBrowserEntryIcon
              v-else
              :entry="file.entry"
              :size="16"
            />
          </span>
        </span>
        <input
          ref="nameInputRef"
          v-model="nameText"
          class="file-dialog-footer__name-input"
          :placeholder="nameLabel"
          :aria-label="nameLabel"
          :aria-invalid="conflict ? true : undefined"
          autocomplete="off"
          spellcheck="false"
          @keydown.enter.prevent.stop="emit('confirm')"
          @keydown.esc.prevent.stop="emit('cancel')"
        >
        <Select
          v-if="showFileTypes"
          v-model="filterIndex"
        >
          <SelectTrigger class="file-dialog-footer__file-type">
            <SelectValue>{{ currentFilter ? fileTypeLabel(currentFilter) : '' }}</SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="(filter, filterPosition) in filters"
              :key="filterPosition"
              :value="filterPosition + 1"
            >
              {{ filter.name || filter.spec }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
      <Button
        variant="outline"
        class="file-dialog-footer__button"
        :disabled="isAnswered"
        @click="emit('cancel')"
      >
        {{ t('common.cancel') }}
      </Button>
      <Button
        class="file-dialog-footer__button file-dialog-footer__button--confirm"
        :disabled="!canConfirm"
        :title="okLabel"
        @click="emit('confirm')"
      >
        <span class="file-dialog-footer__button-text">{{ okLabel }}</span>
      </Button>
    </div>
  </footer>
</template>

<style scoped>
.file-dialog-footer {
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
  padding: 10px 12px 12px;
  border-top: 1px solid hsl(var(--border));
  gap: 9px;
}

.file-dialog-footer__conflict {
  display: flex;
  min-width: 0;
  align-items: center;
  color: hsl(var(--warning));
  font-size: 12.5px;
  gap: 8px;
}

.file-dialog-footer__conflict-icon {
  flex-shrink: 0;
}

.file-dialog-footer__conflict-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-dialog-footer__link {
  overflow: hidden;
  min-width: 90px;
  border-radius: 4px;
  color: color-mix(in oklch, hsl(var(--primary)), hsl(var(--foreground)) 45%);
  padding-inline: 4px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-dialog-footer__link:hover {
  text-decoration: underline;
}

.file-dialog-footer__link:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
}

.file-dialog-footer__row {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 8px;
}

.file-dialog-footer__name {
  display: flex;
  min-width: 0;
  height: 38px;
  flex: 1;
  align-items: center;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-md);
  background-color: hsl(var(--input));
  gap: 9px;
  padding-inline: 12px 5px;
}

.file-dialog-footer__name:focus-within {
  border-color: hsl(var(--primary));
}

.file-dialog-footer__name--conflict,
.file-dialog-footer__name--conflict:focus-within {
  border-color: hsl(var(--warning) / 70%);
}

.file-dialog-footer__name-icon {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
}

.file-dialog-footer__stack {
  display: flex;
  flex-shrink: 0;
  margin-inline-start: -5px;
}

.file-dialog-footer__stack-item {
  display: flex;
  overflow: hidden;
  width: 26px;
  height: 26px;
  align-items: center;
  justify-content: center;
  border: 2px solid hsl(var(--input));
  border-radius: var(--radius-sm);
  background-color: hsl(var(--input));
}

.file-dialog-footer__stack-item + .file-dialog-footer__stack-item {
  margin-inline-start: -9px;
}

.file-dialog-footer__stack-image {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.file-dialog-footer__name-input {
  min-width: 0;
  height: 100%;
  flex: 1;
  border: 0;
  background: none;
  font-size: 13.5px;
  outline: 0;
}

.file-dialog-footer__name-input::placeholder {
  color: hsl(var(--muted-foreground));
}

.file-dialog-footer__file-type {
  width: auto;
  max-width: min(45%, 240px);
  height: 28px;
  flex-shrink: 0;
  padding: 0 9px;
  border: 0;
  border-radius: var(--radius-sm);
  background-color: hsl(var(--foreground) / 7%);
  font-size: 12px;
  gap: 7px;
}

.file-dialog-footer__file-type:hover {
  background-color: hsl(var(--foreground) / 12%);
}

.file-dialog-footer__button {
  height: 38px;
  flex-shrink: 0;
}

.file-dialog-footer__button--confirm {
  min-width: 104px;
  max-width: 220px;
}

.file-dialog-footer__button-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

@media (width < 760px) {
  .file-dialog-footer__file-type {
    max-width: 40%;
  }

  .file-dialog-footer__button--confirm {
    max-width: 150px;
  }
}
</style>
