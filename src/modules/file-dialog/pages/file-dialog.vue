<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import {
  computed, nextTick, onMounted, onUnmounted, reactive, ref, watch,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { useRouter } from 'vue-router';
import type { UnlistenFn } from '@tauri-apps/api/event';
import type { DirEntry } from '@/types/dir-entry';
import { FileBrowser } from '@/modules/navigator/components/file-browser';
import { provideNavigatorImageThumbnails } from '@/modules/navigator/composables/use-navigator-image-thumbnails';
import {
  hasBlockingDismissalLayersForNavigatorShortcuts,
  hasBlockingRekaDismissableLayersForNavigatorShortcuts,
  isExtendSelectionShortcutEvent,
} from '@/modules/navigator/utils/navigator-shortcut-guards';
import { resolveNavigatorFolderSettings } from '@/modules/navigator/utils/resolve-navigator-folder-settings';
import { useShortcutsStore } from '@/stores/runtime/shortcuts';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { whenAppInitialized } from '@/composables/use-init';
import { isVirtualLocationPath } from '@/utils/virtual-locations';
import {
  FILE_DIALOG_SESSION_ENDED_EVENT,
  FILE_DIALOG_SESSION_EVENT,
  getFileDialogSession,
  isFileDialogWindowLabel,
  openInMainWindow,
  showFileDialogWindow,
} from '../api';
import { useFileDialog } from '../composables/use-file-dialog';
import { usePreviewedFile } from '../composables/use-previewed-file';
import { fileTypeLabel, specIsForImages } from '../utils/file-dialog-names';
import FileDialogFooter from '../components/file-dialog-footer.vue';
import FileDialogPreview from '../components/file-dialog-preview.vue';
import FileDialogSidebar from '../components/file-dialog-sidebar.vue';
import FileDialogTabs from '../components/file-dialog-tabs.vue';
import FileDialogTitleBar from '../components/file-dialog-title-bar.vue';
import FileDialogToolbar from '../components/file-dialog-toolbar.vue';

type FileBrowserInstance = InstanceType<typeof FileBrowser>;

const { t } = useI18n();
const userSettingsStore = useUserSettingsStore();
const workspacesStore = useWorkspacesStore();
const shortcutsStore = useShortcutsStore();
const currentWindow = getCurrentWebviewWindow();
const router = useRouter();

async function leaveFileDialogIfMainWindow() {
  if (!isFileDialogWindowLabel(currentWindow.label)) {
    await router.replace({ name: 'home' });
  }
}

const fileBrowserRef = ref<FileBrowserInstance | null>(null);
const toolbarRef = ref<InstanceType<typeof FileDialogToolbar> | null>(null);
const footerRef = ref<InstanceType<typeof FileDialogFooter> | null>(null);
const fileDialog = useFileDialog(() => fileBrowserRef.value);
const { tabs, activeTabId } = fileDialog.tabs;

provideNavigatorImageThumbnails();

const chosenLayouts = reactive<Record<'images' | 'other', 'list' | 'grid' | null>>({
  images: 'grid',
  other: null,
});
const layoutKind = ref<'images' | 'other'>('other');
const layout = computed(() => chosenLayouts[layoutKind.value] ?? resolveNavigatorFolderSettings(
  userSettingsStore.userSettings.navigator,
  fileDialog.currentPath.value,
).layout);

const appName = computed(() => {
  const executableName = fileDialog.request.value?.appExecutable.replace(/\.exe$/i, '') ?? '';
  return executableName.charAt(0).toUpperCase() + executableName.slice(1);
});
const canOpenInApp = computed(() => !!fileDialog.currentPath.value && !isVirtualLocationPath(fileDialog.currentPath.value));
const selectedFiles = computed(() => fileDialog.selectedEntries.value.filter(entry => !entry.is_dir));
const previewedFile = usePreviewedFile(
  () => selectedFiles.value.at(-1),
  () => fileDialog.currentPath.value,
);
const otherTypeCount = computed(() => {
  if (fileDialog.mode.value === 'folder') {
    return 0;
  }

  return (fileBrowserRef.value?.entriesBeforeEntryFilter ?? []).filter(fileDialog.isOtherType).length;
});
const hidesEverything = computed(() => (
  otherTypeCount.value > 0 && fileBrowserRef.value?.entries.length === 0
));
const currentFilterLabel = computed(() => {
  const filter = fileDialog.filters.value[fileDialog.filterIndex.value - 1];
  return filter ? fileTypeLabel(filter) : '';
});

watch(() => !!previewedFile.value, async () => {
  const selectedPath = fileDialog.selectedEntries.value.at(-1)?.path;
  await nextTick();

  if (selectedPath) {
    await fileBrowserRef.value?.scrollToPath(selectedPath);
  }
});

function toggleLayout() {
  chosenLayouts[layoutKind.value] = layout.value === 'grid' ? 'list' : 'grid';
}

function setSearchQuery(query: string) {
  const pane = fileBrowserRef.value;

  if (!pane) {
    return;
  }

  if (!query) {
    pane.closeFilter();
    return;
  }

  pane.openFilter();
  pane.filterQuery = query;
}

function leaveSearch() {
  fileBrowserRef.value?.closeFilter();
  footerRef.value?.focusName();
}

async function loadSession() {
  const session = await getFileDialogSession();
  fileDialog.start(session);
  layoutKind.value = specIsForImages(fileDialog.currentFilterSpec.value) ? 'images' : 'other';

  if (!session) {
    await leaveFileDialogIfMainWindow();
    return;
  }

  await whenAppInitialized();
  const tabFolders = await workspacesStore.readStoredTabFolders();

  if (fileDialog.session.value !== session) {
    return;
  }

  fileDialog.tabs.addAppTabs(tabFolders);
  await nextTick();
  footerRef.value?.focusName();
  await showFileDialogWindow();

  if (fileDialog.session.value === session) {
    fileDialog.setWindowShown(true);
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
  'openNewTab',
  'closeCurrentTab',
  'switchToNextTab',
  'switchToPreviousTab',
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
  shortcutsStore.registerHandler('toggleFilter', () => callPane(() => toolbarRef.value?.focusSearch()));
  shortcutsStore.registerHandler('openNewTab', () => callPane(() => fileDialog.tabs.openTab()));
  shortcutsStore.registerHandler('closeCurrentTab', () => callPane(() => fileDialog.tabs.closeTab(activeTabId.value)));
  shortcutsStore.registerHandler('switchToNextTab', () => callPane(() => fileDialog.tabs.switchTab(1)));
  shortcutsStore.registerHandler('switchToPreviousTab', () => callPane(() => fileDialog.tabs.switchTab(-1)));
  shortcutsStore.registerHandler('toggleAddressBar', () => callPane(pane => pane.openAddressBarEditor('path')));
  shortcutsStore.registerHandler('reloadCurrentDirectory', () => callPane(pane => pane.refresh()));
  shortcutsStore.registerHandler('escape', handleEscape);
}

function unregisterShortcutHandlers() {
  for (const shortcutId of SHORTCUT_IDS) {
    shortcutsStore.unregisterHandler(shortcutId);
  }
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

  for (const unlisten of unlisteners) {
    unlisten();
  }
});
</script>

<template>
  <div class="file-dialog">
    <template v-if="fileDialog.session.value">
      <FileDialogTitleBar
        :title="fileDialog.title.value"
        :app-name="appName"
        :app-path="fileDialog.session.value.appPath"
        :can-open-in-app="canOpenInApp"
        @open-in-app="openInMainWindow(fileDialog.currentPath.value)"
        @use-windows-dialog="fileDialog.useWindowsDialog()"
        @cancel="cancelFileDialog()"
      >
        <FileDialogTabs
          :tabs="tabs"
          :active-tab-id="activeTabId"
          @select="activeTabId = $event"
          @close="fileDialog.tabs.closeTab"
          @add="fileDialog.tabs.openTab()"
        />
      </FileDialogTitleBar>

      <div class="file-dialog__body">
        <FileDialogSidebar
          :app-name="appName"
          :recent-folders="fileDialog.session.value.recentFolders"
          :current-path="fileDialog.currentPath.value"
          @open="fileDialog.openNavigablePath"
        />
        <div class="file-dialog__card">
          <FileDialogToolbar
            ref="toolbarRef"
            :path="fileBrowserRef?.pathInput ?? ''"
            :search-query="fileBrowserRef?.filterQuery ?? ''"
            :layout="layout"
            :can-go-back="fileBrowserRef?.canGoBack ?? false"
            :can-go-up="!!fileBrowserRef?.parentPath"
            @go-back="fileBrowserRef?.goBack()"
            @go-up="fileBrowserRef?.navigateToParent()"
            @navigate="fileBrowserRef?.navigateToPath($event)"
            @open-file="fileDialog.openNavigablePath($event, true)"
            @edit-path="fileBrowserRef?.openAddressBarEditor('path')"
            @create-folder="fileBrowserRef?.openNewItemDialog('directory')"
            @toggle-layout="toggleLayout"
            @update:search-query="setSearchQuery"
            @leave-search="leaveSearch"
            @open-match="fileBrowserRef?.openSelected()"
          />
          <div class="file-dialog__content">
            <div class="file-dialog__files">
              <FileBrowser
                ref="fileBrowserRef"
                :key="activeTabId"
                class="file-dialog__browser"
                :tab="fileDialog.activeTab.value"
                :layout="layout"
                :is-active-pane="true"
                :entry-filter="fileDialog.entryFilter"
                :is-entry-dimmed="fileDialog.isEntryDimmed"
                :intercept-file-open="true"
                :selects-first-match="fileDialog.mode.value !== 'save'"
                :rejects-path="fileDialog.rejectRecycleBin"
                hide-toolbar
                hide-status-bar
                @update:selected-entries="fileDialog.handleSelectionChange"
                @update:current-dir-entry="fileDialog.handleCurrentDirChange"
                @open-entry="fileDialog.handleOpenFile"
              />
              <div
                v-if="otherTypeCount > 0"
                class="file-dialog__other-types"
                :class="{ 'file-dialog__other-types--centered': hidesEverything }"
              >
                <span class="file-dialog__other-types-text">{{ fileDialog.showsOtherTypes.value
                  ? t('fileDialog.showingOtherTypes')
                  : t('fileDialog.hiddenByType', { type: currentFilterLabel }, otherTypeCount) }}</span>
                <button
                  type="button"
                  class="file-dialog__other-types-toggle"
                  @click="fileDialog.showsOtherTypes.value = !fileDialog.showsOtherTypes.value"
                >
                  {{ fileDialog.showsOtherTypes.value ? t('fileDialog.hideOtherTypes') : t('fileDialog.showOtherTypes') }}
                </button>
              </div>
            </div>
            <FileDialogPreview
              v-if="previewedFile"
              :entry="previewedFile"
            />
          </div>
        </div>
      </div>

      <FileDialogFooter
        ref="footerRef"
        v-model:name-text="fileDialog.nameText.value"
        v-model:filter-index="fileDialog.filterIndex.value"
        :mode="fileDialog.mode.value"
        :name-label="fileDialog.nameLabel.value"
        :ok-label="fileDialog.okLabel.value"
        :filters="fileDialog.filters.value"
        :controls="fileDialog.request.value?.controls ?? []"
        :control-values="fileDialog.controlValues"
        :selected-files="selectedFiles"
        :conflict="fileDialog.nameConflict.value"
        :can-confirm="fileDialog.canConfirm.value"
        :is-answered="fileDialog.isAnswered.value"
        @confirm="fileDialog.confirm()"
        @cancel="cancelFileDialog()"
        @use-free-name="fileDialog.useFreeName()"
        @change-control="fileDialog.setControlValue"
      />
    </template>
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

.file-dialog__body {
  display: flex;
  min-height: 0;
  flex: 1;
}

.file-dialog__card {
  display: flex;
  overflow: hidden;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  border: 1px solid hsl(var(--border));
  border-block-end: 0;
  border-inline-end: 0;
  border-start-start-radius: 10px;
}

.file-dialog__content {
  display: flex;
  min-height: 0;
  flex: 1;
}

.file-dialog__files {
  position: relative;
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
}

.file-dialog__browser {
  min-height: 0;
  flex: 1;
}

.file-dialog__other-types {
  display: flex;
  max-width: 100%;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  padding: 7px 12px;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  gap: 6px;
}

.file-dialog__other-types--centered {
  position: absolute;
  top: 50%;
  font-size: 13px;
  inset-inline: 0;
  transform: translateY(-50%);
}

.file-dialog__other-types-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-dialog__other-types-toggle {
  flex-shrink: 0;
  border-radius: 4px;
  color: color-mix(in oklch, hsl(var(--primary)), hsl(var(--foreground)) 45%);
  padding-inline: 4px;
}

.file-dialog__other-types-toggle:hover {
  text-decoration: underline;
}

.file-dialog__other-types-toggle:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
}
</style>
