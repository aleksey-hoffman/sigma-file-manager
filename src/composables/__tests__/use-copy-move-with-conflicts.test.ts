// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { expect, it, vi } from 'vitest';
import { useFileDropOperation } from '@/composables/use-file-drop-operation';
import type { MovedPathPair } from '@/stores/runtime/clipboard';
import type { UndoAction } from '@/utils/operation-toast';

type JobOptions = { getUndo?: (movedPaths: MovedPathPair[]) => UndoAction | null };

const startJobMock = vi.hoisted(() => vi.fn());

vi.mock('@tauri-apps/api/core', () => ({
  invoke: async (command: string) => command === 'paths_are_directories' ? [false] : [],
}));
vi.mock('vue-i18n', () => ({ useI18n: () => ({ t: (key: string) => key }) }));
vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));
vi.mock('@/composables/record-moved-paths', () => ({ recordMovedPaths: vi.fn() }));
vi.mock('@/composables/record-renamed-path', () => ({
  recordRenamedPath: vi.fn(),
  recordStrandedRename: vi.fn(),
}));
vi.mock('@/stores/runtime/copy-move-jobs', () => ({ useCopyMoveJobsStore: () => ({ startJob: startJobMock }) }));
vi.mock('@/stores/runtime/dir-sizes', () => ({
  useDirSizesStore: () => ({
    invalidate: vi.fn(),
    refreshSizesAfterCopyMove: vi.fn(),
  }),
}));
vi.mock('@/stores/storage/workspaces', () => ({
  useWorkspacesStore: () => ({ handleDirectoryContentsChanged: vi.fn() }),
}));
vi.mock('@/stores/storage/user-settings', () => ({ useUserSettingsStore: vi.fn() }));
vi.mock('@/stores/storage/user-stats', () => ({ useUserStatsStore: vi.fn() }));

it('tells the caller of a move which items its undo brought back', async () => {
  startJobMock.mockImplementation(async (_kind: string, [path]: string[], destination: string) => ({
    success: true,
    copied_count: 1,
    moved_paths: [{
      from: path,
      to: `${destination}/a.txt`,
      version: 'id',
    }],
  }));
  const onMovedBack = vi.fn();

  await useFileDropOperation().performDrop(['C:/one/a.txt'], 'D:/target', 'move', onMovedBack);
  expect(onMovedBack).not.toHaveBeenCalled();

  const { getUndo } = startJobMock.mock.calls[0][5] as JobOptions;
  await getUndo?.([{
    from: 'C:/one/a.txt',
    to: 'D:/target/a.txt',
    version: 'id',
  }])?.();
  expect(onMovedBack).toHaveBeenCalledWith(['C:/one/a.txt']);
});
