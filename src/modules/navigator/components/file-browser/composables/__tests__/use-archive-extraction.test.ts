// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { createPinia, setActivePinia } from 'pinia';
import { ref } from 'vue';

const { invokeMock, openDialogMock, startJobMock, toastMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  openDialogMock: vi.fn(),
  startJobMock: vi.fn(),
  toastMock: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke: invokeMock }));
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: openDialogMock }));
vi.mock('vue-i18n', () => ({ useI18n: () => ({ t: (key: string) => key }) }));
vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));
vi.mock('@/components/ui/toaster', () => ({
  toast: { custom: toastMock },
  ToastStatic: {},
}));
vi.mock('@/stores/runtime/archive-jobs', () => ({ useArchiveJobsStore: () => ({ startJob: startJobMock }) }));

import { useArchivePasswordStore } from '@/stores/runtime/archive-password';
import { useArchiveExtraction } from '../use-archive-extraction';
import type { FileBrowserContext } from '../use-file-browser-context';

const archive = {
  path: '/files/photos.tar.gz',
  name: 'photos.tar.gz',
};

function createContext(overrides: Partial<FileBrowserContext> = {}) {
  return {
    currentPath: ref('/files'),
    refresh: vi.fn(),
    requestFocusEntryAfterRefresh: vi.fn(),
    requestArchiveEncoding: vi.fn(),
    requestConflictResolution: vi.fn().mockResolvedValue(undefined),
    ...overrides,
  } as unknown as FileBrowserContext;
}

describe('useArchiveExtraction', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.clearAllMocks();
    invokeMock.mockReset();
  });

  it('starts right away when nothing has to be asked', async () => {
    invokeMock.mockResolvedValue({
      encrypted: false,
      encodingUndetermined: false,
    });
    await useArchiveExtraction(createContext()).extractToNamedFolder(archive);
    expect(startJobMock.mock.calls[0][0]).toMatchObject({
      kind: 'extractToNamedFolder',
      archivePath: archive.path,
    });
  });

  it('asks for the password first, then for the encoding', async () => {
    invokeMock
      .mockResolvedValueOnce({
        encrypted: true,
        encodingUndetermined: false,
      })
      .mockResolvedValueOnce(undefined)
      .mockResolvedValueOnce({
        encrypted: false,
        encodingUndetermined: true,
        detectedEncoding: 'cp866',
      });
    const context = createContext({ requestArchiveEncoding: vi.fn().mockResolvedValue({ encoding: 'cp866' }) });
    const passwordStore = useArchivePasswordStore();
    const extracting = useArchiveExtraction(context).extractHere(archive, '/files');

    await vi.waitFor(() => expect(passwordStore.archivePath).toBe(archive.path));
    await passwordStore.submit('secret');
    await extracting;

    expect(context.requestArchiveEncoding).toHaveBeenCalledWith('cp866');
    expect(startJobMock.mock.calls[0][0]).toMatchObject({
      kind: 'extractHere',
      destinationDir: '/files',
      encoding: 'cp866',
    });
  });

  it('starts nothing when the password dialog is closed', async () => {
    invokeMock.mockResolvedValue({
      encrypted: true,
      encodingUndetermined: false,
    });
    const passwordStore = useArchivePasswordStore();
    const extracting = useArchiveExtraction(createContext()).extractToPicker(archive);

    await vi.waitFor(() => expect(passwordStore.archivePath).toBe(archive.path));
    passwordStore.answer(false);
    await extracting;

    expect(openDialogMock).not.toHaveBeenCalled();
    expect(startJobMock).not.toHaveBeenCalled();
  });

  it('shows why an archive can\'t be read', async () => {
    invokeMock.mockRejectedValue('__ARCHIVE_CORRUPTED__');
    await useArchiveExtraction(createContext()).extractHere(archive, '/files');
    expect(toastMock.mock.calls[0][1].componentProps.data.description).toBe('archive.errors.corrupted');
    expect(startJobMock).not.toHaveBeenCalled();
  });
});
