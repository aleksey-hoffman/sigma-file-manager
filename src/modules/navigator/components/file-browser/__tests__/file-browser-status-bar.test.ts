// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { flushPromises, mount, type VueWrapper } from '@vue/test-utils';
import {
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import type { DirEntry } from '@/types/dir-entry';
import FileBrowserStatusBar from '../file-browser-status-bar.vue';

vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({ userSettings: {} }),
}));

vi.mock('@/stores/runtime/dir-sizes', () => ({
  useDirSizesStore: () => ({ getSize: () => null }),
}));

vi.mock('@/stores/runtime/media-details', () => ({
  useMediaDetailsStore: () => ({
    getDetails: () => null,
    needsDetails: () => false,
  }),
}));

vi.mock('../composables/use-file-browser-context', () => ({
  useFileBrowserContext: () => ({}),
}));

vi.mock('vue-i18n', async importOriginal => ({
  ...await importOriginal<typeof import('vue-i18n')>(),
  useI18n: () => ({
    t: (key: string) => key,
  }),
}));

function createFile(name: string): DirEntry {
  return {
    name,
    ext: 'txt',
    path: `C:/Work/${name}`,
    size: 1,
    item_count: null,
    modified_time: 0,
    accessed_time: 0,
    created_time: 0,
    mime: null,
    is_file: true,
    is_dir: false,
    is_symlink: false,
    is_hidden: false,
  };
}

describe('file browser status bar selection menus', () => {
  let wrapper: VueWrapper;

  async function select(entries: DirEntry[]) {
    await wrapper.setProps({
      selectedEntries: entries,
      selectedCount: entries.length,
    });
    await flushPromises();
  }

  function countOpenMenus() {
    return document.querySelectorAll('[data-file-selection-menu]').length;
  }

  beforeEach(async () => {
    vi.stubGlobal('ResizeObserver', class {
      observe() {}
      unobserve() {}
      disconnect() {}
    });
    wrapper = mount(FileBrowserStatusBar, {
      attachTo: document.body,
      props: {
        dirContents: null,
        filteredCount: 2,
      },
      global: {
        stubs: {
          FileBrowserActionsMenu: true,
          FileBrowserExtensionMenuItems: true,
        },
      },
    });
    await select([createFile('first.txt')]);
  });

  afterEach(() => {
    wrapper.unmount();
    document.body.replaceChildren();
    vi.unstubAllGlobals();
  });

  it.each(['common.menu', 'common.actions'])('keeps the %s menu closed after its selection is gone', async (menuTitle) => {
    await wrapper.get(`button[title="${menuTitle}"]`).trigger('click');
    await flushPromises();
    expect(countOpenMenus()).toBe(1);

    await select([]);
    await select([createFile('second.txt')]);

    expect(countOpenMenus()).toBe(0);
  });
});
