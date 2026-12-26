// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import type { DirEntry } from '@/types/dir-entry';
import { createPathDirEntry } from '@/utils/create-path-dir-entry';
import { notifyPathsMoved } from '@/composables/record-moved-paths';
import { getTransferablePaths, useShelfTransfer } from '../use-shelf-transfer';

const {
  invokeMock,
  performDropMock,
  refreshDirectoriesMock,
  shelfPaths,
} = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  performDropMock: vi.fn(),
  refreshDirectoriesMock: vi.fn(),
  shelfPaths: new Set<string>(),
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke: invokeMock }));
vi.mock('@/composables/use-file-drop-operation', () => ({
  useFileDropOperation: () => ({ performDrop: performDropMock }),
}));
vi.mock('@/composables/file-operation-undo', () => ({ refreshDirectories: refreshDirectoriesMock }));
vi.mock('@/stores/storage/user-settings', () => ({ useUserSettingsStore: vi.fn() }));
vi.mock('@/stores/storage/workspaces', () => ({ useWorkspacesStore: vi.fn() }));
vi.mock('@/stores/storage/user-stats', () => ({
  useUserStatsStore: () => ({
    isOnShelf: (path: string) => shelfPaths.has(path),
    removeFromShelf: async (paths: string[]) => paths.filter(path => shelfPaths.delete(path)).map(path => ({ path })),
    addToShelf: async (items: { path: string }[]) => {
      for (const item of items) shelfPaths.add(item.path);
    },
  }),
}));

function createEntries(...paths: string[]): DirEntry[] {
  return paths.map(path => createPathDirEntry(path, path.includes('.')));
}

function putOnShelf(...paths: string[]): DirEntry[] {
  for (const path of paths) shelfPaths.add(path);
  return createEntries(...paths);
}

describe('getTransferablePaths', () => {
  it('leaves out a folder that contains the destination', () => {
    const entries = createEntries('C:/work', 'C:/work/plan.txt', 'D:/photo.jpg');

    expect(getTransferablePaths(entries, 'C:/work/archive', 'copy')).toEqual(['C:/work/plan.txt', 'D:/photo.jpg']);
    expect(getTransferablePaths(entries, 'C:/work/archive', 'move')).toEqual(['C:/work/plan.txt', 'D:/photo.jpg']);
  });

  it('moves neither items that are already there nor the content of a moved folder', () => {
    const entries = createEntries('C:/target/here.txt', 'D:/work', 'D:/work/deep/plan.txt', 'D:/workshop.txt');

    expect(getTransferablePaths(entries, 'C:/target', 'move')).toEqual(['D:/work', 'D:/workshop.txt']);
    expect(getTransferablePaths(entries, 'C:/target', 'copy')).toHaveLength(4);
  });
});

describe('useShelfTransfer', () => {
  beforeEach(() => {
    shelfPaths.clear();
    invokeMock.mockReset();
    invokeMock.mockResolvedValue(true);
    performDropMock.mockReset();
    refreshDirectoriesMock.mockReset();
  });

  it('keeps copied items on the shelf', async () => {
    performDropMock.mockResolvedValue(true);
    await useShelfTransfer().transferEntries(putOnShelf('C:/a.txt'), 'D:/target', 'copy');

    expect(performDropMock).toHaveBeenCalledWith(['C:/a.txt'], 'D:/target', 'copy');
    expect([...shelfPaths]).toEqual(['C:/a.txt']);
  });

  it('takes only the moved items off the shelf when some were skipped', async () => {
    performDropMock.mockImplementation(async () => {
      await notifyPathsMoved(['C:/moved.txt']);
      return true;
    });
    await useShelfTransfer().transferEntries(putOnShelf('C:/moved.txt', 'C:/skipped.txt'), 'D:/target', 'move');

    expect([...shelfPaths]).toEqual(['C:/skipped.txt']);
    expect(refreshDirectoriesMock).toHaveBeenCalledTimes(1);
  });

  it('follows the undo and the redo of a move with the items they touched', async () => {
    performDropMock.mockImplementation(async () => {
      await notifyPathsMoved(['C:/a.txt', 'C:/b.txt']);
      return true;
    });
    await useShelfTransfer().transferEntries(putOnShelf('C:/a.txt', 'C:/b.txt'), 'D:/target', 'move');
    expect([...shelfPaths]).toEqual([]);

    const follower = performDropMock.mock.calls[0][3];
    await follower.movedBack(['C:/b.txt']);
    expect([...shelfPaths]).toEqual(['C:/b.txt']);

    await follower.movedAgain(['C:/b.txt']);
    expect([...shelfPaths]).toEqual([]);
    await follower.movedBack(['C:/b.txt']);
    expect([...shelfPaths]).toEqual(['C:/b.txt']);
  });

  it('takes a merged folder off the shelf once it is gone from its old place', async () => {
    performDropMock.mockResolvedValue(true);
    invokeMock.mockImplementation(async (_command: string, { path }: { path: string }) => path !== 'C:/merged');
    await useShelfTransfer().transferEntries(putOnShelf('C:/merged', 'C:/partly-merged'), 'D:/target', 'move');

    expect([...shelfPaths]).toEqual(['C:/partly-merged']);
  });

  it('keeps items on the shelf when their drive stops answering', async () => {
    performDropMock.mockResolvedValue(true);
    invokeMock.mockRejectedValue(new Error('timed out'));
    await useShelfTransfer().transferEntries(putOnShelf('Z:/a.txt'), 'D:/target', 'move');

    expect([...shelfPaths]).toEqual(['Z:/a.txt']);
  });

  it('stops taking items off the shelf once the move is over', async () => {
    performDropMock.mockRejectedValue(new Error('failed'));
    const entries = putOnShelf('C:/a.txt');
    await expect(useShelfTransfer().transferEntries(entries, 'D:/target', 'move')).rejects.toThrow('failed');
    await notifyPathsMoved(['C:/a.txt']);

    expect([...shelfPaths]).toEqual(['C:/a.txt']);
  });
});
