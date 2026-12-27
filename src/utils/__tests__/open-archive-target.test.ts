// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';

const { settings, getPathsOnDiskMock } = vi.hoisted(() => ({
  settings: { navigator: { browseArchives: true } },
  getPathsOnDiskMock: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
vi.mock('@/stores/storage/user-settings', () => ({ useUserSettingsStore: () => ({ userSettings: settings }) }));
vi.mock('@/utils/archive-temp-copies', () => ({ getPathsOnDisk: getPathsOnDiskMock }));

import { resolveNavigableItemTarget } from '@/utils/resolve-navigable-item-target';

const browse = { browseArchives: true };

describe('opening an archive', () => {
  beforeEach(() => {
    settings.navigator.browseArchives = true;
    getPathsOnDiskMock.mockImplementation(async (paths: string[]) => paths);
  });

  it('shows it as a folder', async () => {
    await expect(resolveNavigableItemTarget('/a/photos.tar.gz', true, browse)).resolves.toEqual({
      targetPath: '/a/photos.tar.gz',
      opensAsFile: false,
    });
  });

  it('opens it in its program when the setting is off or the place can\'t show it', async () => {
    await expect(resolveNavigableItemTarget('/a/photos.zip', true)).resolves.toMatchObject({ opensAsFile: true });
    settings.navigator.browseArchives = false;
    await expect(resolveNavigableItemTarget('/a/photos.zip', true, browse)).resolves.toMatchObject({ opensAsFile: true });
  });

  it('leaves documents to their programs', async () => {
    await expect(resolveNavigableItemTarget('/a/letter.docx', true, browse)).resolves.toMatchObject({ opensAsFile: true });
  });

  it('opens an archive inside of an archive from its copy', async () => {
    getPathsOnDiskMock.mockResolvedValueOnce(['/tmp/copy/inner.zip']);
    await expect(resolveNavigableItemTarget('/a/outer.zip/inner.zip', true, browse)).resolves.toMatchObject({
      targetPath: '/tmp/copy/inner.zip',
      opensAsFile: false,
    });
    getPathsOnDiskMock.mockResolvedValueOnce(null);
    await expect(resolveNavigableItemTarget('/a/outer.zip/inner.zip', true, browse)).resolves.toBeNull();
  });
});
