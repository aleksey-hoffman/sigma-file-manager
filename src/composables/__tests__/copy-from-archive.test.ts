// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { createPinia, setActivePinia } from 'pinia';

const { invokeMock, runJobMock, startCopyMock, showToastMock, showConflictDialogMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  runJobMock: vi.fn(),
  startCopyMock: vi.fn(),
  showToastMock: vi.fn(),
  showConflictDialogMock: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke: invokeMock }));
vi.mock('vue-i18n', async importOriginal => ({
  ...await importOriginal<object>(),
  useI18n: () => ({ t: (key: string) => key }),
}));
vi.mock('@/utils/operation-toast', () => ({ showOperationToast: showToastMock }));
vi.mock('@/stores/runtime/archive-jobs', () => ({ useArchiveJobsStore: () => ({ runJob: runJobMock }) }));
vi.mock('@/stores/runtime/copy-move-jobs', () => ({ useCopyMoveJobsStore: () => ({ startJob: startCopyMock }) }));
vi.mock('@/composables/use-conflict-resolution-dialog', () => ({
  useConflictResolutionDialog: () => ({ showConflictDialog: showConflictDialogMock }),
}));

import { useCopyMoveWithConflicts } from '@/composables/use-copy-move-with-conflicts';
import { useArchivePasswordStore } from '@/stores/runtime/archive-password';
import type { DirContents } from '@/types/dir-entry';
import { rememberArchiveListing } from '@/utils/archive-paths';

const archivePath = '/files/photos.zip';
let isEncrypted = false;

describe('copying out of an archive', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.clearAllMocks();
    isEncrypted = false;
    showConflictDialogMock.mockResolvedValue(undefined);
    runJobMock.mockResolvedValue({
      success: true,
      cancelled: false,
    });
    invokeMock.mockImplementation(async (command: string, params: { paths?: string[] }) => {
      switch (command) {
        case 'check_archive':
          return { encrypted: isEncrypted };
        case 'paths_are_directories':
          return params.paths?.map(() => false);
        default:
          return [];
      }
    });
    rememberArchiveListing({
      path: archivePath,
      archive: {
        archivePath,
        innerPath: '',
        needsPassword: false,
      },
    } as unknown as DirContents);
  });

  it('extracts the items, also when they were to be moved', async () => {
    const outcome = await useCopyMoveWithConflicts()
      .performCopyMoveWithConflicts([`${archivePath}/a.png`], '/out', 'move');

    expect(outcome).toMatchObject({
      success: true,
      copiedCount: 1,
    });
    expect(runJobMock.mock.calls[0][0]).toMatchObject({
      kind: 'extractEntries',
      entryPaths: [`${archivePath}/a.png`],
      destinationDir: '/out',
    });
    expect(startCopyMock).not.toHaveBeenCalled();
  });

  it('copies files of folders in the same go', async () => {
    startCopyMock.mockResolvedValue({
      success: true,
      copied_count: 1,
    });
    const outcome = await useCopyMoveWithConflicts()
      .performCopyMoveWithConflicts([`${archivePath}/a.png`, '/files/b.txt'], '/out', 'copy');

    expect(runJobMock.mock.calls[0][0].entryPaths).toEqual([`${archivePath}/a.png`]);
    expect(startCopyMock.mock.calls[0][1]).toEqual(['/files/b.txt']);
    expect(outcome?.copiedCount).toBe(2);
  });

  it('does nothing when the password dialog or the conflict dialog is closed', async () => {
    showConflictDialogMock.mockResolvedValue(null);
    const { performCopyMoveWithConflicts } = useCopyMoveWithConflicts();
    await expect(performCopyMoveWithConflicts([`${archivePath}/a.png`], '/out', 'copy'))
      .resolves.toMatchObject({ cancelled: true });

    isEncrypted = true;
    const copying = performCopyMoveWithConflicts([`${archivePath}/a.png`], '/out', 'copy');
    await vi.waitFor(() => expect(useArchivePasswordStore().archivePath).toBe(archivePath));
    useArchivePasswordStore().answer(false);
    await expect(copying).resolves.toMatchObject({ cancelled: true });
    expect(runJobMock).not.toHaveBeenCalled();
  });

  it('refuses to copy into an archive and says why', async () => {
    await expect(useCopyMoveWithConflicts().performCopyMoveWithConflicts(['/files/b.txt'], archivePath, 'copy'))
      .resolves.toBeNull();
    expect(showToastMock).toHaveBeenCalledOnce();
    expect(startCopyMock).not.toHaveBeenCalled();
  });
});
