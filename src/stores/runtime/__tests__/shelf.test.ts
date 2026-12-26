// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { createPinia, setActivePinia } from 'pinia';
import { useClipboardStore } from '@/stores/runtime/clipboard';
import { useShelfStore } from '@/stores/runtime/shelf';
import { createPathDirEntry } from '@/utils/create-path-dir-entry';

const addToShelfMock = vi.hoisted(() => vi.fn(async (items: unknown[]) => items.length));

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));
vi.mock('@/utils/operation-toast', () => ({ showOperationToast: vi.fn() }));
vi.mock('@/stores/storage/user-settings', () => ({ useUserSettingsStore: () => ({ userSettings: {} }) }));
vi.mock('@/stores/storage/user-stats', () => ({
  useUserStatsStore: () => ({ addToShelf: addToShelfMock }),
}));

describe('useShelfStore', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    addToShelfMock.mockClear();
  });

  it('does not take the temporary file of a copied image, which the next copied image replaces', async () => {
    useClipboardStore().setClipboardImage({
      width: 10,
      height: 10,
      sizeBytes: 400,
      tempPath: 'C:\\Temp\\clipboard-image.png',
    });
    const shelfStore = useShelfStore();
    const image = createPathDirEntry('C:/Temp/clipboard-image.png', true);
    const photo = createPathDirEntry('C:/Photos/photo.png', true);

    expect(shelfStore.canAdd([image])).toBe(false);
    expect(await shelfStore.addEntries([image])).toBe(0);
    expect(addToShelfMock).not.toHaveBeenCalled();
    expect(await shelfStore.addEntries([photo])).toBe(1);
  });
});
