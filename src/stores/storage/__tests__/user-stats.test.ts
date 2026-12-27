// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { effectScope } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { useDeleteConfirm } from '@/composables/use-delete-confirm';
import { createPinia, setActivePinia } from 'pinia';
import type { StartupStorageFileBootstrap } from '@/stores/storage/utils/startup-storage-bootstrap';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { DEFAULT_USER_STATS } from '@/types/user-stats';
import type { FavoriteItem, ItemTag, TaggedItem } from '@/types/user-stats';
import { reorderMatchingItems } from '@/utils/reorder-matching-items';
import * as pathComparisonCache from '@/utils/path-comparison-volume-cache';

let pinsListener: (value: unknown) => void;
let favoritesListener: (value: unknown) => void;

const {
  lazyStoreSaveMock,
  lazyStoreSetMock,
  storedValues,
} = vi.hoisted(() => ({
  lazyStoreSaveMock: vi.fn(),
  lazyStoreSetMock: vi.fn(),
  storedValues: new Map<string, unknown>(),
}));

vi.mock('@tauri-apps/plugin-store', () => ({
  LazyStore: class {
    async onKeyChange(key: string, callback: (value: unknown) => void) {
      if (key === 'favorites') favoritesListener = callback;
      if (key === 'pins') pinsListener = callback;
      return vi.fn();
    }

    async save(): Promise<void> {
      await lazyStoreSaveMock();
    }

    async set(key: string, value: unknown): Promise<void> {
      storedValues.set(key, value);
      await lazyStoreSetMock(key, value);
    }

    async get(key: string) {
      return storedValues.get(key);
    }

    async entries(): Promise<[string, unknown][]> {
      return Array.from(storedValues.entries());
    }
  },
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@/stores/storage/user-paths', () => ({
  useUserPathsStore: () => ({
    customPaths: {
      appUserDataStatsPath: '/tmp/user-data/user-stats.json',
    },
  }),
}));

vi.mock('@/localization', () => ({
  i18n: {
    global: {
      t: (key: string) => key,
    },
  },
}));

function createFavorite(path: string): FavoriteItem {
  return {
    path,
    addedAt: 1,
  };
}

function createTag(id: string, name: string): ItemTag {
  return {
    id,
    name,
    color: '#000000',
  };
}

function createTaggedItem(path: string, tagIds: string[]): TaggedItem {
  return {
    path,
    tagIds,
    addedAt: 1,
    isFile: false,
  };
}

function createStatsBootstrap(data: Record<string, unknown>): StartupStorageFileBootstrap {
  return {
    path: '/tmp/user-data/user-stats.json',
    status: 'ready',
    data,
    schemaVersion: 1,
    error: null,
    recovery: null,
  };
}

describe('user stats reorder setters', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    storedValues.clear();
    lazyStoreSaveMock.mockReset();
    lazyStoreSetMock.mockReset();
  });

  it('keeps folder pins and favorite actions in sync after a case change or removal', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      favorites: [null, {}, createFavorite('C:/Items/File.txt')],
    }));

    expect(store.getFolderPinMatcher('C:/Other', true)).toBeUndefined();
    expect(store.getFolderPinMatcher('C:/items/', true)?.('C:/items/file.txt')).toBe(true);
    await store.addToFavorites('C:/items/file.txt');
    expect(store.favorites).toHaveLength(1);
    await store.removeFromFavorites('C:/items/file.txt');
    expect(store.getFolderPinMatcher('C:/Items', true)).toBeUndefined();
    expect(store.favorites).toEqual([]);
  });

  it('does not pin a different WSL file that varies only in case', async () => {
    vi.spyOn(pathComparisonCache, 'shouldFoldPathCaseForComparison').mockReturnValue(true);
    const store = useUserStatsStore();
    const parent = '//wsl.localhost/Ubuntu/home';
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      favorites: [createFavorite(parent + '/Readme')],
    }));

    const matches = store.getFolderPinMatcher(parent, true);
    expect(matches?.(parent + '/Readme')).toBe(true);
    expect(matches?.(parent + '/README')).toBe(false);
  });

  it('keeps new tags and both histories when an older picker saves before a change event', async () => {
    const main = useUserStatsStore();
    const picker = useUserStatsStore(createPinia());
    await main.init(createStatsBootstrap({ ...structuredClone(DEFAULT_USER_STATS) }));
    await picker.init(createStatsBootstrap({ ...structuredClone(DEFAULT_USER_STATS) }));
    await main.addTagToItem('/report', 'tag-work', true);
    await main.recordItemOpen('/main', false);
    await picker.recordItemOpen('/picker', false);
    await main.recordItemOpen('/picker', false);

    expect(storedValues.get('taggedItems')).toMatchObject([{
      path: '/report',
      tagIds: ['tag-work'],
    }]);
    expect(main.history.map(item => item.path)).toEqual(['/picker', '/main']);
    expect(main.frequentItems.find(item => item.path === '/picker')?.openCount).toBe(2);
  });

  it('merges concurrent assignments from stale windows and keeps them when reordering', async () => {
    const main = useUserStatsStore();
    const picker = useUserStatsStore(createPinia());

    for (const store of [main, picker]) {
      await store.init(createStatsBootstrap({ ...structuredClone(DEFAULT_USER_STATS) }));
    }

    await Promise.all([
      main.addTagToItem('/a', 'tag-work'),
      picker.addTagToItem('/b', 'tag-work'),
    ]);
    const previous = structuredClone([createTaggedItem('/b', ['tag-work']), createTaggedItem('/a', ['tag-work'])]);
    await main.addTagToItem('/b', 'tag-important');
    await picker.setTaggedItems(previous);
    expect(storedValues.get('taggedItems')).toMatchObject([
      {
        path: '/b',
        tagIds: ['tag-work', 'tag-important'],
      },
      {
        path: '/a',
        tagIds: ['tag-work'],
      },
    ]);
  });

  it('batches mixed tag selections, retaining unrelated tags and skipping duplicate edits', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...structuredClone(DEFAULT_USER_STATS),
      taggedItems: [createTaggedItem('/a', ['tag-important'])],
    }));

    const selected = [{ path: '/a' }, { path: '/b' }, { path: '/b' }];
    await store.setItemTag(selected, 'tag-work', true);
    await store.setItemTag(selected, 'tag-work', true);
    expect(lazyStoreSaveMock).toHaveBeenCalledTimes(1);
    expect(store.taggedItems.map(item => item.tagIds)).toEqual([['tag-important', 'tag-work'], ['tag-work']]);

    await store.setItemTag(selected, 'tag-work', false);
    expect(store.taggedItems).toMatchObject([{
      path: '/a',
      tagIds: ['tag-important'],
    }]);
  });

  it('does not overwrite a newer favorite when another window records history before the change event', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({ ...DEFAULT_USER_STATS }));
    const saved = [createFavorite('/items/photo.jpg')];
    storedValues.set('favorites', saved);

    await store.recordItemOpen('/items', false);
    expect(storedValues.get('favorites')).toEqual(saved);
    favoritesListener(saved);
    expect(store.getFolderPinMatcher('/items', true)?.('/items/photo.jpg')).toBe(true);
    await store.removeFromFavorites('/items/photo.jpg');
    expect(storedValues.get('favorites')).toEqual([]);
  });

  it('pins only missing items in a mixed selection and keeps favorites independent', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      favorites: [createFavorite('C:/docs/a')],
      pins: [null, {}, { path: 'C:/docs/b' }],
    }));

    expect(store.getFolderPinMatcher('C:/docs', false)?.('C:/docs/a')).toBe(false);
    expect(store.getFolderPinMatcher('C:/docs', true)?.('C:/docs/a')).toBe(true);
    await store.togglePins(['C:/docs/a', 'C:/docs/b', 'C:/docs/a']);
    expect(storedValues.get('pins')).toEqual([{ path: 'C:/docs/b' }, { path: 'C:/docs/a' }]);
    expect(store.isFavorite('C:/docs/b')).toBe(false);
    expect(store.getFolderPinMatcher('C:/other', true)).toBeUndefined();

    await store.togglePins(['C:/docs/a', 'C:/docs/b']);
    expect(store.getFolderPinMatcher('C:/docs', false)).toBeUndefined();
    expect(store.isFavorite('C:/docs/a')).toBe(true);
    expect(storedValues.get('pins')).toEqual([]);
  });

  it('keeps pins from another window through history writes, move, rename and trash undo', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({ ...DEFAULT_USER_STATS }));
    const saved = [{ path: '/folder/child' }];
    storedValues.set('pins', saved);
    await store.recordItemOpen('/folder', false);
    expect(storedValues.get('pins')).toEqual(saved);
    pinsListener(saved);
    expect(store.isPinned('/folder/child')).toBe(true);
    await store.handlePathsMoved([{
      from: '/folder/child',
      to: '/folder/new',
    }]);
    await store.handlePathsMoved([{
      from: '/folder',
      to: '/moved',
    }]);
    expect(storedValues.get('pins')).toEqual([{ path: '/moved/new' }]);
    const snapshot = store.getItemsUnderPaths(['/moved']);
    await store.handlePathsDeleted(['/moved']);
    expect(storedValues.get('pins')).toEqual([]);
    await store.restoreItems(snapshot, ['/moved']);
    expect(store.isPinned('/moved/new')).toBe(true);
    expect(store.isPinned('/folder/child')).toBe(false);
  });

  it('saves favorites in the UI order', async () => {
    const favorites = [
      createFavorite('/a'),
      createFavorite('/b'),
      createFavorite('/c'),
    ];
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      favorites,
    }));
    lazyStoreSetMock.mockClear();
    lazyStoreSaveMock.mockClear();

    const nextFavorites = [favorites[2], favorites[0], favorites[1]];
    await store.setFavorites(nextFavorites);

    expect(store.favorites.map(item => item.path)).toEqual(['/c', '/a', '/b']);
    expect(lazyStoreSetMock).toHaveBeenCalledWith('favorites', nextFavorites);
    expect(lazyStoreSaveMock).toHaveBeenCalled();
  });

  it('does not save favorites when membership changes or order is unchanged', async () => {
    const favorites = [createFavorite('/a'), createFavorite('/b')];
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      favorites,
    }));
    lazyStoreSetMock.mockClear();
    lazyStoreSaveMock.mockClear();

    await store.setFavorites([createFavorite('/a'), createFavorite('/other')]);
    await store.setFavorites(favorites);

    expect(store.favorites.map(item => item.path)).toEqual(['/a', '/b']);
    expect(lazyStoreSetMock).not.toHaveBeenCalled();
  });

  it('saves tagged items in the merged UI order', async () => {
    const tags = [
      createTag('tag-work', 'Work'),
      createTag('tag-personal', 'Personal'),
    ];
    const taggedItems = [
      createTaggedItem('/work-1', ['tag-work']),
      createTaggedItem('/personal-1', ['tag-personal']),
      createTaggedItem('/work-2', ['tag-work']),
    ];
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      tags,
      taggedItems,
    }));
    lazyStoreSetMock.mockClear();
    lazyStoreSaveMock.mockClear();

    const nextTaggedItems = [taggedItems[2], taggedItems[1], taggedItems[0]];
    await store.setTaggedItems(nextTaggedItems);

    expect(store.taggedItems.map(item => item.path)).toEqual([
      '/work-2',
      '/personal-1',
      '/work-1',
    ]);
    expect(lazyStoreSetMock).toHaveBeenCalledWith('taggedItems', nextTaggedItems);
  });

  it('persists a tag-group item reorder as a subset merge', async () => {
    const tags = [
      createTag('tag-work', 'Work'),
      createTag('tag-personal', 'Personal'),
    ];
    const taggedItems = [
      createTaggedItem('/work-1', ['tag-work']),
      createTaggedItem('/personal-1', ['tag-personal']),
      createTaggedItem('/work-2', ['tag-work']),
    ];
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      tags,
      taggedItems,
    }));
    lazyStoreSetMock.mockClear();
    lazyStoreSaveMock.mockClear();

    const workItems = [taggedItems[2], taggedItems[0]];
    const nextTaggedItems = reorderMatchingItems(
      store.taggedItems,
      workItems,
      item => item.path,
    );
    await store.setTaggedItems(nextTaggedItems);

    expect(store.taggedItems.map(item => item.path)).toEqual([
      '/work-2',
      '/personal-1',
      '/work-1',
    ]);
    expect(lazyStoreSetMock).toHaveBeenCalledWith('taggedItems', nextTaggedItems);
  });

  it('saves tags in the UI order', async () => {
    const tags = [
      createTag('tag-work', 'Work'),
      createTag('tag-personal', 'Personal'),
      createTag('tag-archive', 'Archive'),
    ];
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      tags,
    }));
    lazyStoreSetMock.mockClear();
    lazyStoreSaveMock.mockClear();

    const nextTags = [tags[2], tags[0], tags[1]];
    await store.setTags(nextTags);

    expect(store.tags.map(tag => tag.id)).toEqual([
      'tag-archive',
      'tag-work',
      'tag-personal',
    ]);
    expect(lazyStoreSetMock).toHaveBeenCalledWith('tags', nextTags);
    expect(lazyStoreSaveMock).toHaveBeenCalled();
  });

  it('does not save tags when membership changes or order is unchanged', async () => {
    const tags = [
      createTag('tag-work', 'Work'),
      createTag('tag-personal', 'Personal'),
    ];
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      tags,
    }));
    lazyStoreSetMock.mockClear();
    lazyStoreSaveMock.mockClear();

    await store.setTags([createTag('tag-work', 'Work'), createTag('tag-other', 'Other')]);
    await store.setTags(tags);

    expect(store.tags.map(tag => tag.id)).toEqual(['tag-work', 'tag-personal']);
    expect(lazyStoreSetMock).not.toHaveBeenCalled();
  });
});

describe('user stats tagged item removal', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    storedValues.clear();
    lazyStoreSaveMock.mockReset();
    lazyStoreSetMock.mockReset();
  });

  it('removes a tag from every item and drops emptied rows', async () => {
    const tags = [
      createTag('tag-work', 'Work'),
      createTag('tag-personal', 'Personal'),
    ];
    const taggedItems = [
      createTaggedItem('/work-1', ['tag-work']),
      createTaggedItem('/both', ['tag-work', 'tag-personal']),
      createTaggedItem('/personal-1', ['tag-personal']),
    ];
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      tags,
      taggedItems,
    }));
    lazyStoreSetMock.mockClear();

    await store.removeTagFromAllItems('tag-work');

    expect(store.taggedItems.map(item => ({
      path: item.path,
      tagIds: item.tagIds,
    }))).toEqual([
      {
        path: '/both',
        tagIds: ['tag-personal'],
      },
      {
        path: '/personal-1',
        tagIds: ['tag-personal'],
      },
    ]);
    expect(lazyStoreSetMock).toHaveBeenCalledWith('taggedItems', store.taggedItems);
  });

  it('removes a tagged item by path', async () => {
    const taggedItems = [
      createTaggedItem('/work-1', ['tag-work']),
      createTaggedItem('/personal-1', ['tag-personal']),
    ];
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      taggedItems,
    }));
    lazyStoreSetMock.mockClear();

    await store.removeTaggedItem('/work-1');

    expect(store.taggedItems.map(item => item.path)).toEqual(['/personal-1']);
    expect(lazyStoreSetMock).toHaveBeenCalledWith('taggedItems', store.taggedItems);
  });
});

describe('deleting pinned items and favorites', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    storedValues.clear();
    vi.mocked(invoke).mockResolvedValue([]);
  });

  it('cancels the whole selection when a folder contains a protected descendant', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      pins: [{ path: 'C:/docs/sub/a' }],
      favorites: [createFavorite('C:/docs/sub/a'), createFavorite('C:/docs/b')],
    }));
    const scope = effectScope();
    const dialog = scope.run(() => useDeleteConfirm())!;
    const result = dialog.planDeletion([{ path: 'C:/DOCS/' }, { path: 'C:/other' }], true);
    expect(dialog.pendingPaths.value).toEqual(['C:/docs/sub/a', 'C:/docs/b']);
    expect(await dialog.planDeletion([{ path: 'C:/other' }], true)).toBeNull();
    dialog.handleOpenChange(false);
    expect(await result).toBeNull();

    expect(await dialog.planDeletion([{ path: 'C:/docs-old' }], true)).toEqual([{
      paths: ['C:/docs-old'],
      useTrash: true,
    }]);
    scope.stop();
  });

  it('still requires permanent confirmation after approving deletion of a favorite', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({ favorites: [createFavorite('/docs/favorite')] }));
    const scope = effectScope();
    const dialog = scope.run(() => useDeleteConfirm())!;
    const entries = [{ path: '/docs/favorite' }];
    const result = dialog.planDeletion(entries, false);
    expect(dialog.isProtected.value).toBe(true);
    entries[0].path = '/other';
    dialog.handleConfirm();
    await vi.waitFor(() => expect(dialog.isProtected.value).toBe(false));
    expect(dialog.pendingPaths.value).toEqual(['/docs/favorite']);
    dialog.handleOpenChange(false);
    expect(await result).toBeNull();
    scope.stop();
  });

  it('says that trash is unavailable only when the user asked for trash', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({}));
    vi.mocked(invoke).mockResolvedValue(['E:/file.txt']);
    const scope = effectScope();
    const dialog = scope.run(() => useDeleteConfirm())!;

    for (const useTrash of [true, false]) {
      const result = dialog.planDeletion([{ path: 'E:/file.txt' }], useTrash);
      await vi.waitFor(() => expect(dialog.isOpen.value).toBe(true));
      expect(dialog.isTrashUnavailable.value).toBe(useTrash);
      dialog.handleOpenChange(false);
      expect(await result).toBeNull();
    }

    scope.stop();
  });

  it('keeps a delete that needs no confirmation when the page closes during the trash check', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({}));
    let finishCheck!: (unavailablePaths: string[]) => void;
    vi.mocked(invoke).mockReturnValue(new Promise((resolve) => {
      finishCheck = resolve;
    }));
    const scope = effectScope();
    const dialog = scope.run(() => useDeleteConfirm())!;
    const result = dialog.planDeletion([{ path: 'C:/large' }, { path: 'E:/file.txt' }], true);

    scope.stop();
    finishCheck(['E:/file.txt']);

    expect(await result).toEqual([{
      paths: ['C:/large'],
      useTrash: true,
    }]);
  });

  it('trashes the original selection only after confirmation and cancels on unmount', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({ pins: [{ path: '/pinned' }] }));
    const scope = effectScope();
    const dialog = scope.run(() => useDeleteConfirm())!;
    const entries = [{ path: '/pinned' }, { path: '/other' }];
    const result = dialog.planDeletion(entries, true);
    expect(dialog.isOpen.value).toBe(true);
    dialog.handleConfirm();
    expect(await result).toEqual([{
      paths: ['/pinned', '/other'],
      useTrash: true,
    }]);
    const pending = dialog.planDeletion(entries, true);
    scope.stop();
    expect(await pending).toBeNull();
  });
});

describe('user stats restored paths', () => {
  it('brings back deleted items without touching the ones added since', async () => {
    setActivePinia(createPinia());
    storedValues.clear();
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      favorites: [createFavorite('/docs/a.txt'), createFavorite('/keep.txt')],
      taggedItems: [createTaggedItem('/docs/sub/b.txt', ['tag'])],
    }));

    const storedItems = store.getItemsUnderPaths(['/docs']);
    await store.handlePathsDeleted(['/docs']);
    expect(store.favorites.map(item => item.path)).toEqual(['/keep.txt']);

    await store.restoreItems(storedItems, ['/docs']);
    await store.restoreItems(storedItems, ['/docs']);

    expect(store.favorites.map(item => item.path)).toEqual(['/keep.txt', '/docs/a.txt']);
    expect(store.taggedItems.map(item => item.path)).toEqual(['/docs/sub/b.txt']);
  });
});

describe('user stats shelf', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    storedValues.clear();
  });

  function createShelfItem(path: string, isFile = true) {
    return {
      path,
      isFile,
      addedAt: 1,
    };
  }

  it('skips unusable saved items and items that are already on the shelf', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({ shelf: [null, { path: 1 }, createShelfItem('/docs/a')] }));
    expect(store.shelf.map(item => item.path)).toEqual(['/docs/a']);

    const addedCount = await store.addToShelf([
      createShelfItem('/docs/b'),
      createShelfItem('/docs/b'),
      createShelfItem('/docs/a'),
    ]);

    expect(addedCount).toBe(1);
    expect(store.shelf.map(item => item.path)).toEqual(['/docs/b', '/docs/a']);
    expect(storedValues.get('shelf')).toEqual(store.shelf);
  });

  it('keeps items that another window has added since', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({}));
    storedValues.set('shelf', [createShelfItem('/other-window')]);
    await store.addToShelf([createShelfItem('/this-window')]);

    expect(store.shelf.map(item => item.path)).toEqual(['/this-window', '/other-window']);
  });

  it('follows moved items and brings deleted ones back when the delete is undone', async () => {
    const store = useUserStatsStore();
    const shelf = [createShelfItem('/docs/report')];
    storedValues.set('shelf', shelf);
    await store.init(createStatsBootstrap({ shelf }));

    await store.handlePathsMoved([{
      from: '/docs',
      to: '/archive',
    }]);
    expect(store.isOnShelf('/archive/report')).toBe(true);
    expect(store.isOnShelf('/docs/report')).toBe(false);

    const snapshot = store.getItemsUnderPaths(['/archive']);
    await store.handlePathsDeleted(['/archive']);
    expect(store.shelf).toEqual([]);
    await store.restoreItems(snapshot, ['/archive']);
    expect(store.isOnShelf('/archive/report')).toBe(true);
  });
});

describe('user stats moved paths', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    storedValues.clear();
  });

  it('follows moved items and drops an entry the move replaced', async () => {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      favorites: [createFavorite('/target/a.txt'), createFavorite('/source/a.txt')],
      taggedItems: [createTaggedItem('/source/folder/child.txt', ['tag'])],
    }));

    await store.handlePathsMoved([
      {
        from: '/source/a.txt',
        to: '/target/a.txt',
      },
      {
        from: '/source/folder',
        to: '/target/folder',
      },
    ]);

    expect(store.favorites.map(item => item.path)).toEqual(['/target/a.txt']);
    expect(store.taggedItems.map(item => item.path)).toEqual(['/target/folder/child.txt']);
  });
});

describe('user stats path rename', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    storedValues.clear();
    lazyStoreSaveMock.mockReset();
    lazyStoreSetMock.mockReset();
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('updates a tagged item and its children when only letter case changes', async () => {
    vi.spyOn(pathComparisonCache, 'shouldFoldPathCaseForComparison').mockReturnValue(true);
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      taggedItems: [
        createTaggedItem('C:/Notes/draft.txt', ['tag']),
        createTaggedItem('C:/Notes/folder/child.txt', ['tag']),
      ],
    }));

    await store.handlePathsMoved([{
      from: 'C:/Notes/draft.txt',
      to: 'C:/Notes/Draft.txt',
    }]);

    expect(store.taggedItems.map(item => item.path)).toEqual([
      'C:/Notes/Draft.txt',
      'C:/Notes/folder/child.txt',
    ]);

    await store.handlePathsMoved([{
      from: 'C:/Notes',
      to: 'C:/notes',
    }]);

    expect(store.taggedItems.map(item => item.path)).toEqual([
      'C:/notes/Draft.txt',
      'C:/notes/folder/child.txt',
    ]);
  });

  it('does not retarget a different stored case when folding is off', async () => {
    vi.spyOn(pathComparisonCache, 'shouldFoldPathCaseForComparison').mockReturnValue(false);
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      taggedItems: [createTaggedItem('/tmp/Draft.txt', ['tag'])],
    }));

    await store.handlePathsMoved([{
      from: '/tmp/draft.txt',
      to: '/tmp/Draft.txt',
    }]);

    expect(store.taggedItems.map(item => item.path)).toEqual(['/tmp/Draft.txt']);
  });

  it('updates an exactly matching path when folding is off', async () => {
    vi.spyOn(pathComparisonCache, 'shouldFoldPathCaseForComparison').mockReturnValue(false);
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      taggedItems: [createTaggedItem('/tmp/draft.txt', ['tag'])],
    }));

    await store.handlePathsMoved([{
      from: '/tmp/draft.txt',
      to: '/tmp/Draft.txt',
    }]);

    expect(store.taggedItems.map(item => item.path)).toEqual(['/tmp/Draft.txt']);
  });

  it('updates favorites, history, and frequent items when only letter case changes', async () => {
    vi.spyOn(pathComparisonCache, 'shouldFoldPathCaseForComparison').mockReturnValue(true);
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      favorites: [createFavorite('C:/Notes/draft.txt')],
      history: [{
        path: 'C:/Notes/folder/child.txt',
        openedAt: 1,
        isFile: true,
      }],
      frequentItems: [{
        path: 'C:/Notes',
        openCount: 2,
        lastOpenedAt: 3,
        isFile: false,
      }],
    }));

    await store.handlePathsMoved([{
      from: 'C:/Notes',
      to: 'C:/notes',
    }]);

    expect(store.favorites.map(item => item.path)).toEqual(['C:/notes/draft.txt']);
    expect(store.history.map(item => item.path)).toEqual(['C:/notes/folder/child.txt']);
    expect(store.frequentItems.map(item => item.path)).toEqual(['C:/notes']);
  });
});

describe('user stats default tag names', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    storedValues.clear();
    lazyStoreSaveMock.mockReset();
    lazyStoreSetMock.mockReset();
  });

  async function initStoreWithTags(tags: ItemTag[]) {
    const store = useUserStatsStore();
    await store.init(createStatsBootstrap({
      ...DEFAULT_USER_STATS,
      tags,
      taggedItems: [createTaggedItem('C:/notes', ['tag-work', 'tag-custom'])],
    }));
    lazyStoreSetMock.mockClear();
    lazyStoreSaveMock.mockClear();
    return store;
  }

  it('shows untouched default tags in the UI language and keeps other names as typed', async () => {
    const store = await initStoreWithTags([
      createTag('tag-important', 'Important'),
      createTag('tag-work', 'Work'),
      createTag('tag-personal', 'Family'),
      createTag('tag-custom', 'Archive'),
    ]);

    expect(store.tags.map(tag => tag.name)).toEqual([
      'tags.defaults.important',
      'tags.defaults.work',
      'Family',
      'Archive',
    ]);
    expect(store.getItemTags('C:/notes').map(tag => tag.name)).toEqual([
      'tags.defaults.work',
      'Archive',
    ]);
  });

  it('saves the stored names when tags are reordered from the displayed list', async () => {
    const store = await initStoreWithTags([
      createTag('tag-work', 'Work'),
      createTag('tag-custom', 'Clients'),
    ]);

    await store.setTags([...store.tags].reverse());

    expect(lazyStoreSetMock).toHaveBeenCalledWith('tags', [
      createTag('tag-custom', 'Clients'),
      createTag('tag-work', 'Work'),
    ]);
  });

  it('does not rename a tag to the displayed name of a default tag', async () => {
    const store = await initStoreWithTags([
      createTag('tag-work', 'Work'),
      createTag('tag-custom', 'Clients'),
    ]);

    await store.renameTag('tag-custom', 'tags.defaults.work');

    expect(store.tags.map(tag => tag.name)).toEqual(['tags.defaults.work', 'Clients']);
    expect(lazyStoreSaveMock).not.toHaveBeenCalled();
  });
});
