// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  ref, markRaw, nextTick, watch, type Ref,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { useRoute } from 'vue-router';
import { invoke } from '@tauri-apps/api/core';
import type { DirEntry } from '@/types/dir-entry';
import type { ContextMenuAction } from '@/modules/navigator/components/file-browser/types';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import {
  useClipboardStore,
  type FileOperationResult,
} from '@/stores/runtime/clipboard';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { useLinkMetadataStore } from '@/stores/runtime/link-metadata';
import { useDeleteJobsStore } from '@/stores/runtime/delete-jobs';
import { toast, ToastProgress, ToastStatic } from '@/components/ui/toaster';
import { recordRenamedPath, recordStrandedRename } from '@/composables/record-renamed-path';
import { createTrashUndo, showRenamedToast } from '@/composables/file-operation-undo';
import { showOperationErrorToast } from '@/utils/operation-toast';
import { useFileUnlockStore } from '@/stores/runtime/file-unlock';
import { useLanShare } from '@/composables/use-lan-share';
import { useCopyMoveWithConflicts } from '@/composables/use-copy-move-with-conflicts';
import normalizePath, { getParentDirectory, joinPath } from '@/utils/normalize-path';
import { isVirtualLocationPath } from '@/utils/virtual-locations';
import {
  arePathsEquivalent,
  getSharedSourceDirectory,
  isDestinationInsideAnySourceDirectory,
  remapDirEntry,
} from '@/utils/file-operation-paths';
import { getRenameConflictError } from '@/utils/rename-conflict';
import { useFileBrowserClickSelection } from '@/modules/navigator/components/file-browser/composables/use-file-browser-click-selection';
import { blurFocusedDirEntry } from '@/modules/navigator/utils/blur-focused-dir-entry';
import { createIndexedFileName, safeFileNameFromUrl } from '@/utils/remote-file';
import { basenameFromPath } from '@/utils/source-display-name';
import { usePermanentDeleteConfirm } from '@/composables/use-permanent-delete-confirm';
import { planDeleteJobs } from '@/utils/recycle-bin-delete';
import { usePlatformStore } from '@/stores/runtime/platform';
import { isContextMenuActionVisible } from '@/modules/navigator/components/file-browser/utils/context-menu-action-visibility';
import { applyBackgroundContextMenu } from '@/modules/navigator/components/file-browser/utils/file-browser-background-context-menu';
import { resolveNavigableItemTarget } from '@/utils/resolve-navigable-item-target';
import type { NavigatorGrouping } from '@/types/user-settings';
import type { CreateLinksResult, LinkCreationKind } from '@/utils/link-operations';
import { getFileBrowserEntryOrder, type FileBrowserEntryRank } from '../file-browser-entry-groups';
import {
  applyRangeSelection,
  getEntriesInInclusiveRange,
} from '../utils/file-browser-range-selection';
import { disconnectDriveForEntry } from '@/utils/disconnect-drive';
import { refreshDrives } from '@/modules/home/composables/use-drives';
import { isValidFileName } from '@/utils/is-valid-file-name';
import { discardStagedVirtualFiles } from '@/composables/use-virtual-files-drag';

export const FILE_BROWSER_REVEAL_STALE_FOCUS_GUARD_MS = 500;

export function useFileBrowserSelection(
  entriesRef: Ref<DirEntry[]>,
  currentPathRef: Ref<string>,
  onSelect: (entries: DirEntry[]) => void,
  onOpen: (entry: DirEntry) => void,
  onOpenProperties: (entries: DirEntry[]) => void,
  onRefresh: () => void,
  grouping: () => NavigatorGrouping,
  entryRank?: () => FileBrowserEntryRank | undefined,
) {
  const { t } = useI18n();
  const route = useRoute();
  const platformStore = usePlatformStore();
  const workspacesStore = useWorkspacesStore();
  const userStatsStore = useUserStatsStore();
  const userSettingsStore = useUserSettingsStore();
  const clipboardStore = useClipboardStore();
  const dirSizesStore = useDirSizesStore();
  const linkMetadataStore = useLinkMetadataStore();
  const deleteJobsStore = useDeleteJobsStore();
  const { startShare } = useLanShare();
  const permanentDeleteConfirm = usePermanentDeleteConfirm();
  const {
    performCopyMoveWithConflicts,
    conflictDialogState,
    showConflictDialog,
    handleConflictResolution,
    handleConflictCancel,
    topLevelNameConflictDialogState,
    handleTopLevelNameConflictRename,
    handleTopLevelNameConflictMerge,
    handleTopLevelNameConflictCancel,
  } = useCopyMoveWithConflicts();
  const selectedEntries = ref<DirEntry[]>([]);
  const lastSelectedEntry = ref<DirEntry | null>(null);
  const focusedEntry = ref<DirEntry | null>(null);

  const contextMenu = ref({
    targetEntry: null as DirEntry | null,
    selectedEntries: [] as DirEntry[],
  });

  const renameState = ref({
    isActive: false,
    entry: null as DirEntry | null,
  });

  type PendingFocusRequest
    = {
      type: 'path';
      targetPath: string;
      path: string;
    }
    | {
      type: 'diff';
      targetPath: string;
      previousPaths: Set<string>;
    };

  const pendingFocusRequest = ref<PendingFocusRequest | null>(null);
  const focusRevealStaleRestoreGuardUntil = ref(0);

  function clearPendingFocusRequest() {
    pendingFocusRequest.value = null;
  }

  function armFocusRevealStaleRestoreGuard(
    durationMs: number = FILE_BROWSER_REVEAL_STALE_FOCUS_GUARD_MS,
  ) {
    const until = performance.now() + durationMs;
    focusRevealStaleRestoreGuardUntil.value = Math.max(
      focusRevealStaleRestoreGuardUntil.value,
      until,
    );
  }

  function requestFocusEntryAfterRefresh(parentDirectoryPath: string, entryPath: string) {
    pendingFocusRequest.value = {
      type: 'path',
      targetPath: normalizePath(parentDirectoryPath),
      path: normalizePath(entryPath),
    };
  }

  watch(() => workspacesStore.lastRenamedPath, (renamed) => {
    if (!renamed) {
      return;
    }

    const nextEntries = selectedEntries.value.map(entry => remapDirEntry(entry, renamed.oldPath, renamed.newPath));
    const selectionChanged = nextEntries.some((entry, index) => entry !== selectedEntries.value[index]);

    if (selectionChanged) {
      selectedEntries.value = nextEntries;
      lastSelectedEntry.value = lastSelectedEntry.value
        ? remapDirEntry(lastSelectedEntry.value, renamed.oldPath, renamed.newPath)
        : null;
      focusedEntry.value = focusedEntry.value
        ? remapDirEntry(focusedEntry.value, renamed.oldPath, renamed.newPath)
        : null;
      onSelect(selectedEntries.value);
    }

    if (arePathsEquivalent(getParentDirectory(renamed.oldPath), currentPathRef.value)) {
      requestFocusEntryAfterRefresh(currentPathRef.value, renamed.newPath);
    }
  }, { flush: 'sync' });

  function buildJoinedPath(parentPath: string, fileName: string): string {
    return joinPath(parentPath, fileName);
  }

  async function resolveAvailableDownloadPath(
    targetPath: string,
    fileName: string,
    reservedPaths: Set<string>,
  ): Promise<string> {
    let index = 0;

    while (true) {
      const candidateFileName = createIndexedFileName(fileName, index);
      const candidatePath = normalizePath(buildJoinedPath(targetPath, candidateFileName));

      if (reservedPaths.has(candidatePath)) {
        index += 1;
        continue;
      }

      const exists = await invoke<boolean>('path_exists', { path: candidatePath });

      if (!exists) {
        reservedPaths.add(candidatePath);
        return candidatePath;
      }

      index += 1;
    }
  }

  function clearSelection() {
    selectedEntries.value = [];
    lastSelectedEntry.value = null;
    focusedEntry.value = null;
    onSelect([]);
    blurFocusedDirEntry();
  }

  function isEntrySelected(entry: DirEntry): boolean {
    return selectedEntries.value.some(selectedEntry => arePathsEquivalent(selectedEntry.path, entry.path));
  }

  function getOrderedEntries(): DirEntry[] {
    return getFileBrowserEntryOrder(entriesRef.value, grouping(), { getEntryRank: entryRank?.() });
  }

  function selectRange(fromEntry: DirEntry, toEntry: DirEntry, additive = false) {
    const rangeEntries = getEntriesInInclusiveRange(getOrderedEntries(), fromEntry, toEntry);

    if (rangeEntries.length === 0) {
      return;
    }

    selectedEntries.value = applyRangeSelection(selectedEntries.value, rangeEntries, additive);

    if (lastSelectedEntry.value == null) {
      lastSelectedEntry.value = fromEntry;
    }

    focusedEntry.value = toEntry;
    onSelect(selectedEntries.value);
  }

  function addToSelection(entry: DirEntry) {
    if (!isEntrySelected(entry)) {
      selectedEntries.value = [...selectedEntries.value, entry];
      lastSelectedEntry.value = entry;
      focusedEntry.value = entry;
      onSelect(selectedEntries.value);
    }
  }

  function removeFromSelection(entry: DirEntry) {
    selectedEntries.value = selectedEntries.value.filter(
      selectedEntry => !arePathsEquivalent(selectedEntry.path, entry.path),
    );

    if (lastSelectedEntry.value && arePathsEquivalent(lastSelectedEntry.value.path, entry.path)) {
      const lastEntry = selectedEntries.value.length > 0
        ? selectedEntries.value[selectedEntries.value.length - 1]
        : null;
      lastSelectedEntry.value = lastEntry;
    }

    if (focusedEntry.value && arePathsEquivalent(focusedEntry.value.path, entry.path)) {
      focusedEntry.value = lastSelectedEntry.value;
    }

    onSelect(selectedEntries.value);
  }

  function replaceSelection(entry: DirEntry) {
    selectedEntries.value = [entry];
    lastSelectedEntry.value = entry;
    focusedEntry.value = entry;
    onSelect(selectedEntries.value);
  }

  function setSelection(entries: DirEntry[]) {
    selectedEntries.value = [...entries];
    const lastEntry = selectedEntries.value.length > 0
      ? selectedEntries.value[selectedEntries.value.length - 1]
      : null;
    lastSelectedEntry.value = lastEntry;
    focusedEntry.value = lastEntry;
    onSelect(selectedEntries.value);

    if (entries.length === 0) {
      blurFocusedDirEntry();
    }
  }

  function selectEntryByPath(path: string): boolean {
    const targetEntry = entriesRef.value.find(
      entry => arePathsEquivalent(entry.path, path),
    );

    if (!targetEntry) {
      return false;
    }

    replaceSelection(targetEntry);
    return true;
  }

  const {
    mouseDownState,
    handleEntryMouseDown,
    handleEntryMouseUp,
    resetMouseState,
  } = useFileBrowserClickSelection({
    selectedEntries,
    lastSelectedEntry,
    isEntrySelected,
    selectRange,
    addToSelection,
    removeFromSelection,
    replaceSelection,
    clearSelection,
    onOpen,
    onOpenProperties,
    onMiddleClickOpenInNewTab: (entry) => {
      void openEntriesInNewTabs([entry]);
    },
    isWindows: platformStore.isWindows,
  });

  function handleEntryFocus(entry: DirEntry, event: FocusEvent) {
    if (pendingFocusRequest.value != null) {
      return;
    }

    if (
      performance.now() < focusRevealStaleRestoreGuardUntil.value
      && !isEntrySelected(entry)
    ) {
      return;
    }

    const target = event.currentTarget;

    if (!(target instanceof HTMLElement) || !target.matches(':focus-visible')) {
      return;
    }

    if (isEntrySelected(entry)) {
      focusedEntry.value = entry;
      return;
    }

    replaceSelection(entry);
  }

  function handleEntryContextMenu(entry: DirEntry) {
    const isEntryAlreadySelected = isEntrySelected(entry);

    if (!isEntryAlreadySelected) {
      replaceSelection(entry);
    }

    contextMenu.value = {
      targetEntry: entry,
      selectedEntries: [...selectedEntries.value],
    };
  }

  function handleBackgroundContextMenu() {
    contextMenu.value = applyBackgroundContextMenu({
      clearFileSelection: clearSelection,
      currentPath: currentPathRef.value,
    });
  }

  function closeContextMenu() {
    contextMenu.value.targetEntry = null;
    contextMenu.value.selectedEntries = [];
  }

  async function openEntriesInNewTabs(entries: DirEntry[]) {
    for (const entry of entries) {
      const navigableItemTarget = await resolveNavigableItemTarget(entry.path, entry.is_file);

      if (!navigableItemTarget.opensAsFile) {
        await workspacesStore.openNewTabGroup(navigableItemTarget.targetPath, { activate: false });
      }
    }
  }

  function canPerformAction(action: ContextMenuAction, entries: DirEntry[]): boolean {
    return isContextMenuActionVisible(action, entries, {
      platform: platformStore.currentPlatform,
      canOpenTabs: route.name !== 'file-dialog',
    });
  }

  async function disconnectDriveEntry(entry: DirEntry) {
    const result = await disconnectDriveForEntry(entry);

    if (!result.success) {
      console.error('Failed to disconnect drive:', result.error);
    }

    try {
      await refreshDrives();
      onRefresh();
    }
    catch (refreshError) {
      console.error('Failed to refresh after drive disconnect:', refreshError);
    }
  }

  function copyItems(entries: DirEntry[]) {
    if (!canPerformAction('copy', entries)) {
      return;
    }

    clipboardStore.setClipboard('copy', entries);
  }

  function cutItems(entries: DirEntry[]) {
    if (!canPerformAction('cut', entries)) {
      return;
    }

    clipboardStore.setClipboard('move', entries);
  }

  async function createLinksForEntries(
    entries: DirEntry[],
    linkKind: LinkCreationKind,
    destinationPath?: string,
  ): Promise<boolean> {
    if (entries.length === 0) {
      return false;
    }

    if (!canPerformAction('link', entries)) {
      return false;
    }

    const targetPath = destinationPath || currentPathRef.value;

    if (isDestinationInsideAnySourceDirectory(
      targetPath,
      entries.map(entry => entry.path),
      entries.map(entry => entry.is_dir),
    )) {
      toast.custom(markRaw(ToastStatic), {
        componentProps: {
          data: {
            title: t('fileBrowser.createLinkFailed'),
            description: t('fileBrowser.cannotCreateLinkInsideItself'),
          },
        },
      });

      return false;
    }

    const shouldFocusCreatedLinks = targetPath === currentPathRef.value;
    const previousPaths = shouldFocusCreatedLinks
      ? new Set(entriesRef.value.map(entry => entry.path))
      : null;
    let result: CreateLinksResult;

    try {
      result = await invoke<CreateLinksResult>('create_links', {
        sourcePaths: entries.map(entry => entry.path),
        destinationPath: targetPath,
        linkKind,
      });
    }
    catch (error) {
      result = {
        success: false,
        createdPaths: [],
        failedItems: [{
          sourcePath: '',
          error: String(error),
        }],
      };
    }

    if (result.createdPaths.length > 0) {
      dirSizesStore.invalidate([targetPath]);
      linkMetadataStore.invalidate([
        ...entries.map(entry => entry.path),
        ...result.createdPaths,
      ]);
      workspacesStore.handleDirectoryContentsChanged([targetPath]);

      if (shouldFocusCreatedLinks && previousPaths) {
        pendingFocusRequest.value = {
          type: 'diff',
          targetPath,
          previousPaths,
        };
      }

      onRefresh();
    }

    if (result.success) {
      toast.custom(markRaw(ToastStatic), {
        componentProps: {
          data: {
            title: t('notifications.createdNLinks', result.createdPaths.length),
            description: '',
          },
        },
      });

      return true;
    }

    if (result.createdPaths.length > 0) {
      const firstError = result.failedItems[0]?.error || t('fileBrowser.createLinkFailed');
      toast.custom(markRaw(ToastStatic), {
        componentProps: {
          data: {
            title: t('notifications.createdNOfNLinks', {
              created: result.createdPaths.length,
              count: result.createdPaths.length + result.failedItems.length,
            }),
            description: t('notifications.linkCreationPartialFailureDescription', {
              count: result.failedItems.length,
              error: firstError,
            }),
          },
        },
      });

      return false;
    }

    const firstError = result.failedItems[0]?.error || t('fileBrowser.createLinkFailed');
    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          title: t('fileBrowser.createLinkFailed'),
          description: firstError,
        },
      },
    });

    return false;
  }

  async function pasteItems(destinationPath?: string): Promise<boolean> {
    const targetPath = destinationPath || currentPathRef.value;

    if (isVirtualLocationPath(targetPath)) {
      return false;
    }

    const systemClipboard = await clipboardStore.readSystemClipboardFilesForPaste();

    if (!systemClipboard?.paths.length) {
      if (clipboardStore.hasFileItems) {
        const sourcePaths = clipboardStore.clipboardItems.map(item => item.path);
        const operation = clipboardStore.isCopyOperation ? 'copy' : 'move';
        const pasted = await handleExternalDrop(sourcePaths, targetPath, operation);

        if (pasted) {
          clipboardStore.discardClipboard();
        }

        return pasted;
      }

      return await pasteSystemClipboardImage(targetPath);
    }

    if (systemClipboard.isStaged) {
      try {
        return await handleExternalDrop(systemClipboard.paths, targetPath, systemClipboard.operation);
      }
      finally {
        await discardStagedVirtualFiles(systemClipboard.paths);
      }
    }

    const pasted = await handleExternalDrop(
      systemClipboard.paths,
      targetPath,
      systemClipboard.operation,
    );

    if (pasted) {
      clipboardStore.discardClipboard();
    }

    return pasted;
  }

  async function pasteSystemClipboardImage(targetPath: string): Promise<boolean> {
    const shouldFocusPaste = targetPath === currentPathRef.value;
    const previousPaths = shouldFocusPaste
      ? new Set(entriesRef.value.map(entry => entry.path))
      : null;
    const result = await clipboardStore.pasteSystemClipboardImage(targetPath);

    if (!result.success) {
      if (result.error) {
        toast.error(result.error);
      }

      return false;
    }

    await dirSizesStore.refreshSizesAfterCopyMove([], targetPath, [
      targetPath,
      currentPathRef.value,
    ]);

    if (shouldFocusPaste && previousPaths) {
      if (result.path) {
        pendingFocusRequest.value = {
          type: 'path',
          targetPath,
          path: result.path,
        };
      }
      else {
        pendingFocusRequest.value = {
          type: 'diff',
          targetPath,
          previousPaths,
        };
      }
    }

    onRefresh();
    clipboardStore.discardClipboard();
    return true;
  }

  async function handleExternalDrop(sourcePaths: string[], targetPath: string, operation: 'copy' | 'move' = 'copy'): Promise<boolean> {
    if (isVirtualLocationPath(targetPath)) {
      return false;
    }

    const shouldFocusPaste = targetPath === currentPathRef.value;
    const previousPaths = shouldFocusPaste
      ? new Set(entriesRef.value.map(entry => entry.path))
      : null;
    const result = await performCopyMoveWithConflicts(sourcePaths, targetPath, operation);

    if (!result || result.cancelled) {
      return false;
    }

    if (result.copiedCount > 0) {
      const sourcesForSizes = sourcePaths.map((path, index) => ({
        path,
        is_dir: result.sourcePathIsDir[index] ?? false,
      }));
      await dirSizesStore.refreshSizesAfterCopyMove(sourcesForSizes, targetPath, [
        targetPath,
        currentPathRef.value,
      ]);
    }

    if (result.success) {
      if (shouldFocusPaste && previousPaths) {
        pendingFocusRequest.value = {
          type: 'diff',
          targetPath,
          previousPaths,
        };
      }

      onRefresh();
      return true;
    }

    if (result.copiedCount > 0) {
      onRefresh();
    }

    return false;
  }

  async function handleExternalUrlDrop(urls: string[], targetPath: string): Promise<boolean> {
    if (urls.length === 0) {
      return false;
    }

    const shouldFocusPaste = targetPath === currentPathRef.value;
    const previousPaths = shouldFocusPaste
      ? new Set(entriesRef.value.map(entry => entry.path))
      : null;

    const toastData = ref({
      id: '' as string | number,
      title: t('notifications.copyingItems'),
      description: '',
      progress: 0,
      timer: 0,
      actionText: t('common.cancel'),
      cleanup: () => {},
      operationType: 'copy' as 'copy' | 'move' | 'delete' | '',
      itemCount: urls.length,
    });

    toastData.value.id = toast.custom(markRaw(ToastProgress), {
      componentProps: {
        data: toastData.value,
        onAction: () => {
          if (autoDismissTimeout) {
            clearTimeout(autoDismissTimeout);
            autoDismissTimeout = null;
          }

          toast.dismiss(toastData.value.id);
        },
      },
      duration: Infinity,
    });

    let autoDismissTimeout: ReturnType<typeof setTimeout> | null = null;
    let progressInterval: ReturnType<typeof setInterval> | null = setInterval(() => {
      if (toastData.value.progress < 90) {
        toastData.value.progress += 5;
      }
    }, 100);

    toastData.value.cleanup = () => {
      if (progressInterval) {
        clearInterval(progressInterval);
        progressInterval = null;
      }

      if (autoDismissTimeout) {
        clearTimeout(autoDismissTimeout);
        autoDismissTimeout = null;
      }
    };

    const downloadedPaths: string[] = [];
    let lastDownloadError = '';

    try {
      await invoke('ensure_directory', { directoryPath: targetPath });

      const reservedPaths = new Set<string>();

      for (const url of urls) {
        try {
          const destinationPath = await resolveAvailableDownloadPath(
            targetPath,
            safeFileNameFromUrl(url),
            reservedPaths,
          );
          const downloadedPath = await invoke<string>('download_url_to_path', {
            url,
            destPath: destinationPath,
          });
          downloadedPaths.push(normalizePath(downloadedPath));
        }
        catch (error) {
          lastDownloadError = String(error);
        }
      }

      if (downloadedPaths.length === 0) {
        throw new Error(lastDownloadError || t('fileBrowser.copyFailed'));
      }

      toastData.value.cleanup();
      toastData.value.progress = 100;
      toastData.value.title = t('notifications.copied');
      toastData.value.itemCount = downloadedPaths.length;
      toastData.value.actionText = '';
      toastData.value.description = downloadedPaths.length < urls.length ? lastDownloadError : '';

      dirSizesStore.invalidate([targetPath, currentPathRef.value]);

      if (shouldFocusPaste && previousPaths) {
        pendingFocusRequest.value = {
          type: 'diff',
          targetPath,
          previousPaths,
        };
      }

      onRefresh();

      autoDismissTimeout = setTimeout(() => {
        toast.dismiss(toastData.value.id);
      }, downloadedPaths.length < urls.length ? 5000 : 2500);

      return downloadedPaths.length === urls.length;
    }
    catch (error) {
      toastData.value.cleanup();
      toastData.value.title = t('fileBrowser.copyFailed');
      toastData.value.description = String(error);
      toastData.value.actionText = '';
      toastData.value.progress = 0;
      toastData.value.itemCount = 0;

      setTimeout(() => {
        toast.dismiss(toastData.value.id);
      }, 5000);

      return false;
    }
  }

  function startRename(entry: DirEntry) {
    if (!canPerformAction('rename', [entry])) {
      return;
    }

    renameState.value = {
      isActive: true,
      entry,
    };
  }

  function cancelRename() {
    renameState.value = {
      isActive: false,
      entry: null,
    };
  }

  async function confirmRename(newName: string): Promise<boolean> {
    if (!renameState.value.entry || !newName.trim()) {
      cancelRename();
      return false;
    }

    const entry = renameState.value.entry;
    const trimmedName = newName.trim();

    if (trimmedName === entry.name) {
      cancelRename();
      return true;
    }

    const conflictError = getRenameConflictError(
      entriesRef.value.map(directoryEntry => directoryEntry.name),
      entry.name,
      trimmedName,
      currentPathRef.value,
    );

    if (conflictError) {
      toast.custom(markRaw(ToastStatic), {
        componentProps: {
          data: {
            title: t('notifications.failedToRenameItem'),
            description: conflictError,
          },
        },
      });
      return false;
    }

    try {
      const result = await invoke<FileOperationResult>('rename_item', {
        sourcePath: entry.path,
        newName: trimmedName,
      });

      if (result.success) {
        const oldPath = entry.path;
        const newPath = joinPath(getParentDirectory(oldPath), trimmedName);

        showRenamedToast(oldPath, newPath);
        await recordRenamedPath(oldPath, newPath);
        cancelRename();
        return true;
      }
      else {
        await recordStrandedRename(result);
        showOperationErrorToast({
          title: t('notifications.failedToRenameItem'),
          error: result.error,
          paths: [entry.path],
        });
        return false;
      }
    }
    catch (error) {
      showOperationErrorToast({
        title: t('notifications.failedToRenameItem'),
        error: String(error),
        paths: [entry.path],
      });
      return false;
    }
  }

  async function createNewItem(
    name: string,
    itemType: 'directory' | 'file',
    targetPaths?: string[],
  ): Promise<boolean> {
    const trimmedName = name.trim();

    if (!isValidFileName(trimmedName)) {
      return false;
    }

    const directoryPaths = targetPaths && targetPaths.length > 0
      ? targetPaths
      : [currentPathRef.value];

    if (directoryPaths.some(directoryPath => isVirtualLocationPath(directoryPath))) {
      return false;
    }

    let successCount = 0;
    let lastError: string | null = null;

    for (const directoryPath of directoryPaths) {
      try {
        const result = await invoke<FileOperationResult>('create_item', {
          directoryPath,
          name: trimmedName,
          isDirectory: itemType === 'directory',
        });

        if (result.success) {
          successCount++;
          dirSizesStore.invalidate([directoryPath]);

          if (directoryPath === currentPathRef.value) {
            pendingFocusRequest.value = {
              type: 'path',
              targetPath: currentPathRef.value,
              path: `${currentPathRef.value}/${trimmedName}`,
            };
          }
        }
        else {
          lastError = result.error || '';
        }
      }
      catch (error) {
        lastError = String(error);
      }
    }

    if (successCount > 0) {
      toast.custom(markRaw(ToastStatic), {
        componentProps: {
          data: {
            title: itemType === 'directory'
              ? t('fileBrowser.newItem.directoryCreated')
              : t('fileBrowser.newItem.fileCreated'),
            description: '',
          },
        },
      });
      onRefresh();
      return true;
    }

    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          title: itemType === 'directory'
            ? t('fileBrowser.newItem.createDirectoryFailed')
            : t('fileBrowser.newItem.createFileFailed'),
          description: lastError || '',
        },
      },
    });
    return false;
  }

  function handleContextMenuAction(action: ContextMenuAction, entriesOverride?: DirEntry[]) {
    const entries = entriesOverride ?? contextMenu.value.selectedEntries;

    switch (action) {
      case 'rename':
        if (entries.length === 1) {
          startRename(entries[0]);
        }

        break;
      case 'copy':
        if (entries.length > 0) {
          copyItems(entries);
        }

        break;
      case 'cut':
        if (entries.length > 0) {
          cutItems(entries);
        }

        break;

      case 'paste': {
        const targetDir = entries.length === 1 && !entries[0].is_file
          ? entries[0].path
          : undefined;
        pasteItems(targetDir);
        break;
      }

      case 'delete':
        if (entries.length > 0) {
          deleteItems(entries, true);
        }

        break;
      case 'delete-permanently':
        if (entries.length > 0) {
          void deleteItems(entries, false);
        }

        break;
      case 'open-in-new-tab':
        if (entries.length > 0) {
          openEntriesInNewTabs(entries);
        }

        break;
      case 'toggle-favorite':
        if (entries.length > 0) {
          toggleFavorites(entries);
        }

        break;
      case 'copy-path':
        if (entries.length > 0) {
          const pathText = entries.map(entry => entry.path).join('\n');
          navigator.clipboard.writeText(pathText).then(() => {
            toast.custom(markRaw(ToastStatic), {
              componentProps: {
                data: {
                  title: t('lanShare.addressCopied'),
                  description: pathText,
                },
              },
              duration: 2000,
            });
          }).catch((error) => {
            console.error('Failed to copy path:', error);
          });
        }

        break;
      case 'share':
        if (entries.length > 0 && canPerformAction('share', entries)) {
          startShare(entries);
        }

        break;
      case 'disconnect':
        if (entries.length === 1 && canPerformAction('disconnect', entries)) {
          void disconnectDriveEntry(entries[0]);
        }

        break;
      case 'unlock':
        if (entries.length > 0 && canPerformAction('unlock', entries)) {
          useFileUnlockStore().open(entries.map(entry => entry.path));
        }

        break;
    }

    void nextTick(() => {
      closeContextMenu();
    });
  }

  async function toggleFavorites(entries: DirEntry[]) {
    const allAreFavorites = entries.every(entry => userStatsStore.isFavorite(entry.path));

    for (const entry of entries) {
      if (allAreFavorites) {
        await userStatsStore.removeFromFavorites(entry.path);
      }
      else if (!userStatsStore.isFavorite(entry.path)) {
        await userStatsStore.addToFavorites(entry.path);
      }
    }

    const message = allAreFavorites
      ? t('notifications.removedFromFavorites', entries.length)
      : t('notifications.addedToFavorites', entries.length);

    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          title: message,
          description: '',
        },
      },
    });
  }

  function selectAll() {
    selectedEntries.value = [...entriesRef.value];
    const lastEntry = selectedEntries.value.length > 0
      ? selectedEntries.value[selectedEntries.value.length - 1]
      : null;
    lastSelectedEntry.value = lastEntry;
    focusedEntry.value = lastEntry;
    onSelect(selectedEntries.value);
  }

  async function deleteItems(entries: DirEntry[], useTrash: boolean = true): Promise<boolean> {
    if (entries.length === 0) {
      return false;
    }

    const deleteAction: ContextMenuAction = useTrash ? 'delete' : 'delete-permanently';

    if (!canPerformAction(deleteAction, entries)) {
      return false;
    }

    const jobs = await planDeleteJobs({
      entries,
      useTrash,
      requestPermanentConfirm: pendingEntries => permanentDeleteConfirm.requestConfirm(pendingEntries),
    });

    if (!jobs) {
      return false;
    }

    let allSucceeded = true;

    for (const job of jobs) {
      const sharedParentDirectory = getSharedSourceDirectory(job.paths);
      const displayPath = sharedParentDirectory
        ? basenameFromPath(sharedParentDirectory)
        : '';

      try {
        const result = await deleteJobsStore.startJob(job.paths, job.useTrash, {
          label: job.useTrash ? t('notifications.trashingItems') : t('notifications.deletingItems'),
          displayPath,
          getUndo: createTrashUndo,
        });

        if (result.deletedPaths.length > 0) {
          workspacesStore.handlePathsDeleted(result.deletedPaths);
          userStatsStore.handlePathsDeleted(result.deletedPaths);
          userSettingsStore.handlePathsDeleted(result.deletedPaths);

          dirSizesStore.invalidate([currentPathRef.value, ...result.deletedPaths]);

          clearSelection();
          onRefresh();
        }

        if (!result.success || result.cancelled) {
          allSucceeded = false;
        }
      }
      catch (error) {
        allSucceeded = false;
        toast.custom(markRaw(ToastStatic), {
          componentProps: {
            data: {
              title: job.useTrash ? t('notifications.errorTrashItems') : t('notifications.errorDeleteItems'),
              description: String(error),
            },
          },
        });
      }
    }

    return allSucceeded;
  }

  function performSelectionAction(action: ContextMenuAction) {
    const entries = selectedEntries.value;

    if (entries.length === 0) {
      return;
    }

    if (!canPerformAction(action, entries)) {
      return;
    }

    handleContextMenuAction(action, entries);
  }

  return {
    selectedEntries,
    lastSelectedEntry,
    focusedEntry,
    mouseDownState,
    contextMenu,
    renameState,
    clearSelection,
    isEntrySelected,
    replaceSelection,
    setSelection,
    handleEntryMouseDown,
    handleEntryMouseUp,
    handleEntryFocus,
    handleEntryContextMenu,
    handleBackgroundContextMenu,
    closeContextMenu,
    handleContextMenuAction,
    performSelectionAction,
    resetMouseState,
    selectAll,
    selectRange,
    selectEntryByPath,
    removeFromSelection,
    copyItems,
    cutItems,
    createLinksForEntries,
    pasteItems,
    handleExternalDrop,
    handleExternalUrlDrop,
    deleteItems,
    startRename,
    cancelRename,
    confirmRename,
    createNewItem,
    pendingFocusRequest,
    clearPendingFocusRequest,
    requestFocusEntryAfterRefresh,
    armFocusRevealStaleRestoreGuard,
    conflictDialogState,
    showConflictDialog,
    handleConflictResolution,
    handleConflictCancel,
    topLevelNameConflictDialogState,
    handleTopLevelNameConflictRename,
    handleTopLevelNameConflictMerge,
    handleTopLevelNameConflictCancel,
    permanentDeleteConfirm,
  };
}
