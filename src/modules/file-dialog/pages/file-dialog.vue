<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import {
  computed, nextTick, onMounted, onUnmounted, provide, ref,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { AppWindowIcon, XIcon } from '@lucide/vue';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { useRouter } from 'vue-router';
import type { UnlistenFn } from '@tauri-apps/api/event';
import type { DirEntry } from '@/types/dir-entry';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import { FileBrowser } from '@/modules/navigator/components/file-browser';
import { NavigationPanelFrame } from '@/modules/navigator/components/navigation-panel';
import {
  navigationPanelLayoutKey,
  useNavigationPanelLayout,
} from '@/modules/navigator/components/navigation-panel/composables/use-navigation-panel-layout';
import { quickAccessOpenerKey } from '@/modules/nav-sidebar/composables/quick-access-opener';
import { provideNavigatorImageThumbnails } from '@/modules/navigator/composables/use-navigator-image-thumbnails';
import {
  hasBlockingDismissalLayersForNavigatorShortcuts,
  hasBlockingRekaDismissableLayersForNavigatorShortcuts,
  isExtendSelectionShortcutEvent,
} from '@/modules/navigator/utils/navigator-shortcut-guards';
import { resolveNavigatorFolderSettings } from '@/modules/navigator/utils/resolve-navigator-folder-settings';
import { useShortcutsStore } from '@/stores/runtime/shortcuts';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { whenAppInitialized } from '@/composables/use-init';
import { getPathDisplayValue, getPathLeafName, getParentPath } from '@/utils/normalize-path';
import {
  FILE_DIALOG_SESSION_ENDED_EVENT,
  FILE_DIALOG_SESSION_EVENT,
  getFileDialogSession,
  isFileDialogWindowLabel,
  showFileDialogWindow,
} from '../api';
import { useFileDialog } from '../composables/use-file-dialog';
import FileDialogControls from '../components/file-dialog-controls.vue';

type FileBrowserInstance = InstanceType<typeof FileBrowser>;

const { t } = useI18n();
const userSettingsStore = useUserSettingsStore();
const shortcutsStore = useShortcutsStore();
const currentWindow = getCurrentWebviewWindow();
const router = useRouter();

async function leaveFileDialogIfMainWindow() {
  if (!isFileDialogWindowLabel(currentWindow.label)) {
    await router.replace({ name: 'home' });
  }
}

const fileBrowserRef = ref<FileBrowserInstance | null>(null);
const nameInputRef = ref<{ $el: HTMLInputElement } | null>(null);
const fileDialog = useFileDialog(() => fileBrowserRef.value);

provideNavigatorImageThumbnails();
const navigationPanelLayout = useNavigationPanelLayout({ alwaysOpen: true });
provide(navigationPanelLayoutKey, navigationPanelLayout);
provide(quickAccessOpenerKey, {
  openPath: (path, isFile) => void fileDialog.openNavigablePath(path, isFile),
  currentPath: () => fileDialog.currentPath.value,
  opensTags: false,
});

const layout = computed(() => resolveNavigatorFolderSettings(
  userSettingsStore.userSettings.navigator,
  fileDialog.currentPath.value,
).layout);

const appName = computed(() => fileDialog.request.value?.appExecutable.replace(/\.exe$/i, '') ?? '');
const hasControls = computed(() => (fileDialog.request.value?.controls ?? []).some(control => control.visible));
const showFileTypes = computed(() => fileDialog.mode.value !== 'folder' && fileDialog.filters.value.length > 0);

const overwriteName = computed(() => getPathLeafName(fileDialog.overwriteTarget.value ?? ''));
const overwriteFolder = computed(() => getPathDisplayValue(getParentPath(fileDialog.overwriteTarget.value ?? '') ?? ''));

const fileTypeModel = computed({
  get: () => fileDialog.filterIndex.value,
  set: (index: number) => {
    fileDialog.filterIndex.value = index;
  },
});

function focusNameInput() {
  const input = nameInputRef.value?.$el;

  if (!input) {
    return;
  }

  input.focus();

  if (fileDialog.mode.value === 'save') {
    const dotIndex = input.value.lastIndexOf('.');
    input.setSelectionRange(0, dotIndex > 0 ? dotIndex : input.value.length);
  }
  else {
    input.select();
  }
}

async function loadSession() {
  const session = await getFileDialogSession();
  fileDialog.start(session);

  if (!session) {
    await leaveFileDialogIfMainWindow();
    return;
  }

  await whenAppInitialized();
  await nextTick();
  focusNameInput();
  await showFileDialogWindow();
}

function handleNameKeydown(event: KeyboardEvent) {
  if (event.key === 'Enter') {
    event.preventDefault();
    event.stopPropagation();
    void fileDialog.confirm();
  }
  else if (event.key === 'Escape') {
    event.preventDefault();
    event.stopPropagation();
    void cancelFileDialog();
  }
}

function paneAllowsShortcut(): boolean {
  return !hasBlockingDismissalLayersForNavigatorShortcuts()
    && !hasBlockingRekaDismissableLayersForNavigatorShortcuts();
}

function callPane(action: (pane: FileBrowserInstance) => void): boolean {
  const pane = fileBrowserRef.value;

  if (!pane || !paneAllowsShortcut()) {
    return false;
  }

  action(pane);
  return true;
}

/** `false` leaves the key to the focused control when nothing is selected. */
function callPaneWithSelection(action: (pane: FileBrowserInstance, entries: DirEntry[]) => void): boolean {
  const entries = fileBrowserRef.value?.selectedEntries ?? [];

  if (entries.length === 0) {
    return false;
  }

  return callPane(pane => action(pane, entries));
}

function navigatePane(
  method: 'navigateUp' | 'navigateDown' | 'navigateLeft' | 'navigateRight',
  event?: KeyboardEvent | MouseEvent,
): boolean {
  return callPane(pane => pane[method](isExtendSelectionShortcutEvent(event)));
}

function handleEscape(): boolean {
  if (document.querySelectorAll('[data-dismissable-layer]').length > 0) {
    return false;
  }

  if (fileBrowserRef.value?.isFilterOpen) {
    fileBrowserRef.value.closeFilter();
    return true;
  }

  void cancelFileDialog();
  return true;
}

async function cancelFileDialog() {
  fileDialog.cancel();

  if (!fileDialog.session.value) {
    await leaveFileDialogIfMainWindow();
  }
}

const SHORTCUT_IDS = [
  'navigateUp',
  'navigateDown',
  'navigateLeft',
  'navigateRight',
  'openSelected',
  'navigateHistoryBack',
  'navigateHistoryForward',
  'goUpDirectory',
  'selectAll',
  'copy',
  'cut',
  'paste',
  'delete',
  'deletePermanently',
  'rename',
  'createNewFile',
  'createNewDirectory',
  'toggleFilter',
  'toggleAddressBar',
  'reloadCurrentDirectory',
  'escape',
] as const;

function registerShortcutHandlers() {
  shortcutsStore.registerHandler('navigateUp', event => navigatePane('navigateUp', event));
  shortcutsStore.registerHandler('navigateDown', event => navigatePane('navigateDown', event));
  shortcutsStore.registerHandler('navigateLeft', event => navigatePane('navigateLeft', event));
  shortcutsStore.registerHandler('navigateRight', event => navigatePane('navigateRight', event));
  shortcutsStore.registerHandler('openSelected', () => callPane(pane => pane.openSelected()));
  shortcutsStore.registerHandler('navigateHistoryBack', () => callPane(pane => pane.goBack()));
  shortcutsStore.registerHandler('navigateHistoryForward', () => callPane(pane => pane.goForward()));
  shortcutsStore.registerHandler('goUpDirectory', () => callPane(pane => pane.navigateToParent()));
  shortcutsStore.registerHandler('selectAll', () => callPane(pane => pane.selectAll()));
  shortcutsStore.registerHandler('copy', () => callPaneWithSelection((pane, entries) => pane.copyItems(entries)));
  shortcutsStore.registerHandler('cut', () => callPaneWithSelection((pane, entries) => pane.cutItems(entries)));
  shortcutsStore.registerHandler('paste', () => callPane(pane => void pane.pasteItems(pane.currentPath)));
  shortcutsStore.registerHandler('delete', () => callPaneWithSelection((pane, entries) => void pane.deleteItems(entries, true)));
  shortcutsStore.registerHandler('deletePermanently', () => callPaneWithSelection((pane, entries) => void pane.deleteItems(entries, false)));
  shortcutsStore.registerHandler('rename', () => callPane((pane) => {
    const [firstSelected] = pane.selectedEntries;

    if (firstSelected) {
      pane.startRename(firstSelected);
    }
  }));
  shortcutsStore.registerHandler('createNewFile', () => callPane(pane => pane.openNewItemDialog('file')));
  shortcutsStore.registerHandler('createNewDirectory', () => callPane(pane => pane.openNewItemDialog('directory')));
  shortcutsStore.registerHandler('toggleFilter', () => callPane(pane => pane.focusFilter()));
  shortcutsStore.registerHandler('toggleAddressBar', () => callPane(pane => pane.openAddressBarEditor('path')));
  shortcutsStore.registerHandler('reloadCurrentDirectory', () => callPane(pane => pane.refresh()));
  shortcutsStore.registerHandler('escape', handleEscape);
}

function unregisterShortcutHandlers() {
  for (const shortcutId of SHORTCUT_IDS) {
    shortcutsStore.unregisterHandler(shortcutId);
  }
}

function handleNavigationPanelNavigate(path: string) {
  void fileBrowserRef.value?.navigateToPath(path);
}

const unlisteners: UnlistenFn[] = [];

onMounted(async () => {
  shortcutsStore.init();
  registerShortcutHandlers();
  unlisteners.push(await currentWindow.listen(FILE_DIALOG_SESSION_EVENT, () => {
    void loadSession();
  }));
  unlisteners.push(await currentWindow.listen(FILE_DIALOG_SESSION_ENDED_EVENT, () => {
    fileDialog.start(null);
    void leaveFileDialogIfMainWindow();
  }));
  await loadSession();
});

onUnmounted(() => {
  unregisterShortcutHandlers();
  navigationPanelLayout.disposeNavigationPanelLayout();

  for (const unlisten of unlisteners) {
    unlisten();
  }
});
</script>

<template>
  <div class="file-dialog">
    <header
      class="file-dialog__title-bar"
      data-tauri-drag-region
    >
      <span
        class="file-dialog__title"
        data-tauri-drag-region
      >{{ fileDialog.title.value }}</span>
      <span
        v-if="appName"
        class="file-dialog__app"
        data-tauri-drag-region
      >{{ appName }}</span>
      <button
        type="button"
        class="file-dialog__close"
        :aria-label="t('common.cancel')"
        @click="cancelFileDialog()"
      >
        <XIcon :size="16" />
      </button>
    </header>

    <div class="file-dialog__body">
      <NavigationPanelFrame
        :active-path="fileDialog.currentPath.value"
        @navigate="handleNavigationPanelNavigate"
      />
      <FileBrowser
        v-if="fileDialog.session.value"
        ref="fileBrowserRef"
        :key="fileDialog.session.value.id"
        class="file-dialog__browser"
        :tab="fileDialog.tab.value"
        :layout="layout"
        :is-active-pane="true"
        :entry-filter="fileDialog.entryFilter"
        :intercept-file-open="true"
        hide-status-bar
        @update:selected-entries="fileDialog.handleSelectionChange"
        @update:current-dir-entry="fileDialog.handleCurrentDirChange"
        @open-entry="fileDialog.handleOpenFile"
      />
    </div>

    <footer
      v-if="fileDialog.session.value"
      class="file-dialog__footer"
    >
      <FileDialogControls
        v-if="hasControls"
        :controls="fileDialog.request.value!.controls"
        :values="fileDialog.controlValues"
        @change="fileDialog.setControlValue"
      />
      <div class="file-dialog__name-row">
        <label
          class="file-dialog__name-label"
          for="file-dialog-name"
        >{{ fileDialog.nameLabel.value }}</label>
        <Input
          id="file-dialog-name"
          ref="nameInputRef"
          v-model="fileDialog.nameText.value"
          class="file-dialog__name-input"
          spellcheck="false"
          @keydown="handleNameKeydown"
        />
        <Select
          v-if="showFileTypes"
          v-model="fileTypeModel"
        >
          <SelectTrigger class="file-dialog__file-type">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="(filter, filterPosition) in fileDialog.filters.value"
              :key="filterPosition"
              :value="filterPosition + 1"
            >
              {{ filter.name || filter.spec }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
      <div class="file-dialog__actions">
        <Tooltip v-if="appName">
          <TooltipTrigger as-child>
            <Button
              variant="ghost"
              size="sm"
              class="file-dialog__windows-dialog"
              :disabled="fileDialog.isAnswered.value"
              @click="fileDialog.useWindowsDialog()"
            >
              <AppWindowIcon :size="16" />
              {{ t('fileDialog.windowsDialog') }}
            </Button>
          </TooltipTrigger>
          <TooltipContent>
            {{ t('fileDialog.useWindowsDialogOnce') }}
          </TooltipContent>
        </Tooltip>
        <span class="file-dialog__actions-spacer" />
        <Button
          variant="outline"
          :disabled="fileDialog.isAnswered.value"
          @click="cancelFileDialog()"
        >
          {{ t('common.cancel') }}
        </Button>
        <Button
          :disabled="fileDialog.isAnswered.value"
          @click="fileDialog.confirm()"
        >
          {{ fileDialog.okLabel.value }}
        </Button>
      </div>
    </footer>

    <Dialog
      :open="fileDialog.overwriteTarget.value !== null"
      @update:open="(open: boolean) => { if (!open) fileDialog.settleOverwrite(false) }"
    >
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{{ t('fileDialog.replaceTitle', { name: overwriteName }) }}</DialogTitle>
          <DialogDescription>
            {{ t('fileDialog.replaceDescription', { folder: overwriteFolder }) }}
          </DialogDescription>
        </DialogHeader>
        <DialogFooter>
          <Button
            variant="outline"
            @click="fileDialog.settleOverwrite(false)"
          >
            {{ t('common.cancel') }}
          </Button>
          <Button @click="fileDialog.settleOverwrite(true)">
            {{ t('conflictDialog.replace') }}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  </div>
</template>

<style scoped>
.file-dialog {
  display: flex;
  overflow: hidden;
  width: 100%;
  height: 100%;
  min-height: 0;
  flex-direction: column;
}

.file-dialog__title-bar {
  display: flex;
  height: 2.5rem;
  flex-shrink: 0;
  align-items: center;
  gap: 0.75rem;
  padding-inline: 1rem 0.375rem;
  user-select: none;
}

.file-dialog__title {
  overflow: hidden;
  font-size: 0.875rem;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-dialog__app {
  overflow: hidden;
  min-width: 0;
  flex: 1;
  color: hsl(var(--muted-foreground));
  font-size: 0.8125rem;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-dialog__close {
  display: flex;
  width: 2rem;
  height: 2rem;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
  color: hsl(var(--muted-foreground));
  margin-inline-start: auto;
}

.file-dialog__close:hover {
  background-color: hsl(var(--destructive) / 85%);
  color: hsl(var(--destructive-foreground));
}

.file-dialog__body {
  display: flex;
  min-height: 0;
  flex: 1;
  padding-inline: 0.5rem;
}

.file-dialog__browser {
  min-width: 0;
  flex: 1;
}

.file-dialog__footer {
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
  padding: 0.75rem 1rem;
  border-top: 1px solid hsl(var(--border));
  gap: 0.75rem;
}

.file-dialog__name-row {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.file-dialog__name-label {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
  font-size: 0.8125rem;
}

.file-dialog__name-input {
  height: 2.25rem;
  flex: 1;
}

.file-dialog__file-type {
  width: 16rem;
  height: 2.25rem;
  flex-shrink: 0;
}

.file-dialog__actions {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.file-dialog__actions-spacer {
  flex: 1;
}

.file-dialog__windows-dialog {
  color: hsl(var(--muted-foreground));
  gap: 0.375rem;
}
</style>
