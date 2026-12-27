// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { createRecordStep } from '@/composables/file-operation-undo';

const mocks = vi.hoisted(() => ({
  invoke: vi.fn(),
  calls: [] as string[],
  recordMovedPaths: vi.fn(),
  recordRenamedPaths: vi.fn(),
  handlePathsDeleted: vi.fn(),
  handleDirectoryContentsChanged: vi.fn(),
  restoreItems: vi.fn(),
  restoreFolderSettings: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke: mocks.invoke }));
vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));
vi.mock('@/composables/record-moved-paths', () => ({ recordMovedPaths: mocks.recordMovedPaths }));
vi.mock('@/composables/record-renamed-path', () => ({ recordRenamedPaths: mocks.recordRenamedPaths }));
vi.mock('@/stores/runtime/copy-move-jobs', () => ({
  useCopyMoveJobsStore: () => ({ ensureEventListeners: vi.fn() }),
}));
vi.mock('@/stores/runtime/status-center', () => ({
  useStatusCenterStore: () => ({
    addOperation: vi.fn(),
    updateOperation: vi.fn(),
    completeOperation: vi.fn(),
  }),
}));
vi.mock('@/stores/runtime/dir-sizes', () => ({
  useDirSizesStore: () => ({ invalidate: vi.fn() }),
}));
vi.mock('@/stores/storage/workspaces', () => ({
  useWorkspacesStore: () => ({
    handleDirectoryContentsChanged: mocks.handleDirectoryContentsChanged,
    handlePathsDeleted: vi.fn(),
  }),
}));
vi.mock('@/stores/storage/user-stats', () => ({
  useUserStatsStore: () => ({
    getItemsUnderPaths: ([path]: string[]) => `items of ${path}`,
    restoreItems: mocks.restoreItems,
    handlePathsDeleted: mocks.handlePathsDeleted,
  }),
}));
vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({
    getFolderSettingsUnderPaths: ([path]: string[]) => `settings of ${path}`,
    restoreFolderSettings: mocks.restoreFolderSettings,
    handlePathsDeleted: vi.fn(),
  }),
}));

function answer(outcome: Record<string, unknown>) {
  mocks.invoke.mockResolvedValueOnce({
    cancelled: false,
    movedPaths: [],
    removedPaths: [],
    restoredPaths: [],
    changedFolders: [],
    failures: [],
    failedCount: 0,
    reverseId: null,
    remainingId: null,
    ...outcome,
  });
}

beforeEach(() => {
  vi.clearAllMocks();
  mocks.calls.length = 0;
  mocks.recordMovedPaths.mockImplementation(async () => {
    mocks.calls.push('recorded');
  });
});

describe('createRecordStep', () => {
  it('runs the record that Rust returned for the way back', async () => {
    answer({
      movedPaths: [{
        from: '/docs/new.txt',
        to: '/docs/old.txt',
      }],
      changedFolders: ['/docs'],
      reverseId: 8,
    });
    const step = createRecordStep({ recordId: 7 }, {
      title: 'renamed',
      isRename: true,
    });

    const result = await step!.run('undo');
    expect(mocks.invoke.mock.calls[0]).toMatchObject(['undo_file_operation', { recordId: 7 }]);
    expect(mocks.recordRenamedPaths).toHaveBeenCalledWith([{
      from: '/docs/new.txt',
      to: '/docs/old.txt',
    }]);
    // A second refresh of the folder would clear the selection.
    expect(mocks.handleDirectoryContentsChanged).not.toHaveBeenCalled();
    expect(result.remaining).toBeNull();

    answer({});
    await result.reverse!.run('redo');
    expect(mocks.invoke.mock.calls[1]).toMatchObject(['undo_file_operation', { recordId: 8 }]);
  });

  it('tells the follower of a move the original paths, before saved paths change on a redo', async () => {
    const follower = {
      movedBack: vi.fn(async (paths: string[]) => {
        mocks.calls.push(`back ${paths}`);
      }),
      movedAgain: vi.fn(async (paths: string[]) => {
        mocks.calls.push(`again ${paths}`);
      }),
    };
    const there = {
      from: '/one/a.txt',
      to: '/target/a.txt',
    };
    answer({
      movedPaths: [{
        from: there.to,
        to: there.from,
      }],
      reverseId: 2,
    });
    const undone = await createRecordStep({ recordId: 1 }, {
      title: 'moved',
      follower,
    })!.run('undo');
    answer({ movedPaths: [there] });
    await undone.reverse!.run('redo');

    expect(mocks.calls).toEqual(['recorded', 'back /one/a.txt', 'again /one/a.txt', 'recorded']);
  });

  it('brings back what was stored about an item each time the item comes back', async () => {
    answer({
      restoredPaths: ['/docs/a.txt'],
      reverseId: 2,
    });
    const restored = await createRecordStep({ recordId: 1 }, {
      title: 'trashed',
      storedData: {
        items: 'first items',
        folderSettings: 'first settings',
      } as never,
    })!.run('undo');
    expect(mocks.restoreItems).toHaveBeenLastCalledWith('first items', ['/docs/a.txt']);
    expect(mocks.restoreFolderSettings).toHaveBeenLastCalledWith('first settings', ['/docs/a.txt']);

    answer({
      removedPaths: ['/docs/a.txt'],
      reverseId: 3,
    });
    const removed = await restored.reverse!.run('redo');
    expect(mocks.handlePathsDeleted).toHaveBeenCalledWith(['/docs/a.txt']);

    answer({ restoredPaths: ['/docs/a.txt'] });
    await removed.reverse!.run('undo');
    expect(mocks.restoreItems).toHaveBeenLastCalledWith('items of /docs/a.txt', ['/docs/a.txt']);
  });

  it('explains why an item was kept and passes system errors through', async () => {
    answer({
      failures: [
        {
          path: '/docs/a.txt',
          reason: 'English text',
          kind: 'changed',
        },
        {
          path: '/docs/b.txt',
          reason: 'Access is denied. (os error 5)',
          kind: null,
        },
      ],
      failedCount: 2,
    });

    const { failedItems } = await createRecordStep({ recordId: 1 }, { title: 'copied' })!.run('undo');

    expect(failedItems?.items.map(item => item.reason))
      .toEqual(['failedItems.reasons.changed', 'Access is denied. (os error 5)']);
  });
});
