// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { ref } from 'vue';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import type { DirEntry } from '@/types/dir-entry';

const MAX_CONCURRENT_SHELL_THUMBNAILS = 2;

const handlerRequests = new Map<string, Promise<boolean>>();

interface ShellThumbnailRequest {
  entry: DirEntry;
  thumbnailKey: string;
}

export async function generateShellThumbnail(entry: DirEntry): Promise<string> {
  const thumbnailPath = await invoke<string>('generate_shell_thumbnail', {
    path: entry.path,
    modifiedTime: entry.modified_time,
    size: entry.size,
  });

  return convertFileSrc(thumbnailPath);
}

function hasThumbnailHandler(extension: string): Promise<boolean> {
  let handlerRequest = handlerRequests.get(extension);

  if (!handlerRequest) {
    handlerRequest = invoke<boolean>('has_shell_thumbnail_handler', { extension }).catch(() => false);
    handlerRequests.set(extension, handlerRequest);
  }

  return handlerRequest;
}

function getShellThumbnailKey(entry: DirEntry): string {
  return `${entry.path}|${entry.modified_time}|${entry.size}${entry.is_online_only ? '|online' : ''}`;
}

async function requestShellThumbnail(entry: DirEntry): Promise<string | undefined> {
  const extension = entry.ext?.toLowerCase();

  if (!extension || !await hasThumbnailHandler(extension)) {
    return undefined;
  }

  return generateShellThumbnail(entry).catch(() => undefined);
}

/** Thumbnails from Windows for file types SFM has no preview of its own for, such as HEIC, PSD and documents. */
export function useShellThumbnails() {
  const shellThumbnails = ref<Record<string, string>>({});
  const settledKeys = new Set<string>();
  let queue: ShellThumbnailRequest[] = [];
  let runningKeys = new Set<string>();

  async function processThumbnail(request: ShellThumbnailRequest, runningKeysOfFolder: Set<string>): Promise<void> {
    const thumbnail = await requestShellThumbnail(request.entry);

    runningKeysOfFolder.delete(request.thumbnailKey);

    if (runningKeysOfFolder === runningKeys) {
      settledKeys.add(request.thumbnailKey);

      if (thumbnail) {
        shellThumbnails.value = {
          ...shellThumbnails.value,
          [request.thumbnailKey]: thumbnail,
        };
      }

      processQueue();
    }
  }

  function processQueue(): void {
    while (runningKeys.size < MAX_CONCURRENT_SHELL_THUMBNAILS) {
      const request = queue.shift();

      if (!request) {
        return;
      }

      runningKeys.add(request.thumbnailKey);
      void processThumbnail(request, runningKeys);
    }
  }

  function getShellThumbnail(entry: DirEntry): string | undefined {
    const thumbnailKey = getShellThumbnailKey(entry);
    const thumbnail = shellThumbnails.value[thumbnailKey];

    if (
      thumbnail
      || !entry.ext
      || entry.is_dir
      || settledKeys.has(thumbnailKey)
      || runningKeys.has(thumbnailKey)
      || queue.some(request => request.thumbnailKey === thumbnailKey)
    ) {
      return thumbnail;
    }

    queue.push({
      entry,
      thumbnailKey,
    });
    processQueue();

    return undefined;
  }

  function cancelShellThumbnail(entry: DirEntry): void {
    const thumbnailKey = getShellThumbnailKey(entry);
    const requestIndex = queue.findIndex(request => request.thumbnailKey === thumbnailKey);

    if (requestIndex >= 0) {
      queue.splice(requestIndex, 1);
    }
  }

  function clearThumbnails(): void {
    shellThumbnails.value = {};
    settledKeys.clear();
    queue = [];
    runningKeys = new Set();
  }

  return {
    getShellThumbnail,
    cancelShellThumbnail,
    clearThumbnails,
  };
}
