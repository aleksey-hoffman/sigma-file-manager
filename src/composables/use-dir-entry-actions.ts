// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { markRaw } from 'vue';
import { useI18n } from 'vue-i18n';
import { useRouter } from 'vue-router';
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
import { useDeleteJobsStore } from '@/stores/runtime/delete-jobs';
import { useQuickViewStore } from '@/stores/runtime/quick-view';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { recordRenamedPath, recordStrandedRename } from '@/composables/record-renamed-path';
import { createTrashUndo, showRenamedToast } from '@/composables/file-operation-undo';
import { showOperationErrorToast } from '@/utils/operation-toast';
import { useFileUnlockStore } from '@/stores/runtime/file-unlock';
import { useLanShare } from '@/composables/use-lan-share';
import { useCopyMoveWithConflicts } from '@/composables/use-copy-move-with-conflicts';
import { getParentDirectory, joinPath } from '@/utils/normalize-path';
import { arePathsEquivalent, getSharedSourceDirectory } from '@/utils/file-operation-paths';
import { getRenameConflictError } from '@/utils/rename-conflict';
import { basenameFromPath } from '@/utils/source-display-name';
import { resolveNavigableItemTarget } from '@/utils/resolve-navigable-item-target';
import { openNavigatorNavigablePath } from '@/utils/open-navigator-directory';
import { usePermanentDeleteConfirm } from '@/composables/use-permanent-delete-confirm';
import { planDeleteJobs } from '@/utils/recycle-bin-delete';
import { usePlatformStore } from '@/stores/runtime/platform';
import { isActionBlockedByEntryPolicy } from '@/utils/entry-action-policy';
import { openNativeProperties } from '@/utils/open-native-properties';
import { disconnectDriveForEntry } from '@/utils/disconnect-drive';
import { refreshDrives } from '@/modules/home/composables/use-drives';
import { isValidFileName } from '@/utils/is-valid-file-name';
import { discardStagedVirtualFiles } from '@/composables/use-virtual-files-drag';

export function useDirEntryActions() {
  const { t } = useI18n();
  const platformStore = usePlatformStore();
  const router = useRouter();
  const workspacesStore = useWorkspacesStore();
  const userStatsStore = useUserStatsStore();
  const userSettingsStore = useUserSettingsStore();
  const clipboardStore = useClipboardStore();
  const dirSizesStore = useDirSizesStore();
  const deleteJobsStore = useDeleteJobsStore();
  const quickViewStore = useQuickViewStore();
  const { startShare } = useLanShare();
  const permanentDeleteConfirm = usePermanentDeleteConfirm();
  const {
    performCopyMoveWithConflicts,
    conflictDialogState,
    handleConflictResolution,
    handleConflictCancel,
    topLevelNameConflictDialogState,
    handleTopLevelNameConflictRename,
    handleTopLevelNameConflictMerge,
    handleTopLevelNameConflictCancel,
  } = useCopyMoveWithConflicts();

  async function openEntriesInNewTabs(entries: DirEntry[]) {
    if (router.currentRoute.value.name !== 'navigator') {
      void router.push({ name: 'navigator' });
    }

    for (const entry of entries) {
      const navigableItemTarget = await resolveNavigableItemTarget(entry.path, entry.is_file);

      if (!navigableItemTarget.opensAsFile) {
        await workspacesStore.openNewTabGroup(navigableItemTarget.targetPath, { activate: false });
      }
    }
  }

  function openEntry(path: string, isFile: boolean) {
    openNavigatorNavigablePath(router, path, isFile);
  }

  function copyItems(entries: DirEntry[]) {
    clipboardStore.setClipboard('copy', entries);
  }

  function cutItems(entries: DirEntry[]) {
    clipboardStore.setClipboard('move', entries);
  }

  async function pasteItems(destinationPath: string): Promise<boolean> {
    const systemClipboard = await clipboardStore.readSystemClipboardFilesForPaste();

    if (!systemClipboard?.isStaged) {
      return await pasteFromClipboard(destinationPath, systemClipboard);
    }

    try {
      return await pasteFromClipboard(destinationPath, systemClipboard);
    }
    finally {
      await discardStagedVirtualFiles(systemClipboard.paths);
    }
  }

  async function pasteFromClipboard(
    destinationPath: string,
    systemClipboard: Awaited<ReturnType<typeof clipboardStore.readSystemClipboardFilesForPaste>>,
  ): Promise<boolean> {
    if (!systemClipboard?.paths.length) {
      if (clipboardStore.hasFileItems) {
        const sourcePaths = clipboardStore.clipboardItems.map(item => item.path);
        const operation = clipboardStore.isCopyOperation ? 'copy' : 'move';
        const result = await performCopyMoveWithConflicts(sourcePaths, destinationPath, operation);

        if (!result || result.cancelled) {
          return false;
        }

        if (!result.success) {
          return false;
        }

        const isCopy = operation === 'copy';
        const sourcesForSizes = clipboardStore.clipboardItems.map(item => ({
          path: item.path,
          is_dir: item.is_dir,
        }));
        const sourceDirectoriesToRefresh = isCopy
          ? []
          : [...new Set(sourcePaths.map(path => getParentDirectory(path)))];
        const pathsToRefresh = [
          destinationPath,
          ...sourceDirectoriesToRefresh,
        ];

        if (result.copiedCount > 0) {
          await dirSizesStore.refreshSizesAfterCopyMove(
            sourcesForSizes,
            destinationPath,
            pathsToRefresh,
          );
        }

        workspacesStore.handleDirectoryContentsChanged(pathsToRefresh);
        clipboardStore.discardClipboard();
        return true;
      }

      return await pasteSystemClipboardImage(destinationPath);
    }

    const result = await performCopyMoveWithConflicts(
      systemClipboard.paths,
      destinationPath,
      systemClipboard.operation,
    );

    if (!result || result.cancelled) {
      return false;
    }

    const isCopy = systemClipboard.operation === 'copy';
    const sourcesForSizes = systemClipboard.paths.map((path, index) => ({
      path,
      is_dir: result.sourcePathIsDir[index] ?? false,
    }));
    const sourceDirectoriesToRefresh = isCopy
      ? []
      : [...new Set(systemClipboard.paths.map(path => getParentDirectory(path)))];
    const pathsToRefresh = [
      destinationPath,
      ...sourceDirectoriesToRefresh,
    ];

    if (result.copiedCount > 0) {
      await dirSizesStore.refreshSizesAfterCopyMove(
        sourcesForSizes,
        destinationPath,
        pathsToRefresh,
      );
    }

    if (result.success || result.copiedCount > 0) {
      workspacesStore.handleDirectoryContentsChanged(pathsToRefresh);
    }

    if (result.success && !systemClipboard.isStaged) {
      clipboardStore.discardClipboard();
    }

    return result.success;
  }

  async function pasteSystemClipboardImage(destinationPath: string): Promise<boolean> {
    const result = await clipboardStore.pasteSystemClipboardImage(destinationPath);

    if (!result.success) {
      if (result.error) {
        toast.error(result.error);
      }

      return false;
    }

    await dirSizesStore.refreshSizesAfterCopyMove([], destinationPath, [destinationPath]);
    workspacesStore.handleDirectoryContentsChanged([destinationPath]);
    clipboardStore.discardClipboard();
    return true;
  }

  async function deleteItems(entries: DirEntry[], useTrash: boolean = true): Promise<boolean> {
    if (entries.length === 0) {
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
          dirSizesStore.invalidate(result.deletedPaths);

          const parentDirs = [...new Set(result.deletedPaths.map(path => getParentDirectory(path)))];
          workspacesStore.handleDirectoryContentsChanged(parentDirs);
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

  function directoryEntryNames(parentPath: string): string[] {
    const currentTab = workspacesStore.currentTab;

    if (!currentTab || !arePathsEquivalent(currentTab.path, parentPath)) {
      return [];
    }

    return currentTab.dirEntries.map(directoryEntry => directoryEntry.name);
  }

  async function renameItem(entry: DirEntry, newName: string): Promise<boolean> {
    const trimmedName = newName.trim();

    if (!trimmedName || trimmedName === entry.name) {
      return false;
    }

    const parentDir = getParentDirectory(entry.path);
    const conflictError = getRenameConflictError(
      directoryEntryNames(parentDir),
      entry.name,
      trimmedName,
      parentDir,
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
        const newPath = joinPath(parentDir, trimmedName);

        showRenamedToast(entry.path, newPath);
        await recordRenamedPath(entry.path, newPath);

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
    targetPaths: string[],
  ): Promise<boolean> {
    const trimmedName = name.trim();

    if (!isValidFileName(trimmedName)) {
      return false;
    }

    let successCount = 0;
    let lastError: string | null = null;

    for (const directoryPath of targetPaths) {
      try {
        const result = await invoke<FileOperationResult>('create_item', {
          directoryPath,
          name: trimmedName,
          isDirectory: itemType === 'directory',
        });

        if (result.success) {
          successCount++;
          dirSizesStore.invalidate([directoryPath]);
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
      workspacesStore.handleDirectoryContentsChanged(targetPaths);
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

  async function quickView(entries: DirEntry[]) {
    const fileEntry = entries.find(entry => entry.is_file);

    if (fileEntry) {
      await quickViewStore.toggleQuickView(fileEntry.path);
    }
  }

  async function printEntry(entries: DirEntry[]) {
    const fileEntry = entries.find(entry => entry.is_file);

    if (fileEntry) {
      await quickViewStore.openPrintViewFromMainWindow(fileEntry.path);
    }
  }

  function copyPath(entries: DirEntry[]) {
    if (entries.length === 0) return;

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

  async function openProperties(entries: DirEntry[]) {
    if (!platformStore.isWindows || entries.length === 0) {
      return;
    }

    const result = await openNativeProperties(entries);

    if (!result.success) {
      toast.custom(markRaw(ToastStatic), {
        componentProps: {
          data: {
            title: t('fileBrowser.actions.propertiesFailed'),
            description: result.error || '',
          },
        },
      });
    }
  }

  async function disconnectDriveEntry(entry: DirEntry) {
    const result = await disconnectDriveForEntry(entry);

    if (!result.success) {
      console.error('Failed to disconnect drive:', result.error);
    }

    try {
      await refreshDrives();
    }
    catch (refreshError) {
      console.error('Failed to refresh drives after disconnect:', refreshError);
    }
  }

  function handleContextMenuAction(action: ContextMenuAction, entries: DirEntry[]) {
    if (entries.length === 0) return;

    switch (action) {
      case 'copy':
        copyItems(entries);
        break;
      case 'cut':
        cutItems(entries);
        break;

      case 'paste': {
        const targetDir = entries.length === 1 && !entries[0].is_file
          ? entries[0].path
          : undefined;

        if (targetDir) {
          pasteItems(targetDir);
        }

        break;
      }

      case 'delete':
        deleteItems(entries, true);
        break;
      case 'delete-permanently':
        void deleteItems(entries, false);
        break;
      case 'open-in-new-tab':
        openEntriesInNewTabs(entries);
        break;
      case 'toggle-pin':
        void userStatsStore.togglePins(entries.map(entry => entry.path));
        break;
      case 'toggle-favorite':
        toggleFavorites(entries);
        break;
      case 'copy-path':
        copyPath(entries);
        break;
      case 'quick-view':
        quickView(entries);
        break;
      case 'print':
        printEntry(entries);
        break;
      case 'share':
        startShare(entries);
        break;
      case 'properties':
        void openProperties(entries);
        break;
      case 'disconnect':
        if (entries.length === 1) {
          void disconnectDriveEntry(entries[0]);
        }

        break;
      case 'unlock':
        if (!isActionBlockedByEntryPolicy('unlock', entries, platformStore.currentPlatform)) {
          useFileUnlockStore().open(entries.map(entry => entry.path));
        }

        break;
      case 'rename':
      case 'open-with':
      case 'edit-tags':
      case 'create-file':
      case 'create-directory':
        break;
    }
  }

  return {
    handleContextMenuAction,
    openEntriesInNewTabs,
    openEntry,
    copyItems,
    cutItems,
    pasteItems,
    deleteItems,
    renameItem,
    createNewItem,
    toggleFavorites,
    copyPath,
    conflictDialogState,
    handleConflictResolution,
    handleConflictCancel,
    topLevelNameConflictDialogState,
    handleTopLevelNameConflictRename,
    handleTopLevelNameConflictMerge,
    handleTopLevelNameConflictCancel,
    permanentDeleteConfirm,
  };
}
