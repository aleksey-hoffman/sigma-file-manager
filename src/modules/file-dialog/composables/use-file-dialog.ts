// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  computed, reactive, ref, shallowRef, watch,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { toast } from '@/components/ui/toaster';
import type { DirEntry } from '@/types/dir-entry';
import { getParentDirectory, getParentPath, getPathLeafName } from '@/utils/normalize-path';
import { arePathsEquivalent } from '@/utils/file-operation-paths';
import { isValidFileName } from '@/utils/is-valid-file-name';
import { resolveNavigableItemTarget } from '@/utils/resolve-navigable-item-target';
import { isRecycleBinVirtualPath, isVirtualLocationPath } from '@/utils/virtual-locations';
import { answerFileDialog, isDirectory, pathExists } from '../api';
import type {
  FileDialogControlValue,
  FileDialogOutcome,
  FileDialogSession,
} from '../types';
import { useFileDialogTabs } from './use-file-dialog-tabs';
import { useNameConflict } from './use-name-conflict';
import {
  namesFieldText,
  parseTypedNames,
  resolveTypedPath,
  specMatchesName,
  toWindowsPath,
  withSaveExtension,
} from '../utils/file-dialog-names';
import { isArchiveLocation } from '@/utils/archive-paths';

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
  const showsOtherTypes = ref(false);
  let selectionNameText = '';
  const { activeTab, ...tabs } = useFileDialogTabs();

  const request = computed(() => session.value?.request ?? null);
  const mode = computed(() => request.value?.mode ?? 'open');
  const filters = computed(() => request.value?.filters ?? []);
  const currentFilterSpec = computed(() => filters.value[filterIndex.value - 1]?.spec ?? '');
  const takesFolders = computed(() => mode.value === 'open' && !!request.value?.folderLabel.trim());

  function isOtherType(entry: DirEntry): boolean {
    return !entry.is_dir && !specMatchesName(currentFilterSpec.value, entry.name);
  }

  function entryFilter(entry: DirEntry): boolean {
    return mode.value === 'folder' || showsOtherTypes.value || !isOtherType(entry);
  }

  function isEntryDimmed(entry: DirEntry): boolean {
    return mode.value === 'folder' ? !entry.is_dir : isOtherType(entry);
  }

  const selectedFolder = computed(() => {
    const [onlyEntry, ...otherEntries] = selectedEntries.value;
    return onlyEntry?.is_dir && otherEntries.length === 0 ? onlyEntry : null;
  });

  const folderTarget = computed(() => selectedFolder.value?.path ?? currentPath.value);
  const folderTargetText = computed(() => (
    isVirtualLocationPath(folderTarget.value) ? '' : toWindowsPath(folderTarget.value)
  ));

  const saveTarget = computed(() => {
    const typedName = nameText.value.trim();

    if (mode.value !== 'save' || !typedName || !currentPath.value) {
      return null;
    }

    const typedPath = resolveTypedPath(currentPath.value, typedName);
    const parentPath = getParentPath(typedPath) ?? currentPath.value;
    const fileName = withSaveExtension(getPathLeafName(typedPath), {
      filterSpec: currentFilterSpec.value,
      defaultExtension: request.value?.defaultExtension ?? '',
      strictFileTypes: request.value?.strictFileTypes ?? false,
    });

    return {
      typedPath,
      parentPath,
      path: resolveTypedPath(parentPath, fileName),
    };
  });

  const { nameConflict, checkNameConflict, wasConflictNoticed, setWindowShown } = useNameConflict(computed(() => (
    request.value?.overwritePrompt && saveTarget.value && isValidFileName(getPathLeafName(saveTarget.value.path))
      ? saveTarget.value.path
      : null
  )));

  const okLabel = computed(() => {
    if (nameConflict.value) {
      return t('conflictDialog.replace');
    }

    if (takesFolders.value && selectedFolder.value) {
      return request.value!.folderLabel;
    }

    if (request.value?.okLabel.trim()) {
      return request.value.okLabel;
    }

    if (mode.value === 'save') {
      return t('common.save');
    }

    if (mode.value === 'folder') {
      const folderName = getPathLeafName(nameText.value);
      return folderName ? t('fileDialog.selectNamedFolder', { name: folderName }) : t('fileDialog.selectFolder');
    }

    const nameCount = request.value?.allowMultiple ? parseTypedNames(nameText.value).length : 1;
    return nameCount > 1 ? t('fileDialog.openFiles', nameCount) : t('fileDialog.open');
  });

  const canConfirm = computed(() => {
    if (isAnswered.value) {
      return false;
    }

    return !!nameText.value.trim() || !!selectedFolder.value || takesFolders.value;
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
    toast.dismiss();
    setWindowShown(false);
    session.value = nextSession;
    isAnswered.value = false;
    selectedEntries.value = [];
    showsOtherTypes.value = false;
    selectionNameText = '';
    controlValues.clear();

    if (!nextSession) {
      return;
    }

    const nextRequest = nextSession.request;
    tabs.startTabs(nextSession.startFolder);
    nameText.value = {
      open: '',
      save: nextRequest.fileName,
      folder: folderTargetText.value,
    }[nextRequest.mode];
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

    if (mode.value === 'folder') {
      return;
    }

    if (files.length > 0) {
      const namedFiles = mode.value === 'save' || !request.value?.allowMultiple ? files.slice(0, 1) : files;
      nameText.value = namesFieldText(namedFiles.map(entry => entry.path));
      selectionNameText = nameText.value;
    }
    else if (mode.value === 'open' && nameText.value === selectionNameText) {
      nameText.value = '';
    }
  }

  function handleCurrentDirChange(entry: DirEntry | null) {
    currentPath.value = entry?.path ?? '';
  }

  watch(tabs.activeTabId, () => {
    handleSelectionChange([]);
    currentPath.value = activeTab.value?.path ?? '';
  }, { flush: 'sync' });

  watch(folderTargetText, (path) => {
    if (mode.value === 'folder') {
      nameText.value = path;
    }
  }, { flush: 'sync' });

  watch(filterIndex, () => {
    showsOtherTypes.value = false;
  });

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

  function rejectNonFolder(path: string): boolean {
    if (!isRecycleBinVirtualPath(path) && !isArchiveLocation(path)) {
      return false;
    }

    toast.error(t('fileDialog.folderNotFound', { name: path }));
    return true;
  }

  async function openFolder(path: string) {
    if (mode.value !== 'folder') {
      nameText.value = '';
    }

    await navigation()?.navigateToPath(path);
  }

  /** A file opens its folder with the file selected, as Quick Access does in the navigator. */
  async function openNavigablePath(path: string, isFile: boolean) {
    const target = await resolveNavigableItemTarget(path, isFile);

    if (!target.opensAsFile) {
      await navigation()?.navigateToPath(target.targetPath);
      return;
    }

    const folderPath = getParentDirectory(target.targetPath);
    navigation()?.requestFocusEntryAfterRefresh(folderPath, target.targetPath);
    await navigation()?.navigateToPath(folderPath);
  }

  function useFreeName() {
    if (!nameConflict.value) {
      return;
    }

    const { freePath } = nameConflict.value;
    nameText.value = arePathsEquivalent(getParentPath(freePath) ?? '', currentPath.value)
      ? getPathLeafName(freePath)
      : toWindowsPath(freePath);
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

  async function confirmSave(sessionId: number, options: { mayReplace: boolean }) {
    const target = saveTarget.value;

    if (!target) {
      if (selectedFolder.value) {
        await openFolder(selectedFolder.value.path);
        return;
      }

      toast.error(t('fileDialog.enterFileName'));
      return;
    }

    if (await isDirectory(target.typedPath)) {
      await openFolder(target.typedPath);
      return;
    }

    if (rejectInvalidName(target.path)) {
      return;
    }

    if (!await isDirectory(target.parentPath)) {
      toast.error(t('fileDialog.folderNotFound', { name: getPathLeafName(target.parentPath) || target.parentPath }));
      return;
    }

    if (await isDirectory(target.path)) {
      toast.error(t('fileDialog.nameExists', {
        name: getPathLeafName(target.path),
        folder: getPathLeafName(target.parentPath),
      }));
      return;
    }

    if (request.value?.overwritePrompt && await pathExists(target.path)) {
      const isReplacing = options.mayReplace
        && nameConflict.value?.path === target.path
        && wasConflictNoticed();

      if (!isReplacing) {
        await checkNameConflict();
        return;
      }
    }

    await answer(sessionId, 'picked', [target.path]);
  }

  async function confirmFolder(sessionId: number) {
    const typedName = nameText.value.trim();

    if (typedName && typedName !== folderTargetText.value) {
      const typedPath = resolveTypedPath(currentPath.value, typedName);

      if (await isDirectory(typedPath)) {
        await answer(sessionId, 'picked', [typedPath]);
        return;
      }

      toast.error(t('fileDialog.folderNotFound', { name: typedName }));
      return;
    }

    if (folderTarget.value) {
      await answerFolder(sessionId, folderTarget.value);
    }
  }

  async function confirm() {
    if (isAnswered.value || !session.value) {
      return;
    }

    const sessionId = session.value.id;

    if (mode.value === 'save') {
      await confirmSave(sessionId, { mayReplace: true });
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
      await confirmSave(sessionId, { mayReplace: false });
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
    currentFilterSpec,
    nameText,
    nameLabel,
    okLabel,
    title,
    tabs,
    activeTab,
    currentPath,
    selectedEntries,
    controlValues,
    nameConflict,
    setWindowShown,
    canConfirm,
    isAnswered,
    showsOtherTypes,
    isOtherType,
    entryFilter,
    isEntryDimmed,
    start,
    handleSelectionChange,
    handleCurrentDirChange,
    handleOpenFile,
    rejectNonFolder,
    openNavigablePath,
    confirm,
    cancel,
    useWindowsDialog,
    useFreeName,
    setControlValue,
  };
}
