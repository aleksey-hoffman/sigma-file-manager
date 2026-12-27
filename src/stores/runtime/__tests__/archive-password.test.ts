// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { createPinia, setActivePinia } from 'pinia';

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke: invokeMock }));
vi.mock('@/localization', () => ({ i18n: { global: { t: (key: string) => key } } }));

import { useArchivePasswordStore } from '../archive-password';

describe('archive password store', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    invokeMock.mockReset();
  });

  it('keeps asking until the password fits', async () => {
    const store = useArchivePasswordStore();
    const unlocking = store.unlock('/a.7z');

    invokeMock.mockRejectedValueOnce('__ARCHIVE_WRONG_PASSWORD__');
    await store.submit('wrong');
    expect(store.archivePath).toBe('/a.7z');
    expect(store.error).toBe('archive.errors.wrongPassword');

    invokeMock.mockResolvedValueOnce(undefined);
    await store.submit('right');
    await expect(unlocking).resolves.toBe(true);
    expect(store.archivePath).toBeNull();
    expect(store.error).toBe('');
  });

  it('asks once when an archive is needed in two places', async () => {
    const store = useArchivePasswordStore();
    const first = store.unlock('/a.7z');
    const second = store.unlock('/a.7z');

    store.answer(false);
    await expect(Promise.all([first, second])).resolves.toEqual([false, false]);
    expect(store.archivePath).toBeNull();
  });

  it('asks for one archive after another', async () => {
    const store = useArchivePasswordStore();
    const first = store.unlock('/a.7z');
    void store.unlock('/b.7z');

    store.answer(false);
    await first;
    expect(store.archivePath).toBe('/b.7z');
  });

  it('runs a task again after unlocking', async () => {
    const store = useArchivePasswordStore();
    const task = vi.fn().mockRejectedValueOnce('__ARCHIVE_PASSWORD_REQUIRED__').mockResolvedValueOnce('done');
    const running = store.runUnlocked('/a.7z', task);

    await vi.waitFor(() => expect(store.archivePath).toBe('/a.7z'));
    invokeMock.mockResolvedValueOnce(undefined);
    await store.submit('right');
    await expect(running).resolves.toBe('done');
  });

  it('passes on other errors without asking', async () => {
    const store = useArchivePasswordStore();
    await expect(store.runUnlocked('/a.7z', () => Promise.reject('__ARCHIVE_CORRUPTED__')))
      .rejects.toBe('__ARCHIVE_CORRUPTED__');
    expect(store.archivePath).toBeNull();
  });
});
