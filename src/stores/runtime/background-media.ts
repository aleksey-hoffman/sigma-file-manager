// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { ref } from 'vue';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { useUserPathsStore } from '@/stores/storage/user-paths';
import {
  backgroundMedia,
  getBackgroundPreviewFileName,
  getBackgroundPreviewSourceUrl,
  getBackgroundSourceUrl,
  isBundledBackground,
} from '@/data/background-media';
import type { BackgroundMedia } from '@/data/background-media';
import normalizePath from '@/utils/normalize-path';
import { withTimeout } from '@/utils/with-timeout';
import {
  getFileName,
  getPathOrUrlExtension,
  isHttpUrl,
  safeFileNameFromUrl,
} from '@/utils/remote-file';

export type CustomBackgroundEntry = {
  path: string;
  fileName: string;
};

export type RemoteBackgroundStatus = 'checking' | 'available' | 'unavailable';

export type SelectionRequests = {
  lastRequest: number;
  oldestValidRequest: number;
  pendingMediaId: string | null;
};

const REMOTE_PREVIEW_TIMEOUT_MS = 15_000;
const REMOTE_RETRY_DELAY_MS = 60_000;
const downloadableBackgrounds = backgroundMedia.filter(media => !isBundledBackground(media));

const fileNameCollator = new Intl.Collator(undefined, { sensitivity: 'base' });

function compareFileNames(left: CustomBackgroundEntry, right: CustomBackgroundEntry): number {
  return fileNameCollator.compare(left.fileName, right.fileName);
}

const mediaExtensions = new Set([
  'jpg', 'jpeg', 'png', 'gif', 'webp',
  'mp4', 'webm', 'ogg', 'mov', 'avi', 'mkv',
]);

type RefreshBackgroundsOptions = {
  timeoutMs?: number;
};

async function readCustomBackgroundEntries(
  path: string,
  options: RefreshBackgroundsOptions = {},
): Promise<CustomBackgroundEntry[]> {
  const { timeoutMs } = options;
  const command = typeof timeoutMs === 'number' ? 'read_dir_with_timeout' : 'read_dir';
  const commandArgs: Record<string, unknown> = { path };

  if (typeof timeoutMs === 'number') {
    commandArgs.timeoutMs = timeoutMs;
  }

  const result = await invoke<{
    entries: Array<{
      name: string;
      path: string;
      is_file: boolean;
      ext?: string;
    }>;
  }>(command, commandArgs);

  return (result.entries ?? [])
    .filter(entry => entry.is_file)
    .filter((entry) => {
      const extension = (entry.ext ?? getPathOrUrlExtension(entry.name)).toLowerCase();

      return mediaExtensions.has(extension);
    })
    .map(entry => ({
      path: entry.path,
      fileName: entry.name,
    }))
    .sort(compareFileNames);
}

function mergeEntries(
  existingEntries: CustomBackgroundEntry[],
  incomingEntries: CustomBackgroundEntry[],
): CustomBackgroundEntry[] {
  const entriesByPath = new Map(existingEntries.map(entry => [entry.path, entry]));

  for (const entry of incomingEntries) {
    entriesByPath.set(entry.path, entry);
  }

  return [...entriesByPath.values()].sort(compareFileNames);
}

async function listCachedFiles(
  cacheDir: string,
  options: RefreshBackgroundsOptions,
): Promise<Record<string, string>> {
  if (!cacheDir) {
    return {};
  }

  function listFiles() {
    return invoke<string[]>('list_cached_backgrounds', { cacheDir });
  }

  try {
    const paths = typeof options.timeoutMs === 'number'
      ? await withTimeout(listFiles, 'list cached backgrounds', options.timeoutMs)
      : await listFiles();

    return Object.fromEntries(paths.map(path => [getFileName(path), path]));
  }
  catch {
    return {};
  }
}

async function canDownload(url: string): Promise<boolean> {
  try {
    const response = await fetch(url, {
      // A fresh copy in the HTTP cache would hide that the server can't be reached.
      cache: 'no-cache',
      signal: AbortSignal.timeout(REMOTE_PREVIEW_TIMEOUT_MS),
    });
    await response.blob();
    return response.ok;
  }
  catch {
    return false;
  }
}

export const useBackgroundMediaStore = defineStore('backgroundMedia', () => {
  const customBackgrounds = ref<CustomBackgroundEntry[]>([]);
  const cachedBackgrounds = ref<Record<string, string>>({});
  const cachedPreviews = ref<Record<string, string>>({});
  const isCacheListed = ref(false);
  const remoteStatuses = ref<Record<string, RemoteBackgroundStatus>>({});
  const unusableMediaUrls = ref<Set<string>>(new Set());
  const mediaVersions = ref<Record<string, number>>({});
  const selectionRequests = ref<Record<string, SelectionRequests>>({});
  const replacedBackgrounds = new Set<string>();
  const pendingDownloads = new Map<string, Promise<boolean>>();
  let lastDownloadFailureAt: number | null = null;

  function getLocalMediaUrl(path: string): string {
    const version = mediaVersions.value[normalizePath(path)];
    const url = convertFileSrc(path);

    return version ? `${url}?v=${version}` : url;
  }

  /** The new URL makes the webview read the file again and drops the "unusable" mark of the old one. */
  function renewMediaUrl(path: string) {
    const key = normalizePath(path);
    mediaVersions.value[key] = (mediaVersions.value[key] ?? 0) + 1;
  }

  function isMediaUnusable(path: string): boolean {
    return unusableMediaUrls.value.has(getLocalMediaUrl(path));
  }

  function retryCustomBackgrounds() {
    customBackgrounds.value
      .filter(entry => isMediaUnusable(entry.path))
      .forEach(entry => renewMediaUrl(entry.path));
  }

  function getSelectionRequests(targetId: string): SelectionRequests {
    selectionRequests.value[targetId] ??= {
      lastRequest: 0,
      oldestValidRequest: 0,
      pendingMediaId: null,
    };

    return selectionRequests.value[targetId];
  }

  async function refreshBackgrounds(options: RefreshBackgroundsOptions = {}): Promise<void> {
    await Promise.all([
      refreshCustomBackgrounds(options),
      refreshCachedBackgrounds(options),
    ]);
  }

  async function refreshCachedBackgrounds(options: RefreshBackgroundsOptions): Promise<void> {
    const { customPaths } = useUserPathsStore();
    const [backgrounds, previews] = await Promise.all([
      listCachedFiles(customPaths.appUserDataSourceBackgroundsPath, options),
      listCachedFiles(customPaths.appUserDataSourceBackgroundPreviewsPath, options),
    ]);

    cachedBackgrounds.value = backgrounds;
    cachedPreviews.value = previews;
    isCacheListed.value = true;
  }

  async function cachePreview(media: BackgroundMedia): Promise<void> {
    const cacheDir = useUserPathsStore().customPaths.appUserDataSourceBackgroundPreviewsPath;
    const fileName = getBackgroundPreviewFileName(media);

    if (!cacheDir || cachedPreviews.value[fileName]) {
      return;
    }

    try {
      cachedPreviews.value[fileName] = await invoke<string>('resolve_background_source_to_cache', {
        url: getBackgroundPreviewSourceUrl(media),
        cacheDir,
        filename: fileName,
        replaceExisting: false,
      });
    }
    catch {
      // The full-size file is shown instead.
    }
  }

  function isBackgroundUsable(media: BackgroundMedia): boolean {
    const cachedPath = cachedBackgrounds.value[media.fileName];

    return Boolean(cachedPath) && !isMediaUnusable(cachedPath);
  }

  function isBackgroundBeyondRepair(media: BackgroundMedia): boolean {
    return replacedBackgrounds.has(media.fileName) && !isBackgroundUsable(media);
  }

  async function downloadBackground(media: BackgroundMedia, cacheDir: string): Promise<boolean> {
    const replaceExisting = Boolean(cachedBackgrounds.value[media.fileName]);

    try {
      const path = await invoke<string>('resolve_background_source_to_cache', {
        url: getBackgroundSourceUrl(media),
        cacheDir,
        filename: media.fileName,
        replaceExisting,
      });

      if (replaceExisting) {
        replacedBackgrounds.add(media.fileName);
      }

      if (isMediaUnusable(path)) {
        renewMediaUrl(path);
      }

      cachedBackgrounds.value[media.fileName] = path;
      lastDownloadFailureAt = null;
      void cachePreview(media);
      return true;
    }
    catch (error) {
      console.warn(`Failed to download background "${media.fileName}":`, error);
      remoteStatuses.value[media.fileName] = 'unavailable';
      lastDownloadFailureAt = Date.now();
      return false;
    }
  }

  async function ensureBackgroundCached(media: BackgroundMedia): Promise<boolean> {
    if (isBundledBackground(media) || isBackgroundUsable(media)) {
      return true;
    }

    if (isBackgroundBeyondRepair(media)) {
      remoteStatuses.value[media.fileName] = 'unavailable';
      return false;
    }

    const pendingDownload = pendingDownloads.get(media.fileName);

    if (pendingDownload) {
      return pendingDownload;
    }

    const cacheDir = useUserPathsStore().customPaths.appUserDataSourceBackgroundsPath;

    if (!cacheDir) {
      return false;
    }

    const download = downloadBackground(media, cacheDir)
      .finally(() => pendingDownloads.delete(media.fileName));
    pendingDownloads.set(media.fileName, download);
    return download;
  }

  /** False for a while after a failed download, so stepping through backgrounds doesn't wait for each one to fail. */
  function shouldTryDownloading(): boolean {
    return lastDownloadFailureAt === null || Date.now() - lastDownloadFailureAt > REMOTE_RETRY_DELAY_MS;
  }

  function resetDownloadFailures() {
    lastDownloadFailureAt = null;
  }

  async function checkRemoteBackground(media: BackgroundMedia): Promise<void> {
    if (isBackgroundBeyondRepair(media)) {
      remoteStatuses.value[media.fileName] = 'unavailable';
      return;
    }

    const status = remoteStatuses.value[media.fileName];

    if (status === 'checking') {
      return;
    }

    if (status !== 'available') {
      remoteStatuses.value[media.fileName] = 'checking';
    }

    const isAvailable = await canDownload(getBackgroundPreviewSourceUrl(media));
    remoteStatuses.value[media.fileName] = isAvailable ? 'available' : 'unavailable';
  }

  /** A loaded preview proves that the full-size file next to it can be downloaded too. */
  async function checkRemoteBackgrounds(): Promise<void> {
    await Promise.all(downloadableBackgrounds.map(media => (
      isBackgroundUsable(media) ? cachePreview(media) : checkRemoteBackground(media)
    )));
  }

  function markMediaUnusable(url: string) {
    unusableMediaUrls.value.add(url);
  }

  async function refreshCustomBackgrounds(
    options: { timeoutMs?: number } = {},
  ): Promise<CustomBackgroundEntry[]> {
    const userPathsStore = useUserPathsStore();
    const customBackgroundsPath = userPathsStore.customPaths.appStorageCustomBackgroundsPath;

    if (!customBackgroundsPath) {
      customBackgrounds.value = [];
      return [];
    }

    try {
      const entries = await readCustomBackgroundEntries(customBackgroundsPath, options);

      customBackgrounds.value = entries;
      return entries;
    }
    catch {
      return customBackgrounds.value;
    }
  }

  function addOptimisticEntries(entries: CustomBackgroundEntry[]) {
    customBackgrounds.value = mergeEntries(customBackgrounds.value, entries);
  }

  async function addFilesFromPaths(sourcePaths: string[]): Promise<CustomBackgroundEntry[]> {
    const userPathsStore = useUserPathsStore();
    const customBackgroundsPath = userPathsStore.customPaths.appStorageCustomBackgroundsPath;

    if (sourcePaths.length === 0 || !customBackgroundsPath) {
      return [];
    }

    await invoke('ensure_directory', { directoryPath: customBackgroundsPath });

    const copiedPaths = await invoke<string[]>('copy_files_to_backgrounds', {
      sourcePaths,
      destinationPath: customBackgroundsPath,
    });

    if (copiedPaths.length === 0) {
      return refreshCustomBackgrounds();
    }

    copiedPaths.forEach(renewMediaUrl);
    const addedEntries = copiedPaths.map(path => ({
      path,
      fileName: getFileName(path),
    }));
    addOptimisticEntries(addedEntries);
    await refreshCustomBackgrounds();

    return addedEntries;
  }

  async function addMediaUrl(url: string): Promise<CustomBackgroundEntry | null> {
    const userPathsStore = useUserPathsStore();
    const customBackgroundsPath = userPathsStore.customPaths.appStorageCustomBackgroundsPath;
    const trimmedUrl = url.trim();

    if (!trimmedUrl || !isHttpUrl(trimmedUrl) || !customBackgroundsPath) {
      return null;
    }

    const downloadedPath = await invoke<string>('download_custom_background', {
      url: trimmedUrl,
      destinationDir: customBackgroundsPath,
      filename: safeFileNameFromUrl(trimmedUrl),
    });
    renewMediaUrl(downloadedPath);
    const downloadedFileName = getFileName(downloadedPath);
    const addedEntry = {
      path: downloadedPath,
      fileName: downloadedFileName,
    };
    addOptimisticEntries([addedEntry]);
    await refreshCustomBackgrounds();

    return addedEntry;
  }

  async function removeCustomBackground(path: string): Promise<void> {
    await invoke('delete_items', {
      paths: [path],
      useTrash: true,
    });

    await refreshCustomBackgrounds();
  }

  return {
    customBackgrounds,
    cachedBackgrounds,
    cachedPreviews,
    isCacheListed,
    remoteStatuses,
    unusableMediaUrls,
    getLocalMediaUrl,
    getSelectionRequests,
    retryCustomBackgrounds,
    refreshBackgrounds,
    ensureBackgroundCached,
    shouldTryDownloading,
    resetDownloadFailures,
    checkRemoteBackgrounds,
    markMediaUnusable,
    refreshCustomBackgrounds,
    addFilesFromPaths,
    addMediaUrl,
    removeCustomBackground,
  };
});
