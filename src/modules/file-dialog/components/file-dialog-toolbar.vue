<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { ref } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  ArrowLeftIcon,
  ArrowUpIcon,
  FolderPlusIcon,
  LayoutGridIcon,
  ListIcon,
  SearchIcon,
  XIcon,
} from '@lucide/vue';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { ContextMenuShortcut } from '@/components/ui/context-menu';
import FileBrowserToolbarAddressBar from '@/modules/navigator/components/file-browser/file-browser-toolbar-address-bar.vue';
import { useShortcutsStore } from '@/stores/runtime/shortcuts';

defineProps<{
  path: string;
  searchQuery: string;
  layout: 'list' | 'grid';
  canGoBack: boolean;
  canGoUp: boolean;
}>();

const emit = defineEmits<{
  'goBack': [];
  'goUp': [];
  'navigate': [path: string];
  'openFile': [path: string];
  'editPath': [];
  'createFolder': [];
  'toggleLayout': [];
  'update:searchQuery': [query: string];
  'leaveSearch': [];
  'openMatch': [];
}>();

const { t } = useI18n();
const shortcutsStore = useShortcutsStore();
const searchInputRef = ref<HTMLInputElement | null>(null);

defineExpose({
  focusSearch: () => searchInputRef.value?.focus(),
});
</script>

<template>
  <div class="file-dialog-toolbar">
    <Tooltip>
      <TooltipTrigger as-child>
        <button
          type="button"
          class="file-dialog-toolbar__button file-dialog-toolbar__button--directional"
          :aria-label="t('fileBrowser.goBack')"
          :disabled="!canGoBack"
          @click="emit('goBack')"
        >
          <ArrowLeftIcon :size="16" />
        </button>
      </TooltipTrigger>
      <TooltipContent>
        {{ t('fileBrowser.goBack') }}
        <ContextMenuShortcut>{{ shortcutsStore.getShortcutLabel('navigateHistoryBack') }}</ContextMenuShortcut>
      </TooltipContent>
    </Tooltip>
    <Tooltip>
      <TooltipTrigger as-child>
        <button
          type="button"
          class="file-dialog-toolbar__button"
          :aria-label="t('fileBrowser.goUp')"
          :disabled="!canGoUp"
          @click="emit('goUp')"
        >
          <ArrowUpIcon :size="16" />
        </button>
      </TooltipTrigger>
      <TooltipContent>
        {{ t('fileBrowser.goUp') }}
        <ContextMenuShortcut>{{ shortcutsStore.getShortcutLabel('goUpDirectory') }}</ContextMenuShortcut>
      </TooltipContent>
    </Tooltip>
    <FileBrowserToolbarAddressBar
      class="file-dialog-toolbar__address-bar"
      :current-path="path"
      @navigate="emit('navigate', $event)"
      @open-file="emit('openFile', $event)"
      @edit="emit('editPath')"
    />
    <label class="file-dialog-toolbar__search">
      <SearchIcon
        :size="16"
        class="file-dialog-toolbar__search-icon"
      />
      <input
        ref="searchInputRef"
        class="file-dialog-toolbar__search-input"
        :value="searchQuery"
        :placeholder="t('common.search')"
        :aria-label="t('common.search')"
        autocomplete="off"
        spellcheck="false"
        @input="emit('update:searchQuery', ($event.target as HTMLInputElement).value)"
        @keydown.esc.prevent.stop="emit('leaveSearch')"
        @keydown.enter.prevent.stop="emit('openMatch')"
        @keydown.down.prevent.stop="searchInputRef?.blur()"
      >
      <button
        v-if="searchQuery"
        type="button"
        class="file-dialog-toolbar__search-clear"
        :aria-label="t('globalSearch.clearSearchField')"
        @click="emit('update:searchQuery', '')"
      >
        <XIcon :size="14" />
      </button>
      <kbd
        v-else
        class="file-dialog-toolbar__search-shortcut"
      >{{ shortcutsStore.getShortcutLabel('toggleFilter') }}</kbd>
    </label>
    <Tooltip>
      <TooltipTrigger as-child>
        <button
          type="button"
          class="file-dialog-toolbar__button"
          :aria-label="t('fileBrowser.newItem.directory')"
          @click="emit('createFolder')"
        >
          <FolderPlusIcon :size="16" />
        </button>
      </TooltipTrigger>
      <TooltipContent>
        {{ t('fileBrowser.newItem.directory') }}
        <ContextMenuShortcut>{{ shortcutsStore.getShortcutLabel('createNewDirectory') }}</ContextMenuShortcut>
      </TooltipContent>
    </Tooltip>
    <Tooltip>
      <TooltipTrigger as-child>
        <button
          type="button"
          class="file-dialog-toolbar__button"
          :aria-label="layout === 'grid' ? t('common.list') : t('common.grid')"
          @click="emit('toggleLayout')"
        >
          <component
            :is="layout === 'grid' ? ListIcon : LayoutGridIcon"
            :size="16"
          />
        </button>
      </TooltipTrigger>
      <TooltipContent>
        {{ layout === 'grid' ? t('common.list') : t('common.grid') }}
      </TooltipContent>
    </Tooltip>
  </div>
</template>

<style scoped>
.file-dialog-toolbar {
  display: flex;
  height: 48px;
  flex-shrink: 0;
  align-items: center;
  border-bottom: 1px solid hsl(var(--border));
  gap: 4px;
  padding-inline: 10px;
}

.file-dialog-toolbar__button {
  display: flex;
  width: 30px;
  height: 30px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
  color: hsl(var(--muted-foreground));
}

.file-dialog-toolbar__button:not(:disabled):hover {
  background-color: hsl(var(--foreground) / 6%);
  color: hsl(var(--foreground));
}

.file-dialog-toolbar__button:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: -2px;
}

.file-dialog-toolbar__button:disabled {
  opacity: 0.35;
}

.file-dialog-toolbar__button--directional:dir(rtl) {
  transform: scaleX(-1);
}

.file-dialog-toolbar__address-bar {
  min-width: 0;
  flex: 1;
}

.file-dialog-toolbar__search {
  display: flex;
  width: 210px;
  height: 36px;
  flex-shrink: 0;
  align-items: center;
  border: 1px solid hsl(var(--border) / 50%);
  border-radius: var(--radius-md);
  background-color: hsl(var(--background) / 50%);
  color: hsl(var(--muted-foreground));
  cursor: text;
  gap: 8px;
  margin-inline: 4px;
  padding-inline: 10px 6px;
}

.file-dialog-toolbar__search:focus-within {
  border-color: hsl(var(--primary));
}

.file-dialog-toolbar__search-icon {
  flex-shrink: 0;
}

.file-dialog-toolbar__search-input {
  width: 100%;
  min-width: 0;
  border: 0;
  background: none;
  color: hsl(var(--foreground));
  font-size: 13px;
  outline: 0;
}

.file-dialog-toolbar__search-clear {
  display: flex;
  width: 22px;
  height: 22px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
}

.file-dialog-toolbar__search-clear:hover {
  background-color: hsl(var(--foreground) / 8%);
}

.file-dialog-toolbar__search-shortcut {
  flex-shrink: 0;
  padding: 3px 5px;
  border-radius: 4px;
  background-color: hsl(var(--foreground) / 8%);
  font-family: inherit;
  font-size: 11px;
  line-height: 1;
  white-space: nowrap;
}

.file-dialog-toolbar__search-shortcut:empty {
  display: none;
}

@media (width < 900px) {
  .file-dialog-toolbar__search {
    width: 140px;
  }

  .file-dialog-toolbar__search-shortcut {
    display: none;
  }
}

@media (width < 640px) {
  .file-dialog-toolbar__search {
    width: 100px;
  }
}
</style>
