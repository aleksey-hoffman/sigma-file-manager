// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { DirEntry } from '@/types/dir-entry';
import type { MediaDetails, MediaDetailsResult } from '@/types/media-details';
import { canHaveMediaDetails } from '@/utils/media-details';
import { createMovedPathResolver, type RenamedPath } from '@/utils/file-operation-paths';
import normalizePath from '@/utils/normalize-path';
import { rekeyPathMap } from '@/utils/rekey-path-map';
import uniqueId from '@/utils/unique-id';

type MediaDetailsCacheEntry = {
  /** The size and the modification time that the file had. */
  version: string;
  details: MediaDetails | null;
  isReadyForSorting: boolean;
  failedAt?: number;
};

export type MediaDetailsRequest = {
  /** Resolves with the number of files that could be read. */
  finished: Promise<number>;
  cancel: () => void;
};

const MAX_CACHED_FILES = 20_000;
const MAX_FILES_IN_REQUEST = 1000;
const FAILED_FILE_RETRY_MS = 15_000;

export const useMediaDetailsStore = defineStore('media-details', () => {
  const detailsByPath = new Map<string, MediaDetailsCacheEntry>();
  const retainedPaths = new Map<string, number>();
  const displayRevision = ref(0);
  const sortRevision = ref(0);

  function getVersion(entry: DirEntry): string {
    return `${entry.size}:${entry.modified_time}`;
  }

  /** The details of an older version of the file stay until the new ones are there. Undefined when nothing is known. */
  function getDetails(entry: DirEntry): MediaDetails | null | undefined {
    if (!canHaveMediaDetails(entry)) {
      return null;
    }

    return displayRevision.value >= 0 ? detailsByPath.get(normalizePath(entry.path))?.details : undefined;
  }

  function getDetailsForSorting(entry: DirEntry): MediaDetails | null {
    const cached = detailsByPath.get(normalizePath(entry.path));
    return cached?.isReadyForSorting ? cached.details : null;
  }

  function needsDetails(entry: DirEntry): boolean {
    if (!canHaveMediaDetails(entry)) {
      return false;
    }

    const cached = detailsByPath.get(normalizePath(entry.path));

    return cached?.version !== getVersion(entry)
      || (cached.failedAt !== undefined && Date.now() - cached.failedAt > FAILED_FILE_RETRY_MS);
  }

  function requestDetails(entries: DirEntry[], options: { isBackground: boolean }): MediaDetailsRequest {
    const requested = entries.filter(needsDetails).slice(0, MAX_FILES_IN_REQUEST);

    if (requested.length === 0) {
      if (!options.isBackground) displayRevision.value++;

      return {
        finished: Promise.resolve(0),
        cancel: () => undefined,
      };
    }

    const requestId = uniqueId();
    let isCancelled = false;
    let isFinished = false;

    async function load(): Promise<number> {
      let results: MediaDetailsResult[] = [];

      try {
        results = await invoke<MediaDetailsResult[]>('get_media_details', {
          requestId,
          paths: requested.map(entry => entry.path),
          isBackground: options.isBackground,
        });
      }
      catch (error) {
        console.error('Failed to read media details:', error);
      }

      isFinished = true;
      requested.forEach((entry, index) => saveResult(entry, results[index], isCancelled));
      trimCache();

      if (!options.isBackground) {
        displayRevision.value++;
      }

      return results.filter(result => result.isRead).length;
    }

    return {
      finished: load(),
      cancel: () => {
        if (isFinished || isCancelled) {
          return;
        }

        isCancelled = true;
        invoke('cancel_media_details', { requestId }).catch(() => undefined);
      },
    };
  }

  function saveResult(entry: DirEntry, result: MediaDetailsResult | undefined, isCancelled: boolean): void {
    if (!result?.isRead && isCancelled) {
      return;
    }

    const path = normalizePath(entry.path);

    const isReadyForSorting = detailsByPath.get(path)?.isReadyForSorting ?? false;

    detailsByPath.delete(path);
    detailsByPath.set(path, {
      version: getVersion(entry),
      details: result?.details ?? null,
      isReadyForSorting,
      failedAt: result?.isRead ? undefined : Date.now(),
    });
  }

  function refreshDisplay(): void {
    displayRevision.value++;
  }

  /** Call it when a whole folder was read. Rows would move again and again if they were sorted by a part of it. */
  function setReadyForSorting(entries: DirEntry[]): void {
    for (const entry of entries) {
      const cached = detailsByPath.get(normalizePath(entry.path));

      if (cached) {
        cached.isReadyForSorting = true;
      }
    }

    sortRevision.value++;
  }

  /** Keeps the details of a sorted folder, however large it is, until the returned function is called. */
  function retainDetails(entries: DirEntry[]): () => void {
    const paths = entries.map(entry => normalizePath(entry.path));

    for (const path of paths) {
      retainedPaths.set(path, (retainedPaths.get(path) ?? 0) + 1);
    }

    return () => {
      for (const path of paths) {
        const remaining = (retainedPaths.get(path) ?? 1) - 1;

        if (remaining > 0) retainedPaths.set(path, remaining);
        else retainedPaths.delete(path);
      }

      trimCache();
    };
  }

  function trimCache(): void {
    const limit = MAX_CACHED_FILES + retainedPaths.size;

    if (detailsByPath.size <= limit) return;

    for (const path of detailsByPath.keys()) {
      if (!retainedPaths.has(path)) detailsByPath.delete(path);
      if (detailsByPath.size <= limit) break;
    }
  }

  function remapPaths(renamedPaths: RenamedPath[]): void {
    if (rekeyPathMap(detailsByPath, createMovedPathResolver(renamedPaths))) {
      displayRevision.value++;
      sortRevision.value++;
    }
  }

  return {
    displayRevision,
    sortRevision,
    getDetails,
    getDetailsForSorting,
    needsDetails,
    requestDetails,
    refreshDisplay,
    setReadyForSorting,
    retainDetails,
    remapPaths,
  };
});
