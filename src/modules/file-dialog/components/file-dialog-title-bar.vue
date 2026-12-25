<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  AppWindowIcon,
  EllipsisIcon,
  ExternalLinkIcon,
  XIcon,
} from '@lucide/vue';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useSystemIcon } from '@/composables/use-system-icon';

const APP_ICON_SIZE = 32;

const props = defineProps<{
  title: string;
  appName: string;
  appPath: string | null;
  canOpenInApp: boolean;
}>();

const emit = defineEmits<{
  openInApp: [];
  useWindowsDialog: [];
  cancel: [];
}>();

const { t } = useI18n();
const { systemIconSrc } = useSystemIcon({
  path: () => props.appPath ?? '',
  isDir: () => false,
  extension: () => 'exe',
  size: () => APP_ICON_SIZE,
  enabled: () => !!props.appPath,
});
const appText = computed(() => props.appName ? t('fileDialog.forApp', { app: props.appName }) : '');
</script>

<template>
  <header
    class="file-dialog-title-bar"
    data-tauri-drag-region
  >
    <div
      class="file-dialog-title-bar__app"
      data-tauri-drag-region
    >
      <img
        v-if="systemIconSrc"
        :src="systemIconSrc"
        alt=""
        class="file-dialog-title-bar__app-icon"
        draggable="false"
      >
      <AppWindowIcon
        v-else
        :size="18"
        class="file-dialog-title-bar__app-icon"
      />
      <span
        class="file-dialog-title-bar__title"
        :title="title"
        data-tauri-drag-region
      >{{ title }}</span>
      <span
        v-if="appText"
        class="file-dialog-title-bar__app-name"
        data-tauri-drag-region
      >{{ appText }}</span>
    </div>
    <slot />
    <div
      class="file-dialog-title-bar__spacer"
      data-tauri-drag-region
    />
    <DropdownMenu>
      <DropdownMenuTrigger as-child>
        <button
          type="button"
          class="file-dialog-title-bar__button"
          :aria-label="t('fileDialog.moreOptions')"
        >
          <EllipsisIcon :size="16" />
        </button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuItem
          :disabled="!canOpenInApp"
          @select="emit('openInApp')"
        >
          <ExternalLinkIcon :size="16" />
          {{ t('fileDialog.openInApp') }}
        </DropdownMenuItem>
        <DropdownMenuItem
          v-if="appName"
          @select="emit('useWindowsDialog')"
        >
          <AppWindowIcon :size="16" />
          {{ t('fileDialog.useWindowsDialogOnce') }}
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
    <button
      type="button"
      class="file-dialog-title-bar__button file-dialog-title-bar__button--close"
      :aria-label="t('common.cancel')"
      @click="emit('cancel')"
    >
      <XIcon :size="16" />
    </button>
  </header>
</template>

<style scoped>
.file-dialog-title-bar {
  display: flex;
  height: 46px;
  flex-shrink: 0;
  align-items: center;
  gap: 6px;
  padding-inline: 12px 8px;
  user-select: none;
}

.file-dialog-title-bar__app {
  display: flex;
  min-width: 0;
  max-width: 45%;
  flex-shrink: 0;
  align-items: center;
  border-inline-end: 1px solid hsl(var(--border));
  font-size: 13px;
  gap: 8px;
  margin-inline-end: 6px;
  padding-inline-end: 12px;
  white-space: nowrap;
}

.file-dialog-title-bar__app-icon {
  width: 18px;
  height: 18px;
  flex-shrink: 0;
  pointer-events: none;
}

.file-dialog-title-bar__title {
  overflow: hidden;
  min-width: 0;
  font-weight: 600;
  text-overflow: ellipsis;
}

.file-dialog-title-bar__app-name {
  overflow: hidden;
  min-width: 0;
  color: hsl(var(--muted-foreground));
  text-overflow: ellipsis;
}

.file-dialog-title-bar__spacer {
  min-width: 16px;
  height: 100%;
  flex: 1;
}

.file-dialog-title-bar__button {
  display: flex;
  width: 30px;
  height: 30px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
  color: hsl(var(--muted-foreground));
}

.file-dialog-title-bar__button:hover,
.file-dialog-title-bar__button[data-state="open"] {
  background-color: hsl(var(--foreground) / 6%);
  color: hsl(var(--foreground));
}

.file-dialog-title-bar__button:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: var(--ring-outline-offset);
}

.file-dialog-title-bar__button--close:hover {
  background-color: hsl(var(--destructive) / 85%);
  color: hsl(var(--destructive-foreground));
}

@media (width < 800px) {
  .file-dialog-title-bar__app-name {
    display: none;
  }
}
</style>
