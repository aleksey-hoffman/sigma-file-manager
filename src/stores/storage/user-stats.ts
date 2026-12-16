// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { invoke } from '@tauri-apps/api/core';
import { LazyStore } from '@tauri-apps/plugin-store';
import { ref, computed } from 'vue';
import { useUserPathsStore } from './user-paths';
import type { MovedPathPair } from '@/stores/runtime/clipboard';
import type {
  UserStats,
  FavoriteItem,
  HistoryItem,
  FrequentItem,
  ItemTag,
  TaggedItem,
} from '@/types/user-stats';
import { DEFAULT_TAG_NAME_KEYS, DEFAULT_USER_STATS } from '@/types/user-stats';
import {
  canUseStartupStorageFastPath,
  getStartupStorageFile,
  getStartupStorageRecord,
  type StartupStorageFileBootstrap,
} from './utils/startup-storage-bootstrap';
import { i18n } from '@/localization';
import {
  createMovedPathResolver,
  normalizePathForComparison,
  replacePathPrefix,
} from '@/utils/file-operation-paths';
import { getTagsByIdsInListOrder } from '@/utils/item-tag-order';
import { reconcileMissingTagDefinitions as mergeTagDefinitionsFromTaggedItems } from '@/utils/reconcile-user-stats-tags';
import { haveSameKeyOrder, haveSameKeys } from '@/utils/reorder-matching-items';
import { canonicalizePath, getParentPath, isWslPath } from '@/utils/normalize-path';
import { isVirtualLocationPath } from '@/utils/virtual-path-constants';

export const HISTORY_MAX_ITEMS = 100;
export const FREQUENT_ITEMS_MAX = 100;
const PATH_EXISTS_BATCH_SIZE = 4;

type StoredPathItems = Pick<UserStats, 'pins' | 'favorites' | 'taggedItems' | 'history' | 'frequentItems'>;

function itemPathKey(path: string): string {
  return isWslPath(path) ? canonicalizePath(path) : normalizePathForComparison(path);
}

function getTagDisplayName(tag: ItemTag): string {
  const nameKey = DEFAULT_TAG_NAME_KEYS[tag.id];
  const defaultTag = DEFAULT_USER_STATS.tags.find(candidate => candidate.id === tag.id);

  if (!nameKey || tag.name !== defaultTag?.name) {
    return tag.name;
  }

  return String(i18n.global.t(nameKey));
}

export const useUserStatsStore = defineStore('userStats', () => {
  const userPathsStore = useUserPathsStore();
  const userStatsStorage = ref<LazyStore | null>(null);
  const userStats = ref<UserStats>(structuredClone(DEFAULT_USER_STATS));
  let listeningForSavedItems = false;
  let deferredMaintenancePromise: Promise<void> | null = null;

  const favorites = computed(() => userStats.value.favorites);
  const pins = computed(() => userStats.value.pins);
  const favoritePathsByFolder = computed(() => indexByParent(favorites.value));
  const pinPathsByFolder = computed(() => indexByParent(pins.value));

  function indexByParent(items: { path: string }[]) {
    const index = new Map<string, Set<string>>();

    for (const { path } of items) {
      const parent = getParentPath(path);
      if (!parent) continue;

      const key = itemPathKey(parent);
      const paths = index.get(key) ?? new Set<string>();
      paths.add(itemPathKey(path));
      index.set(key, paths);
    }

    return index;
  }

  function getFolderPinMatcher(path: string, includeFavorites: boolean) {
    const parentKey = itemPathKey(path);
    const pinned = pinPathsByFolder.value.get(parentKey);
    const starred = includeFavorites ? favoritePathsByFolder.value.get(parentKey) : undefined;

    if (!pinned && !starred) return undefined;

    return (entryPath: string) => {
      const key = itemPathKey(entryPath);
      return pinned?.has(key) || starred?.has(key) || false;
    };
  }

  function isPinned(path: string): boolean {
    const parent = getParentPath(path);
    return parent !== null && (pinPathsByFolder.value.get(itemPathKey(parent))?.has(itemPathKey(path)) ?? false);
  }

  async function togglePins(paths: string[]) {
    const selected = new Map<string, string>();

    for (const path of paths) {
      if (getParentPath(path)) selected.set(itemPathKey(path), path);
    }

    if (!selected.size) return;

    const missing = [...selected.values()].filter(path => !isPinned(path));

    if (missing.length) {
      userStats.value.pins.push(...missing.map(path => ({ path })));
    }
    else {
      userStats.value.pins = pins.value.filter(item => !selected.has(itemPathKey(item.path)));
    }

    await saveStats({ pinsChanged: true });
  }

  const tags = computed(() => userStats.value.tags.map((tag) => {
    const displayName = getTagDisplayName(tag);
    return displayName === tag.name
      ? tag
      : {
          ...tag,
          name: displayName,
        };
  }));
  const taggedItems = computed(() => userStats.value.taggedItems);
  const history = computed(() => userStats.value.history);
  const frequentItems = computed(() => userStats.value.frequentItems);

  const sortedHistory = computed(() => {
    return [...userStats.value.history].sort((itemA, itemB) => itemB.openedAt - itemA.openedAt);
  });

  const sortedFrequentItems = computed(() => {
    return [...userStats.value.frequentItems].sort((itemA, itemB) => itemB.openCount - itemA.openCount);
  });

  async function initStorage() {
    try {
      if (!userStatsStorage.value) {
        userStatsStorage.value = new LazyStore(userPathsStore.customPaths.appUserDataStatsPath);
      }
    }
    catch (error) {
      console.error('Failed to initialize user stats storage:', error);
    }
  }

  async function loadStats() {
    try {
      const storedStats = await userStatsStorage.value?.entries();

      applyStatsRecord(storedStats ? Object.fromEntries(storedStats) : null);
      await deduplicateHistory();
    }
    catch (error) {
      console.error('Failed to load user stats:', error);
    }
  }

  function applyStatsRecord(statsRecord: Record<string, unknown> | null) {
    if (!statsRecord) {
      return;
    }

    for (const [key, value] of Object.entries(statsRecord)) {
      if (key === 'favorites' || key === 'pins') {
        userStats.value[key] = Array.isArray(value)
          ? value.filter(item => typeof item?.path === 'string' && item.path.length > 0)
          : [];
      }
      else if (key in userStats.value) {
        (userStats.value as Record<string, unknown>)[key] = value;
      }
    }
  }

  async function loadStatsFromBootstrap(bootstrapFile?: StartupStorageFileBootstrap): Promise<boolean> {
    if (!canUseStartupStorageFastPath(bootstrapFile)) {
      return false;
    }

    applyStatsRecord(getStartupStorageRecord(bootstrapFile));
    await deduplicateHistory();
    return true;
  }

  async function reconcileMissingTagDefinitions() {
    const didChange = mergeTagDefinitionsFromTaggedItems(
      userStats.value.tags,
      userStats.value.taggedItems,
      (tagId) => {
        const labelSource = tagId.startsWith('tag-') ? tagId.slice(4) : tagId;
        return String(i18n.global.t('tags.recoveredTag', { id: labelSource }));
      },
    );

    if (didChange) {
      await saveStats();
    }
  }

  async function deduplicateHistory() {
    const seenPaths = new Set<string>();
    const deduplicatedHistory: HistoryItem[] = [];

    for (const item of userStats.value.history) {
      if (!seenPaths.has(item.path)) {
        seenPaths.add(item.path);
        deduplicatedHistory.push(item);
      }
    }

    if (deduplicatedHistory.length !== userStats.value.history.length) {
      userStats.value.history = deduplicatedHistory;
      await saveStats();
    }
  }

  function enforceUserStatsListLimits() {
    if (userStats.value.history.length > HISTORY_MAX_ITEMS) {
      const sortedByNewest = [...userStats.value.history].sort(
        (itemA, itemB) => itemB.openedAt - itemA.openedAt,
      );
      userStats.value.history = sortedByNewest.slice(0, HISTORY_MAX_ITEMS);
    }

    if (userStats.value.frequentItems.length > FREQUENT_ITEMS_MAX) {
      userStats.value.frequentItems.sort((itemA, itemB) => itemB.openCount - itemA.openCount);
      userStats.value.frequentItems = userStats.value.frequentItems.slice(
        0,
        FREQUENT_ITEMS_MAX,
      );
    }
  }

  async function saveStats({ favoritesChanged = false, pinsChanged = false } = {}) {
    try {
      enforceUserStatsListLimits();

      if (userStatsStorage.value) {
        // A preloaded picker can still have an older snapshot when it records history.
        if (pinsChanged) {
          await userStatsStorage.value.set('pins', userStats.value.pins);
        }

        if (favoritesChanged) {
          await userStatsStorage.value.set('favorites', userStats.value.favorites);
        }

        await userStatsStorage.value.set('tags', userStats.value.tags);
        await userStatsStorage.value.set('taggedItems', userStats.value.taggedItems);
        await userStatsStorage.value.set('history', userStats.value.history);
        await userStatsStorage.value.set('frequentItems', userStats.value.frequentItems);
        await userStatsStorage.value.save();
      }
    }
    catch (error) {
      console.error('Failed to save user stats:', error);
    }
  }

  function isFavorite(path: string): boolean {
    const parent = getParentPath(path);
    const key = itemPathKey(path);

    if (parent) {
      return favoritePathsByFolder.value.get(itemPathKey(parent))?.has(key) ?? false;
    }

    return favorites.value.some(item => itemPathKey(item.path) === key);
  }

  async function addToFavorites(path: string) {
    if (isFavorite(path)) return;

    const newFavorite: FavoriteItem = {
      path,
      addedAt: Date.now(),
    };

    userStats.value.favorites.push(newFavorite);
    await saveStats({ favoritesChanged: true });
  }

  async function removeFromFavorites(path: string) {
    const key = itemPathKey(path);
    const remaining = favorites.value.filter(item => itemPathKey(item.path) !== key);

    if (remaining.length !== favorites.value.length) {
      userStats.value.favorites = remaining;
      await saveStats({ favoritesChanged: true });
    }
  }

  async function toggleFavorite(path: string): Promise<boolean> {
    if (isFavorite(path)) {
      await removeFromFavorites(path);
      return false;
    }
    else {
      await addToFavorites(path);
      return true;
    }
  }

  function getItemTags(path: string): ItemTag[] {
    const taggedItem = userStats.value.taggedItems.find(item => item.path === path);

    if (!taggedItem) return [];

    return getTagsByIdsInListOrder(tags.value, taggedItem.tagIds);
  }

  async function addTagToItem(path: string, tagId: string, isFile = false) {
    const existingItem = userStats.value.taggedItems.find(item => item.path === path);

    if (existingItem) {
      if (!existingItem.tagIds.includes(tagId)) {
        existingItem.tagIds.push(tagId);
      }
    }
    else {
      const newTaggedItem: TaggedItem = {
        path,
        tagIds: [tagId],
        addedAt: Date.now(),
        isFile,
      };
      userStats.value.taggedItems.push(newTaggedItem);
    }

    await saveStats();
  }

  async function removeTagFromItem(path: string, tagId: string) {
    const existingItem = userStats.value.taggedItems.find(item => item.path === path);

    if (existingItem) {
      existingItem.tagIds = existingItem.tagIds.filter(id => id !== tagId);

      if (existingItem.tagIds.length === 0) {
        const itemIndex = userStats.value.taggedItems.findIndex(item => item.path === path);
        userStats.value.taggedItems.splice(itemIndex, 1);
      }

      await saveStats();
    }
  }

  async function removeTagFromAllItems(tagId: string) {
    let didChange = false;

    for (const item of userStats.value.taggedItems) {
      const nextTagIds = item.tagIds.filter(id => id !== tagId);

      if (nextTagIds.length !== item.tagIds.length) {
        item.tagIds = nextTagIds;
        didChange = true;
      }
    }

    if (!didChange) {
      return;
    }

    userStats.value.taggedItems = userStats.value.taggedItems.filter(
      item => item.tagIds.length > 0,
    );
    await saveStats();
  }

  async function removeTaggedItem(path: string) {
    const itemIndex = userStats.value.taggedItems.findIndex(item => item.path === path);

    if (itemIndex === -1) {
      return;
    }

    userStats.value.taggedItems.splice(itemIndex, 1);
    await saveStats();
  }

  async function createTag(name: string, color: string): Promise<ItemTag> {
    const newTag: ItemTag = {
      id: `tag-${Date.now()}`,
      name,
      color,
    };

    userStats.value.tags.push(newTag);
    await saveStats();
    return newTag;
  }

  async function deleteTag(tagId: string) {
    const tagIndex = userStats.value.tags.findIndex(tag => tag.id === tagId);

    if (tagIndex !== -1) {
      userStats.value.tags.splice(tagIndex, 1);

      for (const item of userStats.value.taggedItems) {
        item.tagIds = item.tagIds.filter(id => id !== tagId);
      }

      userStats.value.taggedItems = userStats.value.taggedItems.filter(
        item => item.tagIds.length > 0,
      );

      await saveStats();
    }
  }

  async function renameTag(tagId: string, name: string) {
    const trimmed = name.trim();

    if (!trimmed) {
      return;
    }

    const tagIndex = userStats.value.tags.findIndex(tag => tag.id === tagId);

    if (tagIndex === -1) {
      return;
    }

    const hasConflict = tags.value.some(
      (tag, index) =>
        index !== tagIndex && tag.name.toLowerCase() === trimmed.toLowerCase(),
    );

    if (hasConflict) {
      return;
    }

    userStats.value.tags[tagIndex].name = trimmed;
    await saveStats();
  }

  async function replaceListIfMembershipMatches<T>(
    currentItems: T[],
    nextItems: T[],
    getKey: (item: T) => string,
    assign: (items: T[]) => void,
    favoritesChanged = false,
  ) {
    if (!haveSameKeys(currentItems, nextItems, getKey)) {
      return;
    }

    if (haveSameKeyOrder(currentItems, nextItems, getKey)) {
      return;
    }

    assign(nextItems);
    await saveStats({ favoritesChanged });
  }

  async function setFavorites(nextFavorites: FavoriteItem[]) {
    await replaceListIfMembershipMatches(
      userStats.value.favorites,
      nextFavorites,
      item => item.path,
      (items) => {
        userStats.value.favorites = items;
      },
      true,
    );
  }

  async function setTaggedItems(nextTaggedItems: TaggedItem[]) {
    await replaceListIfMembershipMatches(
      userStats.value.taggedItems,
      nextTaggedItems,
      item => item.path,
      (items) => {
        userStats.value.taggedItems = items;
      },
    );
  }

  async function setTags(nextTags: ItemTag[]) {
    const storedTagsById = new Map(userStats.value.tags.map(tag => [tag.id, tag]));

    await replaceListIfMembershipMatches(
      userStats.value.tags,
      nextTags.map(tag => storedTagsById.get(tag.id) ?? tag),
      tag => tag.id,
      (items) => {
        userStats.value.tags = items;
      },
    );
  }

  async function updateTagColor(tagId: string, color: string) {
    const tag = userStats.value.tags.find(tagItem => tagItem.id === tagId);

    if (!tag) {
      return;
    }

    tag.color = color;
    await saveStats();
  }

  async function recordItemOpen(path: string, isFile: boolean) {
    const existingHistoryIndex = userStats.value.history.findIndex(item => item.path === path);

    if (existingHistoryIndex !== -1) {
      userStats.value.history.splice(existingHistoryIndex, 1);
    }

    const historyItem: HistoryItem = {
      path,
      openedAt: Date.now(),
      isFile,
    };

    userStats.value.history.unshift(historyItem);

    const existingFrequent = userStats.value.frequentItems.find(item => item.path === path);

    if (existingFrequent) {
      existingFrequent.openCount++;
      existingFrequent.lastOpenedAt = Date.now();
    }
    else {
      const newFrequent: FrequentItem = {
        path,
        openCount: 1,
        lastOpenedAt: Date.now(),
        isFile,
      };
      userStats.value.frequentItems.push(newFrequent);
    }

    await saveStats();
  }

  async function clearHistory() {
    userStats.value.history = [];
    await saveStats();
  }

  async function removeFromHistory(path: string, openedAt: number) {
    const historyIndex = userStats.value.history.findIndex(
      item => item.path === path && item.openedAt === openedAt,
    );

    if (historyIndex !== -1) {
      userStats.value.history.splice(historyIndex, 1);
      await saveStats();
    }
  }

  async function clearAllFavorites() {
    userStats.value.favorites = [];
    await saveStats({ favoritesChanged: true });
  }

  async function clearAllTagged() {
    userStats.value.taggedItems = [];
    await saveStats();
  }

  async function clearAllFrequent() {
    userStats.value.frequentItems = [];
    await saveStats();
  }

  async function handlePathRenamed(oldPath: string, newPath: string) {
    await remapStoredPaths(path => replacePathPrefix(path, oldPath, newPath));
  }

  async function handlePathsMoved(movedPaths: MovedPathPair[]) {
    await remapStoredPaths(createMovedPathResolver(movedPaths));
  }

  async function remapStoredPaths(resolvePath: (path: string) => string | null) {
    const { favorites, pins, taggedItems, history, frequentItems } = userStats.value;
    const results = [favorites, pins, taggedItems, history, frequentItems].map(
      items => remapItemPaths(items, resolvePath),
    );

    if (results.includes(true)) {
      await saveStats({
        favoritesChanged: results[0],
        pinsChanged: results[1],
      });
    }
  }

  function remapItemPaths(
    items: { path: string }[],
    resolvePath: (path: string) => string | null,
  ): boolean {
    const remappedItems = new Set<{ path: string }>();

    for (const item of items) {
      const updatedPath = resolvePath(item.path);

      if (updatedPath !== null) {
        item.path = updatedPath;
        remappedItems.add(item);
      }
    }

    if (remappedItems.size === 0) {
      return false;
    }

    const remappedPaths = new Set([...remappedItems].map(item => itemPathKey(item.path)));

    for (let itemIndex = items.length - 1; itemIndex >= 0; itemIndex--) {
      const item = items[itemIndex];

      if (!remappedItems.has(item) && remappedPaths.has(itemPathKey(item.path))) {
        items.splice(itemIndex, 1);
      }
    }

    return true;
  }

  function matchDeletedPaths(paths: string[]) {
    const roots = new Set(paths.map(itemPathKey));

    return (item: { path: string }) => {
      let path: string | null = item.path;

      while (path) {
        if (roots.has(itemPathKey(path))) return true;
        path = getParentPath(path);
      }

      return false;
    };
  }

  function getProtectedPaths(paths: string[]): string[] {
    if (!favorites.value.length && !pins.value.length) return [];

    const isAffected = matchDeletedPaths(paths);
    const matches = new Map<string, string>();

    for (const items of [pins.value, favorites.value]) {
      for (const item of items) {
        if (isAffected(item)) matches.set(itemPathKey(item.path), item.path);
      }
    }

    return [...matches.values()];
  }

  function getItemsUnderPaths(paths: string[]): StoredPathItems {
    const isAffected = matchDeletedPaths(paths);

    return {
      pins: userStats.value.pins.filter(isAffected),
      favorites: userStats.value.favorites.filter(isAffected),
      taggedItems: userStats.value.taggedItems.filter(isAffected),
      history: userStats.value.history.filter(isAffected),
      frequentItems: userStats.value.frequentItems.filter(isAffected),
    };
  }

  function restoreMissingItems<Item extends { path: string }>(currentItems: Item[], items: Item[]): Item[] {
    const currentPaths = new Set(currentItems.map(item => itemPathKey(item.path)));
    return [...currentItems, ...items.filter(item => !currentPaths.has(itemPathKey(item.path)))];
  }

  async function restoreItems(items: StoredPathItems) {
    const stats = userStats.value;
    const previousCount = stats.favorites.length;
    const previousPinCount = stats.pins.length;
    stats.pins = restoreMissingItems(stats.pins, items.pins);
    stats.favorites = restoreMissingItems(stats.favorites, items.favorites);
    stats.taggedItems = restoreMissingItems(stats.taggedItems, items.taggedItems);
    stats.history = restoreMissingItems(stats.history, items.history);
    stats.frequentItems = restoreMissingItems(stats.frequentItems, items.frequentItems);
    await saveStats({
      favoritesChanged: stats.favorites.length !== previousCount,
      pinsChanged: stats.pins.length !== previousPinCount,
    });
  }

  async function handlePathsDeleted(paths: string[]) {
    const isAffected = matchDeletedPaths(paths);
    const stats = userStats.value;

    function keep(item: { path: string }) {
      return !isAffected(item);
    }

    const favorites = stats.favorites.filter(keep);
    const pins = stats.pins.filter(keep);
    const taggedItems = stats.taggedItems.filter(keep);
    const history = stats.history.filter(keep);
    const frequentItems = stats.frequentItems.filter(keep);
    const favoritesChanged = favorites.length !== stats.favorites.length;
    const pinsChanged = pins.length !== stats.pins.length;

    if (favoritesChanged || pinsChanged || taggedItems.length !== stats.taggedItems.length
      || history.length !== stats.history.length || frequentItems.length !== stats.frequentItems.length) {
      if (favoritesChanged) stats.favorites = favorites;
      if (pinsChanged) stats.pins = pins;
      stats.taggedItems = taggedItems;
      stats.history = history;
      stats.frequentItems = frequentItems;
      await saveStats({
        favoritesChanged,
        pinsChanged,
      });
    }
  }

  async function removeNonExistentPaths() {
    const allPaths = new Set<string>();

    for (const item of userStats.value.pins) allPaths.add(item.path);
    for (const item of userStats.value.favorites) allPaths.add(item.path);
    for (const item of userStats.value.taggedItems) allPaths.add(item.path);
    for (const item of userStats.value.history) allPaths.add(item.path);
    for (const item of userStats.value.frequentItems) allPaths.add(item.path);

    if (allPaths.size === 0) return;

    const nonExistentPaths = new Set<string>();
    let resolvedCheckCount = 0;
    const pathsToCheck = Array.from(allPaths).filter(path => !isVirtualLocationPath(path));

    if (pathsToCheck.length === 0) return;

    for (let startIndex = 0; startIndex < pathsToCheck.length; startIndex += PATH_EXISTS_BATCH_SIZE) {
      const batchPaths = pathsToCheck.slice(startIndex, startIndex + PATH_EXISTS_BATCH_SIZE);
      const batchResults = await Promise.all(batchPaths.map(async (path) => {
        try {
          const exists = await invoke<boolean | null>('path_exists_with_timeout', {
            path,
          });
          return {
            path,
            exists,
          };
        }
        catch {
          return {
            path,
            exists: null,
          };
        }
      }));

      for (const batchResult of batchResults) {
        if (batchResult.exists === false) {
          nonExistentPaths.add(batchResult.path);
        }

        if (batchResult.exists !== null) {
          resolvedCheckCount++;
        }
      }
    }

    if (nonExistentPaths.size === 0) return;

    if (resolvedCheckCount === 0 || nonExistentPaths.size === allPaths.size) {
      return;
    }

    const previousCount = favorites.value.length;
    const previousPinCount = pins.value.length;
    userStats.value.pins = pins.value.filter(item => !nonExistentPaths.has(item.path));
    userStats.value.favorites = userStats.value.favorites.filter(
      item => !nonExistentPaths.has(item.path),
    );

    userStats.value.taggedItems = userStats.value.taggedItems.filter(
      item => !nonExistentPaths.has(item.path),
    );

    userStats.value.history = userStats.value.history.filter(
      item => !nonExistentPaths.has(item.path),
    );

    userStats.value.frequentItems = userStats.value.frequentItems.filter(
      item => !nonExistentPaths.has(item.path),
    );

    await saveStats({
      favoritesChanged: favorites.value.length !== previousCount,
      pinsChanged: pins.value.length !== previousPinCount,
    });
  }

  async function init(bootstrapFile?: StartupStorageFileBootstrap) {
    const resolvedBootstrapFile = bootstrapFile ?? await getStartupStorageFile('userStats');
    await initStorage();
    const loadedFromBootstrap = await loadStatsFromBootstrap(resolvedBootstrapFile);

    if (!loadedFromBootstrap) {
      await loadStats();
    }

    await reconcileMissingTagDefinitions();

    if (userStatsStorage.value && !listeningForSavedItems) {
      for (const key of ['favorites', 'pins']) {
        await userStatsStorage.value.onKeyChange(key, (value) => {
          applyStatsRecord({ [key]: value });
        });
      }

      listeningForSavedItems = true;
    }
  }

  async function runDeferredMaintenance() {
    if (!deferredMaintenancePromise) {
      deferredMaintenancePromise = removeNonExistentPaths().finally(() => {
        deferredMaintenancePromise = null;
      });
    }

    await deferredMaintenancePromise;
  }

  return {
    userStats,
    favorites,
    tags,
    taggedItems,
    history,
    frequentItems,
    sortedHistory,
    sortedFrequentItems,
    init,
    runDeferredMaintenance,
    isFavorite,
    getFolderPinMatcher,
    isPinned,
    togglePins,
    addToFavorites,
    removeFromFavorites,
    toggleFavorite,
    getItemTags,
    addTagToItem,
    removeTagFromItem,
    removeTagFromAllItems,
    removeTaggedItem,
    createTag,
    deleteTag,
    renameTag,
    setFavorites,
    setTaggedItems,
    setTags,
    updateTagColor,
    recordItemOpen,
    clearHistory,
    removeFromHistory,
    clearAllFavorites,
    clearAllTagged,
    clearAllFrequent,
    handlePathRenamed,
    handlePathsMoved,
    getProtectedPaths,
    getItemsUnderPaths,
    restoreItems,
    handlePathsDeleted,
  };
});
