<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { motion } from '@/utils/motion';
import { computed, ref } from 'vue';
import type { DirEntry } from '@/types/dir-entry';
import type { Tab } from '@/types/workspaces';
import { getScrollRestorationKey } from '@/stores/runtime/scroll-restoration';
import { useFileBrowser } from './composables/use-file-browser';
import { useOpenCopiedPath } from './composables/use-open-copied-path';
import { provideFileBrowserContext } from './composables/use-file-browser-context';
import FileBrowserContent from './file-browser-content.vue';
import FileBrowserToolbar from './file-browser-toolbar.vue';
import FileBrowserStatusBar from './file-browser-status-bar.vue';
import { useExternalClipboardContext } from '@/modules/navigator/components/clipboard-toolbar/external-clipboard-context';
import FileBrowserRenameDialog from './file-browser-rename-dialog.vue';
import FileBrowserNewItemDialog from './file-browser-new-item-dialog.vue';
import FileBrowserOpenWithDialog from './file-browser-open-with-dialog.vue';
import FileBrowserInboundDragOverlay from './file-browser-inbound-drag-overlay.vue';
import FileBrowserConflictDialog from './file-browser-conflict-dialog.vue';
import FileBrowserTopLevelConflictDialog from './file-browser-top-level-conflict-dialog.vue';
import DeleteConfirmDialog from './delete-confirm-dialog.vue';
import AddressBarEditorDialog from './address-bar-editor-dialog.vue';
import type { AddressBarEditorMode } from './address-bar-editor-utils';
import type { FileBrowserEntryRank } from './file-browser-entry-groups';
import ArchiveOptionsDialog, { type ArchiveOptions } from './archive-options-dialog.vue';

const props = withDefaults(defineProps<{
  tab?: Tab;
  paneIndex?: number;
  layout?: 'list' | 'grid';
  externalEntries?: DirEntry[];
  basePath?: string;
  hideToolbar?: boolean;
  hideStatusBar?: boolean;
  entryDescription?: (entry: DirEntry) => string | undefined;
  trackRelativeTime?: boolean;
  isActivePane?: boolean;
  isSplitView?: boolean;
  entryFilter?: (entry: DirEntry) => boolean;
  isEntryDimmed?: (entry: DirEntry) => boolean;
  entryRank?: FileBrowserEntryRank;
  interceptFileOpen?: boolean;
  selectsFirstMatch?: boolean;
  rejectsPath?: (path: string) => boolean;
}>(), {
  tab: undefined,
  paneIndex: undefined,
  layout: undefined,
  externalEntries: undefined,
  basePath: undefined,
  entryDescription: undefined,
  trackRelativeTime: true,
  isActivePane: undefined,
  isSplitView: false,
  entryFilter: undefined,
  isEntryDimmed: undefined,
  entryRank: undefined,
  interceptFileOpen: false,
  selectsFirstMatch: true,
  rejectsPath: undefined,
});

const emit = defineEmits<{
  'update:selectedEntries': [entries: DirEntry[]];
  'update:currentDirEntry': [entry: DirEntry | null];
  'openEntry': [entry: DirEntry];
}>();

const fileBrowserRef = ref<HTMLElement | null>(null);
const addressBarEditorRef = ref<InstanceType<typeof AddressBarEditorDialog> | null>(null);

function getScrollStateKey(): string | undefined {
  return props.tab ? getScrollRestorationKey('navigator', props.tab.id, props.paneIndex ?? 0) : undefined;
}

const fb = useFileBrowser({
  tab: () => props.tab,
  layout: () => props.layout,
  externalEntries: props.externalEntries ? () => props.externalEntries! : undefined,
  basePath: props.basePath !== undefined ? () => props.basePath! : undefined,
  onSelectedEntriesChange: entries => emit('update:selectedEntries', entries),
  onCurrentDirEntryChange: entry => emit('update:currentDirEntry', entry),
  onOpenEntry: entry => emit('openEntry', entry),
  componentRef: fileBrowserRef,
  isDefaultPane: props.paneIndex === 0 || props.paneIndex === undefined,
  isActivePane: () => props.isActivePane ?? (props.paneIndex === 0 || props.paneIndex === undefined),
  entryDescription: props.entryDescription,
  scrollStateKey: getScrollStateKey,
  entryFilter: () => props.entryFilter,
  entryRank: () => props.entryRank,
  interceptFileOpen: props.interceptFileOpen,
  selectsFirstMatch: () => props.selectsFirstMatch,
  rejectsPath: path => props.rejectsPath?.(path) ?? false,
});

const externalClipboardContext = useExternalClipboardContext();

const folderOptionsPath = computed(() => {
  if (props.tab?.type === 'search') {
    return '';
  }

  return fb.currentPath.value;
});

const reserveExternalClipboardFootprint = computed(() => !fb.isExternalMode
  && !props.hideStatusBar
  && (props.paneIndex === 0 || props.paneIndex === undefined));

const footerStyle = computed(() => {
  const footprintPx = reserveExternalClipboardFootprint.value
    ? (externalClipboardContext?.restFootprintPx.value ?? 0)
    : 0;

  return footprintPx > 0
    ? { '--external-clipboard-footprint': `${footprintPx}px` }
    : undefined;
});

const deleteIsOpen = fb.deleteConfirm.isOpen;
const deletePendingPaths = fb.deleteConfirm.pendingPaths;

const showArchiveOptions = ref(false);
const archiveNeedsPassword = ref(false);
const archiveNeedsEncoding = ref(false);
const archiveDetectedEncoding = ref<string | undefined>(undefined);
const archiveOptionsResolver = ref<((options: ArchiveOptions | null) => void) | null>(null);

function requestArchiveOptions(
  needsPassword = false,
  needsEncoding = false,
  detectedEncoding?: string,
): Promise<ArchiveOptions | null> {
  archiveNeedsPassword.value = needsPassword;
  archiveNeedsEncoding.value = needsEncoding;
  archiveDetectedEncoding.value = detectedEncoding;
  showArchiveOptions.value = true;
  return new Promise((resolve) => {
    archiveOptionsResolver.value = resolve;
  });
}

function onArchiveOptionsConfirmed(options: ArchiveOptions) {
  showArchiveOptions.value = false;
  const resolve = archiveOptionsResolver.value;
  archiveOptionsResolver.value = null;
  resolve?.(options);
}

function onArchiveOptionsCancelled() {
  showArchiveOptions.value = false;
  const resolve = archiveOptionsResolver.value;
  archiveOptionsResolver.value = null;
  resolve?.(null);
}

const { openCopiedPath } = useOpenCopiedPath({
  openDirectory: fb.navigateToPath,
  openFile: fb.openFile,
});

function openAddressBarEditor(mode: AddressBarEditorMode) {
  addressBarEditorRef.value?.open(mode);
}

function openNewDirectory() {
  if (fb.error.value) {
    return;
  }

  fb.openNewItemDialog('directory');
}

function openNewFile() {
  if (fb.error.value) {
    return;
  }

  fb.openNewItemDialog('file');
}

async function revealAddressBarEntry(parentPath: string, entryPath: string) {
  fb.armFocusRevealStaleRestoreGuard();
  fb.requestFocusEntryAfterRefresh(parentPath, entryPath);
  await fb.navigateToPath(parentPath);
}

provideFileBrowserContext({
  showHiddenFiles: fb.showHiddenFiles,
  grouping: fb.grouping,
  entries: fb.entries,
  directoryEntryCount: computed(() => fb.dirContents.value?.total_count ?? 0),
  currentPath: fb.currentPath,
  isLoading: fb.isLoading,
  isLinkMetadataLoading: fb.isLinkMetadataLoading,
  isMediaSortLoading: fb.isMediaSortLoading,
  isDirectoryEmpty: fb.isDirectoryEmpty,
  error: fb.error,
  selectedEntries: fb.selectedEntries,
  isEntrySelected: fb.isEntrySelected,
  isEntryDimmed: entry => props.isEntryDimmed?.(entry) ?? false,
  contextMenu: fb.contextMenu,
  getImageThumbnail: fb.getImageThumbnail,
  getImageThumbnailPlaceholder: fb.getImageThumbnailPlaceholder,
  shouldShowImageThumbnailFallback: fb.shouldShowImageThumbnailFallback,
  cancelImageThumbnail: fb.cancelImageThumbnail,
  getVideoThumbnail: fb.getVideoThumbnail,
  cancelVideoThumbnail: fb.cancelVideoThumbnail,
  getShellThumbnail: fb.getShellThumbnail,
  cancelShellThumbnail: fb.cancelShellThumbnail,
  setEntriesContainerRef: fb.setEntriesContainerRef,
  setScrollViewportRef: fb.setScrollViewportRef,
  handleVirtualScroll: fb.handleVirtualScroll,
  virtualRows: fb.virtualRows,
  visibleVirtualRows: fb.visibleVirtualRows,
  tabStopPath: fb.tabStopPath,
  activeGridSectionRow: fb.activeGridSectionRow,
  virtualTotalSize: fb.virtualTotalSize,
  virtualOffsetY: fb.virtualOffsetY,
  virtualSpacerStyle: fb.virtualSpacerStyle,
  virtualWindowStyle: fb.virtualWindowStyle,
  virtualGridColumnCount: fb.virtualGridColumnCount,
  onEntryMouseDown: fb.onEntryMouseDown,
  onEntryMouseUp: fb.onEntryMouseUp,
  handleEntriesContainerPointerDown: fb.handleEntriesContainerPointerDown,
  increaseFileViewGaps: fb.increaseFileViewGaps,
  handleEntryFocus: fb.handleEntryFocus,
  handleEntryContextMenu: fb.handleEntryContextMenu,
  handleBackgroundContextMenu: fb.handleBackgroundContextMenu,
  closeContextMenu: fb.closeContextMenu,
  onContextMenuAction: fb.onContextMenuAction,
  openProperties: fb.openProperties,
  createLinksForEntries: fb.createLinksForEntries,
  openOpenWithDialog: fb.openOpenWithDialog,
  openNewItemDialog: fb.openNewItemDialog,
  navigateToHome: fb.navigateToHome,
  refresh: fb.refresh,
  requestFocusEntryAfterRefresh: fb.requestFocusEntryAfterRefresh,
  entryDescription: props.entryDescription,
  requestArchiveOptions,
  requestConflictResolution: loadConflicts => fb.showConflictDialog('copy', loadConflicts),
});

defineExpose({
  rootElement: fileBrowserRef,
  isFilterOpen: fb.isFilterOpen,
  filterQuery: fb.filterQuery,
  currentPath: fb.currentPath,
  pathInput: fb.pathInput,
  parentPath: fb.parentPath,
  canGoBack: fb.canGoBack,
  entries: fb.entries,
  entriesBeforeEntryFilter: fb.entriesBeforeEntryFilter,
  selectedEntries: fb.selectedEntries,
  toggleFilter: fb.toggleFilter,
  focusFilter: fb.focusFilter,
  openFilter: fb.openFilter,
  closeFilter: fb.closeFilter,
  navigateToPath: fb.navigateToPath,
  openAddressBarEditor,
  openCopiedPath,
  openFile: fb.openFile,
  clearSelection: fb.clearSelection,
  selectAll: fb.selectAll,
  scrollToPath: fb.scrollToPath,
  requestFocusEntryAfterRefresh: fb.requestFocusEntryAfterRefresh,
  armFocusRevealStaleRestoreGuard: fb.armFocusRevealStaleRestoreGuard,
  getFocusedEntryRect: fb.getFocusedEntryRect,
  selectEntryNearestTo: fb.selectEntryNearestTo,
  navigateUp: fb.navigateUp,
  navigateDown: fb.navigateDown,
  navigateLeft: fb.navigateLeft,
  navigateRight: fb.navigateRight,
  openSelected: fb.openSelected,
  goBack: fb.goBack,
  goForward: fb.goForward,
  navigateToParent: fb.navigateToParent,
  openNewItemDialog: fb.openNewItemDialog,
  copyItems: fb.copyItems,
  cutItems: fb.cutItems,
  pasteItems: fb.pasteItems,
  deleteItems: fb.deleteItems,
  startRename: fb.startRename,
  quickView: fb.quickView,
  printEntry: fb.printEntry,
  openProperties: fb.openProperties,
  performSelectionAction: fb.performSelectionAction,
  refresh: fb.refresh,
});
</script>

<template>
  <div
    ref="fileBrowserRef"
    class="file-browser"
  >
    <FileBrowserToolbar
      v-if="!hideToolbar"
      v-model:path-input="fb.pathInput.value"
      v-model:filter-query="fb.filterQuery.value"
      v-model:is-filter-open="fb.isFilterOpen.value"
      :focus-filter-input="fb.shouldFocusFilterInput.value"
      :can-go-back="fb.canGoBack.value"
      :can-go-forward="fb.canGoForward.value"
      :can-go-up="!!fb.parentPath.value"
      :is-loading="fb.isLoading.value || fb.isRefreshing.value"
      :is-split-view="props.isSplitView"
      :folder-path="folderOptionsPath"
      @go-back="fb.goBack"
      @go-forward="fb.goForward"
      @go-up="fb.navigateToParent"
      @go-home="fb.navigateToHome"
      @refresh="fb.refresh"
      @submit-path="fb.handlePathSubmit"
      @navigate-to="fb.navigateToPath"
      @open-file="fb.openFile"
      @open-address-editor="openAddressBarEditor('path')"
      @create-new-directory="openNewDirectory"
      @create-new-file="openNewFile"
      @filter-input-focused="fb.clearFilterInputFocusRequest"
    />
    <AddressBarEditorDialog
      ref="addressBarEditorRef"
      :current-path="fb.pathInput.value"
      :current-dir-contents="fb.dirContents.value"
      @open-directory="fb.navigateToPath"
      @open-file="fb.openFile"
      @reveal="revealAddressBarEntry"
    />

    <FileBrowserContent
      :layout="props.layout"
      :track-relative-time="props.trackRelativeTime"
    />

    <div
      v-if="!hideStatusBar"
      class="file-browser__footer"
      :style="footerStyle"
    >
      <FileBrowserStatusBar
        :dir-contents="fb.dirContents.value"
        :filtered-count="fb.entries.value.length"
        :selected-count="fb.selectedEntries.value.length"
        :selected-entries="fb.selectedEntries.value"
        :is-split-view="props.isSplitView"
        :is-active-pane="props.isActivePane ?? true"
        class="file-browser__status-bar"
        @select-all="fb.selectAll"
        @deselect-all="fb.clearSelection"
        @remove-from-selection="fb.removeFromSelection"
      />
    </div>

    <FileBrowserRenameDialog
      v-model:open="fb.isRenameDialogOpen.value"
      :entry="fb.renameState.value.entry"
      @confirm="fb.handleRenameConfirm"
      @cancel="fb.handleRenameCancel"
    />

    <FileBrowserNewItemDialog
      v-model:open="fb.isNewItemDialogOpen.value"
      :type="fb.newItemDialogState.value.type"
      @confirm="fb.handleNewItemConfirm"
      @cancel="fb.handleNewItemCancel"
    />

    <FileBrowserOpenWithDialog
      v-model:open="fb.openWithState.value.isOpen"
      :entries="fb.openWithState.value.entries"
      @close="fb.closeOpenWithDialog"
    />

    <Transition
      name="cross-pane-drop-overlay"
      :css="!!motion.standard"
    >
      <div
        v-if="fb.isCrossPaneTarget.value && !fb.isExternalMode"
        class="cross-pane-drop-overlay"
      />
    </Transition>

    <FileBrowserInboundDragOverlay
      v-if="!fb.isExternalMode"
      :is-active="fb.isExternalDragActive.value"
      :item-count="fb.externalDragItemCount.value"
      :operation-type="fb.externalDragOperationType.value"
      :is-copy-only="fb.isCopyOnlyDrop.value"
      :current-dir-locked="fb.isCurrentDirLocked.value"
      :targeting-entry="fb.isTargetingEntry.value"
    />

    <FileBrowserConflictDialog
      v-model:open="fb.conflictDialogState.value.isOpen"
      :conflicts="fb.conflictDialogState.value.conflicts"
      :operation-type="fb.conflictDialogState.value.operationType || 'copy'"
      :is-checking-conflicts="fb.conflictDialogState.value.isCheckingConflicts"
      @resolve="fb.handleConflictResolution"
      @cancel="fb.handleConflictCancel"
    />

    <FileBrowserTopLevelConflictDialog
      v-model:open="fb.topLevelNameConflictDialogState.value.isOpen"
      :conflicts="fb.topLevelNameConflictDialogState.value.conflicts"
      @rename="fb.handleTopLevelNameConflictRename"
      @merge="fb.handleTopLevelNameConflictMerge"
      @cancel="fb.handleTopLevelNameConflictCancel"
    />

    <DeleteConfirmDialog
      :open="deleteIsOpen"
      :paths="deletePendingPaths"
      :protected-items="fb.deleteConfirm.isProtected.value"
      :trash-unavailable="fb.deleteConfirm.isTrashUnavailable.value"
      @update:open="fb.deleteConfirm.handleOpenChange"
      @confirm="fb.deleteConfirm.handleConfirm"
    />

    <ArchiveOptionsDialog
      :open="showArchiveOptions"
      :needs-password="archiveNeedsPassword"
      :needs-encoding="archiveNeedsEncoding"
      :detected-encoding="archiveDetectedEncoding"
      @update:open="(open: boolean) => { if (!open) onArchiveOptionsCancelled() }"
      @confirm="onArchiveOptionsConfirmed"
    />
  </div>
</template>
<style scoped>
.file-browser {
  position: relative;
  display: flex;
  overflow: hidden;
  height: 100%;
  flex-direction: column;
}

.file-browser__footer {
  display: flex;
  flex-shrink: 0;
  align-items: flex-end;
  padding-inline-start: min(var(--external-clipboard-footprint, 0px), 100%);
}

.file-browser__status-bar {
  min-width: 0;
  flex: 1;
}

.cross-pane-drop-overlay {
  position: absolute;
  z-index: 80;
  border: 2px dashed hsl(var(--primary) / 40%);
  border-radius: var(--radius-md);
  inset: 0;
  pointer-events: none;
}

.cross-pane-drop-overlay-enter-active {
  transition: opacity var(--motion-quick) var(--motion-ease);
}

.cross-pane-drop-overlay-leave-active {
  transition: opacity var(--motion-quick) ease-in;
}

.cross-pane-drop-overlay-enter-from,
.cross-pane-drop-overlay-leave-to {
  opacity: 0;
}
</style>
