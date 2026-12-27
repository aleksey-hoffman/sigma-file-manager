// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { ref, computed, markRaw, shallowRef } from 'vue';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWebviewWindow } from '@tauri-apps/api/webviewWindow';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { i18n } from '@/localization';
import type { DirContents } from '@/types/dir-entry';
import { getParentDirectory } from '@/utils/normalize-path';
import { RAW_IMAGE_EXTENSIONS } from '@/constants';
import { isRawImageExtension } from '@/modules/navigator/utils/resolve-image-display-src';
import {
  emitAuxiliaryWindowEvent,
  findAuxiliaryWindow,
  releaseAuxiliaryWindow,
  runAuxiliaryWindowTask,
} from '@/utils/auxiliary-windows';
import { centerWindowIfOutOfReach } from '@/utils/window-reach';
import { isInsideArchive } from '@/utils/archive-paths';
import { getPathsOnDisk } from '@/utils/archive-temp-copies';

export type QuickViewFileType = 'image' | 'video' | 'audio' | 'pdf' | 'text' | 'unsupported';

const fileNameCollator = new Intl.Collator(undefined, { sensitivity: 'base' });
const fileTypes = new Map<string, QuickViewFileType>();

function registerExtensions(type: QuickViewFileType, extensions: string[]) {
  for (const extension of extensions) {
    fileTypes.set(extension, type);
  }
}

registerExtensions('image', ['jpg', 'jpeg', 'png', 'gif', 'webp', 'svg', 'bmp', 'ico', 'tiff', 'tif', 'avif', ...RAW_IMAGE_EXTENSIONS]);
registerExtensions('video', ['mp4', 'webm', 'ogg', 'ogv', 'mov', 'avi', 'mkv', 'm4v', 'wmv', 'flv']);
registerExtensions('audio', ['mp3', 'wav', 'oga', 'flac', 'aac', 'm4a', 'wma', 'opus']);
registerExtensions('pdf', ['pdf']);
registerExtensions('text', ['txt', 'md', 'json', 'xml', 'html', 'css', 'js', 'ts', 'vue', 'jsx', 'tsx', 'yaml', 'yml', 'toml', 'ini', 'cfg', 'conf', 'log', 'sh', 'bash', 'zsh', 'ps1', 'bat', 'cmd', 'py', 'rb', 'rs', 'go', 'java', 'c', 'cpp', 'h', 'hpp', 'cs', 'swift', 'kt', 'php', 'sql', 'graphql', 'env', 'gitignore', 'dockerignore', 'editorconfig', 'prettierrc', 'eslintrc']);

export function isHttpOrHttpsUrl(value: string): boolean {
  return /^https?:\/\//i.test(value);
}

export function getFileExtension(path: string): string {
  let candidate = path;

  if (isHttpOrHttpsUrl(path)) {
    try {
      candidate = new URL(path).pathname;
    }
    catch {
      candidate = path.split(/[?#]/, 1)[0];
    }
  }

  const dot = candidate.lastIndexOf('.');
  if (dot === -1) return '';

  const extension = candidate.slice(dot + 1);
  return extension.includes('/') || extension.includes('\\') ? '' : extension.toLowerCase();
}

export function getFileName(path: string): string {
  if (isHttpOrHttpsUrl(path)) {
    try {
      const parsed = new URL(path);
      const segments = parsed.pathname.split('/').filter(Boolean);
      return segments[segments.length - 1] || parsed.hostname;
    }
    catch {
    }
  }

  const separator = Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\'));
  return path.slice(separator + 1);
}

export function determineFileType(path: string): QuickViewFileType {
  return fileTypes.get(getFileExtension(path)) ?? 'unsupported';
}

export function isQuickViewSupported(path: string): boolean {
  return determineFileType(path) !== 'unsupported';
}

export function quickViewSupportedPathsFromVisibleEntries(
  entries: readonly {
    path: string;
    is_file: boolean;
  }[],
): string[] {
  const paths: string[] = [];

  for (const entry of entries) {
    if (entry.is_file && isQuickViewSupported(entry.path)) {
      paths.push(entry.path);
    }
  }

  return paths;
}

export async function fetchQuickViewSiblingPathsFromDisk(filePath: string): Promise<string[]> {
  if (isHttpOrHttpsUrl(filePath)) {
    return [filePath];
  }

  const parentDir = getParentDirectory(filePath);

  if (!parentDir) {
    return [filePath];
  }

  try {
    const contents = await invoke<DirContents>('read_dir', { path: parentDir });
    const paths = contents.entries
      .filter(entry => entry.is_file && isQuickViewSupported(entry.path))
      .sort((left, right) => fileNameCollator.compare(left.name, right.name))
      .map(entry => entry.path);

    if (paths.length === 0) {
      return [filePath];
    }

    if (!paths.includes(filePath)) {
      return [filePath];
    }

    return paths;
  }
  catch {
    return [filePath];
  }
}

export function getFileAssetUrl(path: string): string {
  if (!path) return '';
  return convertFileSrc(path);
}

export function getQuickViewDisplayUrl(pathOrUrl: string): string {
  if (!pathOrUrl) return '';

  if (isHttpOrHttpsUrl(pathOrUrl)) {
    return pathOrUrl;
  }

  return convertFileSrc(pathOrUrl);
}

export const QUICK_VIEW_DISPLAYED_PATH_CHANGED_EVENT = 'quick-view:displayed-path-changed';
export const QUICK_VIEW_LOAD_FILE_EVENT = 'quick-view:load-file';
export const PRINT_VIEW_LOAD_FILE_EVENT = 'quick-view:load-file:print-view';

async function runAuxiliaryWindowSteps(
  isCurrent: () => boolean,
  steps: Array<() => Promise<void | boolean>>,
): Promise<boolean> {
  for (const step of steps) {
    if (!isCurrent()) {
      return false;
    }

    const stepResult = await step();

    if (stepResult === false) {
      return false;
    }
  }

  return isCurrent();
}

export const useQuickViewStore = defineStore('quickView', () => {
  const currentFilePath = ref<string | null>(null);
  const isLoading = ref(false);
  const lastOpenedPath = ref<string | null>(null);
  const displayedPathEventUnlisteners = shallowRef<UnlistenFn[]>([]);

  const fileType = computed((): QuickViewFileType => {
    if (!currentFilePath.value) return 'unsupported';
    return determineFileType(currentFilePath.value);
  });

  const fileName = computed((): string => {
    if (!currentFilePath.value) return '';
    return getFileName(currentFilePath.value);
  });

  const fileAssetUrl = computed((): string => {
    if (!currentFilePath.value) return '';
    return getQuickViewDisplayUrl(currentFilePath.value);
  });

  async function getQuickViewWindow() {
    return findAuxiliaryWindow('quick-view');
  }

  async function getPrintViewWindow() {
    return findAuxiliaryWindow('print-view');
  }

  function showUnsupportedFileToast(
    fileName: string,
    context: 'quickView' | 'printView',
  ): void {
    const { t } = i18n.global;
    const titleTranslationKey = context === 'printView'
      ? 'notifications.printViewFileIsNotSupported'
      : 'notifications.quickViewFileIsNotSupported';

    toast.custom(markRaw(ToastStatic), {
      componentProps: {
        data: {
          type: 'warning',
          title: t(titleTranslationKey),
          description: fileName,
        },
      },
      duration: 3000,
    });
  }

  async function openFileFromMainWindow(
    path: string,
    siblingPaths?: string[] | null,
  ): Promise<boolean> {
    const type = determineFileType(path);

    if (type === 'unsupported') {
      showUnsupportedFileToast(getFileName(path), 'quickView');
      return false;
    }

    if (isInsideArchive(path)) {
      const pathsOnDisk = await getPathsOnDisk([path]);
      return pathsOnDisk ? openFileFromMainWindow(pathsOnDisk[0], pathsOnDisk) : false;
    }

    const opened = await runAuxiliaryWindowTask('quick-view', async ({ window: quickWindow, isCurrent }) => {
      return runAuxiliaryWindowSteps(isCurrent, [
        () => quickWindow.setTitle(`Sigma File Manager | Quick View - ${getFileName(path)}`),
        () => emitAuxiliaryWindowEvent('quick-view', QUICK_VIEW_LOAD_FILE_EVENT, {
          path,
          siblingPaths:
            siblingPaths === undefined || siblingPaths === null || siblingPaths.length === 0
              ? null
              : siblingPaths,
        }),
        () => centerWindowIfOutOfReach(quickWindow),
        () => quickWindow.show(),
        () => quickWindow.setFocus(),
      ]);
    });

    if (opened) {
      lastOpenedPath.value = path;
    }

    return opened ?? false;
  }

  async function openPrintViewFromMainWindow(path: string): Promise<boolean> {
    const type = determineFileType(path);

    if (type === 'unsupported' || type === 'audio' || isRawImageExtension(getFileExtension(path))) {
      showUnsupportedFileToast(getFileName(path), 'printView');
      return false;
    }

    if (isInsideArchive(path)) {
      const pathsOnDisk = await getPathsOnDisk([path]);
      return pathsOnDisk ? openPrintViewFromMainWindow(pathsOnDisk[0]) : false;
    }

    const opened = await runAuxiliaryWindowTask('print-view', async ({ window: printWindow, isCurrent }) => {
      return runAuxiliaryWindowSteps(isCurrent, [
        () => printWindow.setTitle(`Sigma File Manager | Print - ${getFileName(path)}`),
        () => printWindow.center(),
        () => printWindow.show(),
        () => printWindow.setFocus(),
        async () => {
          const didEmitLoadEvent = await emitAuxiliaryWindowEvent('print-view', PRINT_VIEW_LOAD_FILE_EVENT, {
            path,
            siblingPaths: null,
          });

          return didEmitLoadEvent;
        },
      ]);
    });

    return opened ?? false;
  }

  function loadFile(path: string): void {
    currentFilePath.value = path;
    isLoading.value = false;
  }

  async function closeWindow(): Promise<void> {
    await releaseAuxiliaryWindow('quick-view');
    lastOpenedPath.value = null;
  }

  async function isWindowVisible(): Promise<boolean> {
    const quickWindow = await getQuickViewWindow();

    if (quickWindow) {
      return await quickWindow.isVisible();
    }

    return false;
  }

  async function toggleQuickView(
    path: string,
    siblingPaths?: string[] | null,
  ): Promise<boolean> {
    if (isInsideArchive(path) && isQuickViewSupported(path)) {
      const pathsOnDisk = await getPathsOnDisk([path]);
      return pathsOnDisk ? toggleQuickView(pathsOnDisk[0], pathsOnDisk) : false;
    }

    const isVisible = await isWindowVisible();

    if (isVisible && lastOpenedPath.value === path) {
      await closeWindow();
      return true;
    }

    return await openFileFromMainWindow(path, siblingPaths);
  }

  async function ensureMainWindowDisplayedPathListener(): Promise<void> {
    if (displayedPathEventUnlisteners.value.length > 0) {
      return;
    }

    if (getCurrentWebviewWindow().label !== 'main') {
      return;
    }

    const unlisten = await listen<{ path: string | null }>(
      QUICK_VIEW_DISPLAYED_PATH_CHANGED_EVENT,
      (event) => {
        lastOpenedPath.value = event.payload.path;
      },
    );

    displayedPathEventUnlisteners.value = [unlisten];
  }

  return {
    currentFilePath,
    isLoading,
    fileType,
    fileName,
    fileAssetUrl,
    lastOpenedPath,
    loadFile,
    openFileFromMainWindow,
    openPrintViewFromMainWindow,
    closeWindow,
    isWindowVisible,
    toggleQuickView,
    getQuickViewWindow,
    getPrintViewWindow,
    ensureMainWindowDisplayedPathListener,
  };
});
