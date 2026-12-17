// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, reactive, ref, shallowRef } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { useI18n } from 'vue-i18n';
import { toast } from '@/components/ui/toaster';
import type { DirEntry } from '@/types/dir-entry';
import type { Tab } from '@/types/workspaces';
import normalizePath, { getParentDirectory, getParentPath, getPathLeafName } from '@/utils/normalize-path';
import { isValidFileName } from '@/utils/is-valid-file-name';
import { resolveNavigableItemTarget } from '@/utils/resolve-navigable-item-target';
import { answerFileDialog } from '../api';
import type {
  FileDialogControlValue,
  FileDialogOutcome,
  FileDialogSession,
} from '../types';
import {
  namesFieldText,
  parseTypedNames,
  resolveTypedPath,
  specMatchesName,
  toWindowsPath,
  withSaveExtension,
} from '../utils/file-dialog-names';

export interface FileDialogNavigation {
  navigateToPath: (path: string) => Promise<void>;
  requestFocusEntryAfterRefresh: (parentDirectoryPath: string, entryPath: string) => void;
}

export function useFileDialog(navigation: () => FileDialogNavigation | null) {
  const { t } = useI18n();

  const session = shallowRef<FileDialogSession | null>(null);
  const currentPath = ref('');
  const selectedEntries = shallowRef<DirEntry[]>([]);
  const nameText = ref('');
  const filterIndex = ref(1);
  const controlValues = reactive(new Map<number, FileDialogControlValue>());
  const isAnswered = ref(false);
  const overwriteTarget = ref<string | null>(null);
  let resolveOverwrite: ((replace: boolean) => void) | null = null;

  const request = computed(() => session.value?.request ?? null);
  const mode = computed(() => request.value?.mode ?? 'open');
  const filters = computed(() => request.value?.filters ?? []);
  const currentFilterSpec = computed(() => filters.value[filterIndex.value - 1]?.spec ?? '');
  const takesFolders = computed(() => mode.value === 'open' && !!request.value?.folderLabel.trim());

  const tab = computed<Tab | undefined>(() => {
    if (!session.value) {
      return undefined;
    }

    return {
      id: `file-dialog-${session.value.id}`,
      name: '',
      path: session.value.startFolder ? normalizePath(session.value.startFolder) : '',
      type: 'directory',
      paneWidth: 100,
      filterQuery: '',
      dirEntries: [],
      selectedDirEntries: [],
    };
  });

  function entryFilter(entry: DirEntry): boolean {
    if (entry.is_dir) {
      return true;
    }

    return mode.value !== 'folder' && specMatchesName(currentFilterSpec.value, entry.name);
  }

  const selectedFolder = computed(() => {
    const [onlyEntry, ...otherEntries] = selectedEntries.value;
    return onlyEntry?.is_dir && otherEntries.length === 0 ? onlyEntry : null;
  });

  const okLabel = computed(() => {
    if (takesFolders.value && selectedFolder.value) {
      return request.value!.folderLabel;
    }

    if (request.value?.okLabel.trim()) {
      return request.value.okLabel;
    }

    if (mode.value === 'save') {
      return t('common.save');
    }

    return mode.value === 'folder' ? t('fileDialog.selectFolder') : t('fileDialog.open');
  });

  const nameLabel = computed(() => {
    if (request.value?.fileNameLabel.trim()) {
      return request.value.fileNameLabel.replace(/:\s*$/, '');
    }

    return mode.value === 'folder' ? t('fileDialog.folder') : t('fileDialog.fileName');
  });

  const title = computed(() => {
    if (request.value?.title.trim()) {
      return request.value.title;
    }

    if (mode.value === 'save') {
      return t('fileDialog.saveAs');
    }

    return mode.value === 'folder' ? t('fileDialog.selectFolder') : t('fileDialog.open');
  });

  function start(nextSession: FileDialogSession | null) {
    settleOverwrite(false);
    toast.dismiss();
    session.value = nextSession;
    isAnswered.value = false;
    selectedEntries.value = [];
    overwriteTarget.value = null;
    controlValues.clear();

    if (!nextSession) {
      return;
    }

    const nextRequest = nextSession.request;
    nameText.value = nextRequest.mode === 'save' ? nextRequest.fileName : '';
    filterIndex.value = Math.min(Math.max(nextRequest.filterIndex, 1), Math.max(nextRequest.filters.length, 1));

    for (const control of nextRequest.controls) {
      controlValues.set(control.id, {
        id: control.id,
        selectedItem: control.selectedItem,
        checked: control.checked,
        text: control.text,
      });
    }
  }

  function handleSelectionChange(entries: DirEntry[]) {
    selectedEntries.value = entries;
    const files = entries.filter(entry => !entry.is_dir);
    const folders = entries.filter(entry => entry.is_dir);

    if (mode.value === 'folder') {
      if (folders.length === 1) {
        nameText.value = folders[0].name;
      }

      return;
    }

    if (files.length > 0) {
      const namedFiles = mode.value === 'save' || !request.value?.allowMultiple ? files.slice(0, 1) : files;
      nameText.value = namesFieldText(namedFiles.map(entry => entry.path));
    }
  }

  function handleCurrentDirChange(entry: DirEntry | null) {
    currentPath.value = entry?.path ?? '';
  }

  /** A flow that started for an earlier dialog never answers the one shown now. */
  async function answer(sessionId: number, outcome: FileDialogOutcome, paths: string[] = []) {
    if (isAnswered.value || session.value?.id !== sessionId) {
      return;
    }

    isAnswered.value = true;

    try {
      await answerFileDialog(sessionId, {
        outcome,
        paths: paths.map(toWindowsPath),
        filterIndex: filterIndex.value,
        controls: [...controlValues.values()],
      });
    }
    catch (error) {
      isAnswered.value = false;
      toast.error(error instanceof Error ? error.message : String(error));
    }
  }

  function cancel() {
    if (session.value) {
      void answer(session.value.id, 'cancelled');
    }
  }

  function useWindowsDialog() {
    if (session.value) {
      void answer(session.value.id, 'useWindowsDialog');
    }
  }

  async function pathExists(path: string): Promise<boolean> {
    return await invoke<boolean>('path_exists', { path });
  }

  async function isDirectory(path: string): Promise<boolean> {
    const [result] = await invoke<boolean[]>('paths_are_directories', { paths: [path] });
    return result === true;
  }

  async function openFolder(path: string) {
    nameText.value = '';
    await navigation()?.navigateToPath(path);
  }

  /** A file opens its folder with the file selected, as Quick Access does in the navigator. */
  async function openNavigablePath(path: string, isFile: boolean) {
    const target = await resolveNavigableItemTarget(path, isFile);

    if (!target.opensAsFile) {
      await openFolder(target.targetPath);
      return;
    }

    const folderPath = getParentDirectory(target.targetPath);
    navigation()?.requestFocusEntryAfterRefresh(folderPath, target.targetPath);
    await openFolder(folderPath);
  }

  function askToReplace(path: string): Promise<boolean> {
    overwriteTarget.value = path;
    return new Promise((resolve) => {
      resolveOverwrite = resolve;
    });
  }

  function settleOverwrite(replace: boolean) {
    overwriteTarget.value = null;
    resolveOverwrite?.(replace);
    resolveOverwrite = null;
  }

  /** The current folder can be a virtual location (Locations, the WSL root) that no app can open. */
  async function answerFolder(sessionId: number, folderPath: string) {
    if (!await isDirectory(folderPath)) {
      toast.error(t('fileDialog.folderNotFound', { name: getPathLeafName(folderPath) || folderPath }));
      return;
    }

    await answer(sessionId, 'picked', [folderPath]);
  }

  function rejectInvalidName(path: string): boolean {
    const name = getPathLeafName(path);

    if (isValidFileName(name)) {
      return false;
    }

    toast.error(t('fileDialog.invalidFileName', { name }));
    return true;
  }

  async function confirmOpen(sessionId: number) {
    const names = parseTypedNames(nameText.value);

    if (takesFolders.value) {
      if (selectedFolder.value && (names.length === 0 || names[0] === selectedFolder.value.name)) {
        await answer(sessionId, 'picked', [selectedFolder.value.path]);
        return;
      }

      if (names.length === 0 && selectedEntries.value.length === 0 && currentPath.value) {
        await answerFolder(sessionId, currentPath.value);
        return;
      }
    }

    if (names.length === 0) {
      if (selectedFolder.value) {
        await openFolder(selectedFolder.value.path);
      }

      return;
    }

    const paths = names.map(name => resolveTypedPath(currentPath.value, name));

    if (paths.length === 1 && await isDirectory(paths[0])) {
      await openFolder(paths[0]);
      return;
    }

    if (paths.some(rejectInvalidName)) {
      return;
    }

    if (request.value?.fileMustExist) {
      for (const path of paths) {
        if (!await pathExists(path)) {
          toast.error(t('fileDialog.fileNotFound', { name: getPathLeafName(path) }));
          return;
        }
      }
    }

    const allowedPaths = request.value?.allowMultiple ? paths : paths.slice(0, 1);
    await answer(sessionId, 'picked', allowedPaths);
  }

  async function confirmSave(sessionId: number) {
    const typedName = nameText.value.trim();

    if (!typedName) {
      if (selectedFolder.value) {
        await openFolder(selectedFolder.value.path);
        return;
      }

      toast.error(t('fileDialog.enterFileName'));
      return;
    }

    const typedPath = resolveTypedPath(currentPath.value, typedName);

    if (await isDirectory(typedPath)) {
      await openFolder(typedPath);
      return;
    }

    const parentPath = getParentPath(typedPath) ?? currentPath.value;
    const fileName = withSaveExtension(getPathLeafName(typedPath), {
      filterSpec: currentFilterSpec.value,
      defaultExtension: request.value?.defaultExtension ?? '',
      strictFileTypes: request.value?.strictFileTypes ?? false,
    });
    const targetPath = resolveTypedPath(parentPath, fileName);

    if (rejectInvalidName(targetPath)) {
      return;
    }

    if (!await isDirectory(parentPath)) {
      toast.error(t('fileDialog.folderNotFound', { name: getPathLeafName(parentPath) || parentPath }));
      return;
    }

    if (request.value?.overwritePrompt && await pathExists(targetPath)) {
      if (!await askToReplace(targetPath)) {
        return;
      }
    }

    await answer(sessionId, 'picked', [targetPath]);
  }

  async function confirmFolder(sessionId: number) {
    const typedName = nameText.value.trim();

    if (typedName) {
      const typedPath = resolveTypedPath(currentPath.value, typedName);

      if (await isDirectory(typedPath)) {
        await answer(sessionId, 'picked', [typedPath]);
        return;
      }

      toast.error(t('fileDialog.folderNotFound', { name: typedName }));
      return;
    }

    const folderPath = selectedFolder.value?.path ?? currentPath.value;

    if (folderPath) {
      await answerFolder(sessionId, folderPath);
    }
  }

  async function confirm() {
    if (isAnswered.value || !session.value) {
      return;
    }

    const sessionId = session.value.id;

    if (mode.value === 'save') {
      await confirmSave(sessionId);
    }
    else if (mode.value === 'folder') {
      await confirmFolder(sessionId);
    }
    else {
      await confirmOpen(sessionId);
    }
  }

  /** Enter on one of several selected files picks all of them, as the OK button does. */
  async function handleOpenFile(entry: DirEntry) {
    if (!session.value) {
      return;
    }

    const sessionId = session.value.id;

    if (mode.value === 'save') {
      nameText.value = entry.name;
      await confirmSave(sessionId);
      return;
    }

    if (mode.value !== 'open') {
      return;
    }

    const selectedFiles = selectedEntries.value.filter(selected => !selected.is_dir);
    const picksSelection = request.value?.allowMultiple
      && selectedFiles.some(selected => selected.path === entry.path);
    const paths = picksSelection ? selectedFiles.map(selected => selected.path) : [entry.path];
    await answer(sessionId, 'picked', paths);
  }

  function setControlValue(value: FileDialogControlValue) {
    controlValues.set(value.id, value);
  }

  return {
    session,
    request,
    mode,
    filters,
    filterIndex,
    nameText,
    nameLabel,
    okLabel,
    title,
    tab,
    currentPath,
    controlValues,
    overwriteTarget,
    isAnswered,
    entryFilter,
    start,
    handleSelectionChange,
    handleCurrentDirChange,
    handleOpenFile,
    openNavigablePath,
    confirm,
    cancel,
    useWindowsDialog,
    settleOverwrite,
    setControlValue,
  };
}
