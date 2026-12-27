// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import type { DirEntry, DirEntryItemCount, DirItemCountOptions } from '@/types/dir-entry';
import { createMovedPathResolver, type RenamedPath } from '@/utils/file-operation-paths';
import { rekeyPathMap } from '@/utils/rekey-path-map';
import normalizePath from '@/utils/normalize-path';

export type ItemCountStatus = 'loading' | 'loaded' | 'error';

export type ItemCountCacheEntry = DirEntryItemCount & {
  status: ItemCountStatus;
  isStale?: boolean;
  requestId?: number;
  loadingStartedAt?: number;
};

export type ItemCountBatchRequestOptions = {
  includeHiddenFiles?: boolean;
};

const MAX_ITEM_COUNT_CACHE_ENTRIES = 5000;
const ITEM_COUNT_LOADING_RETRY_MS = 15000;

export const useItemCountsStore = defineStore('item-counts', () => {
  function createBucket() {
    return {
      counts: new Map<string, ItemCountCacheEntry>(),
      retained: new Map<string, number>(),
    };
  }

  const buckets = [createBucket(), createBucket()];

  function bucket(includeHidden: boolean) {
    return buckets[Number(includeHidden)];
  }

  const displayRevision = ref(0);
  const sortRevision = ref(0);
  let requestSequence = 0;

  function retainCounts(paths: string[], includeHidden: boolean) {
    const cache = bucket(includeHidden);
    const keys = new Set(paths.map(path => normalizePath(path)));

    for (const key of keys) {
      cache.retained.set(key, (cache.retained.get(key) ?? 0) + 1);
    }

    return () => {
      for (const key of keys) {
        const remaining = (cache.retained.get(key) ?? 1) - 1;

        if (remaining > 0) cache.retained.set(key, remaining);
        else cache.retained.delete(key);
      }

      trimCache(cache);
    };
  }

  function getItemCount(path: string, includeHidden = false): number | undefined {
    if (!isDisplayRevisionActive()) {
      return undefined;
    }

    return getDisplayedItemCount(bucket(includeHidden).counts.get(normalizePath(path)));
  }

  function getDisplayedItemCount(entry: ItemCountCacheEntry | undefined): number | undefined {
    if (entry?.status === 'loaded' || (entry?.status === 'loading' && entry.isStale)) {
      return entry.item_count;
    }

    return undefined;
  }

  function isLoading(path: string, includeHidden = false): boolean {
    if (!isDisplayRevisionActive()) {
      return false;
    }

    return bucket(includeHidden).counts.get(normalizePath(path))?.status === 'loading';
  }

  function hasSufficientItemCount(path: string, includeHidden = false): boolean {
    const entry = bucket(includeHidden).counts.get(normalizePath(path));

    if (!entry || entry.status === 'error') {
      return false;
    }

    if (entry.status === 'loading') {
      return Date.now() - (entry.loadingStartedAt ?? 0) < ITEM_COUNT_LOADING_RETRY_MS;
    }

    return !entry.isStale;
  }

  function getPathsNeedingItemCounts(paths: string[], includeHidden = false): string[] {
    return Array.from(new Set(paths.map(path => normalizePath(path))))
      .filter(path => !hasSufficientItemCount(path, includeHidden));
  }

  function mergeEntry(entry: DirEntry, includeHidden = false): DirEntry {
    const itemCount = getItemCount(entry.path, includeHidden);

    if (!entry.is_dir || itemCount === undefined) {
      return entry;
    }

    return {
      ...entry,
      item_count: itemCount,
    };
  }

  function primeItemCounts(
    entries: DirEntry[],
    options?: ItemCountBatchRequestOptions,
  ): void {
    const includeHidden = options?.includeHiddenFiles ?? false;
    const cache = bucket(includeHidden);
    const countsByPath = cache.counts;

    let updatedEntries = 0;

    for (const entry of entries) {
      if (!entry.is_dir || entry.item_count === null) {
        continue;
      }

      const normalizedPath = normalizePath(entry.path);

      countsByPath.set(normalizedPath, {
        path: normalizedPath,
        item_count: entry.item_count,
        status: 'loaded',
      });
      updatedEntries++;
    }

    if (updatedEntries > 0) {
      trimCache(cache);
      displayRevision.value++;
      sortRevision.value++;
    }
  }

  async function requestItemCountsBatch(
    paths: string[],
    options?: ItemCountBatchRequestOptions,
  ): Promise<boolean> {
    const includeHidden = options?.includeHiddenFiles ?? false;
    const cache = bucket(includeHidden);
    const countsByPath = cache.counts;
    const pathsToFetch = getPathsNeedingItemCounts(paths, includeHidden);

    if (pathsToFetch.length === 0) {
      return false;
    }

    const requestId = ++requestSequence;

    for (const path of pathsToFetch) {
      const previousItemCount = getDisplayedItemCount(countsByPath.get(path));

      countsByPath.delete(path);
      countsByPath.set(path, {
        path,
        item_count: previousItemCount ?? 0,
        status: 'loading',
        isStale: previousItemCount !== undefined,
        requestId,
        loadingStartedAt: Date.now(),
      });
    }

    trimCache(cache);
    displayRevision.value++;

    try {
      const results = await invoke<DirEntryItemCount[]>('get_dir_item_counts_batch', {
        paths: pathsToFetch,
        options: {
          includeHidden,
        } satisfies DirItemCountOptions,
      });
      const resultsByPath = new Map(results.map(result => [normalizePath(result.path), result]));
      let updatedEntries = 0;

      for (const path of pathsToFetch) {
        const existing = countsByPath.get(path);

        if (existing?.requestId !== requestId) {
          continue;
        }

        const result = resultsByPath.get(path);

        countsByPath.delete(path);
        countsByPath.set(path, {
          path,
          item_count: result?.item_count ?? 0,
          status: result ? 'loaded' : 'error',
          requestId,
        });
        updatedEntries++;
      }

      trimCache(cache);
      displayRevision.value++;
      return updatedEntries > 0;
    }
    catch {
      let updatedEntries = 0;

      for (const path of pathsToFetch) {
        const existing = countsByPath.get(path);

        if (existing?.requestId !== requestId) {
          continue;
        }

        countsByPath.delete(path);
        countsByPath.set(path, {
          path,
          item_count: 0,
          status: 'error',
          requestId,
        });
        updatedEntries++;
      }

      trimCache(cache);
      displayRevision.value++;
      return updatedEntries > 0;
    }
  }

  function invalidate(paths: string[]): void {
    for (const cache of buckets) invalidateBucket(cache.counts, paths);
  }

  function invalidateBucket(countsByPath: Map<string, ItemCountCacheEntry>, paths: string[]) {
    let didRemoveEntries = false;

    for (const path of paths) {
      const normalizedPath = normalizePath(path);
      const previousItemCount = getDisplayedItemCount(countsByPath.get(normalizedPath));

      if (previousItemCount === undefined) {
        didRemoveEntries = countsByPath.delete(normalizedPath) || didRemoveEntries;
        continue;
      }

      countsByPath.set(normalizedPath, {
        path: normalizedPath,
        item_count: previousItemCount,
        status: 'loaded',
        isStale: true,
      });
    }

    if (didRemoveEntries) {
      displayRevision.value++;
    }
  }

  function clear(): void {
    for (const cache of buckets) cache.counts.clear();
    displayRevision.value++;
  }

  function remapPaths(renamedPaths: RenamedPath[]): void {
    const resolvePath = createMovedPathResolver(renamedPaths);
    const changed = buckets.map(cache => rekeyPathMap(cache.counts, resolvePath, (entry, nextPath) => ({
      ...entry,
      path: nextPath,
    }))).includes(true);

    if (changed) {
      displayRevision.value++;
      sortRevision.value++;
    }
  }

  function refreshSortRevision(): void {
    sortRevision.value++;
  }

  function trimCache(cache: ReturnType<typeof createBucket>): void {
    // Active sort keys and visible rows live until the last pane releases them.
    const limit = MAX_ITEM_COUNT_CACHE_ENTRIES + cache.retained.size;

    if (cache.counts.size <= limit) return;

    for (const key of cache.counts.keys()) {
      if (!cache.retained.has(key)) cache.counts.delete(key);
      if (cache.counts.size <= limit) break;
    }
  }

  function isDisplayRevisionActive(): boolean {
    return displayRevision.value >= 0;
  }

  return {
    displayRevision,
    sortRevision,
    refreshSortRevision,
    getItemCount,
    isLoading,
    hasSufficientItemCount,
    getPathsNeedingItemCounts,
    mergeEntry,
    primeItemCounts,
    requestItemCountsBatch,
    retainCounts,
    remapPaths,
    invalidate,
    clear,
  };
});
