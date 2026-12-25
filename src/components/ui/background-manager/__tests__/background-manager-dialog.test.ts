// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { flushPromises, mount } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';
import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { backgroundMedia } from '@/data/background-media';
import type { BackgroundMediaTarget } from '@/modules/home/composables/use-background-media';
import BackgroundManagerDialog from '../background-manager-dialog.vue';

const [bundledMedia, firstRemote] = backgroundMedia;
const slotStub = { template: '<div><slot /></div>' };

vi.mock('vue-i18n', async importOriginal => ({
  ...await importOriginal<typeof import('vue-i18n')>(),
  useI18n: () => ({ t: (key: string) => key }),
}));
vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(async () => []),
  convertFileSrc: (path: string) => `asset://${path}`,
}));
vi.mock('@tauri-apps/api/webview', () => ({
  getCurrentWebview: () => ({ onDragDropEvent: async () => () => {} }),
}));
vi.mock('@/stores/storage/user-settings', async () => {
  const { defineStore } = await import('pinia');
  const { ref } = await import('vue');

  return {
    useUserSettingsStore: defineStore('userSettings', () => ({ userSettings: ref({}) })),
  };
});
vi.mock('@/composables/use-delete-items', () => ({
  useDeleteItems: () => ({
    deleteConfirm: {},
    deleteItems: vi.fn(),
  }),
}));
vi.mock('@/stores/storage/workspaces', () => ({
  useWorkspacesStore: () => ({ lastModifiedDirectoryPaths: null }),
}));
vi.mock('@/composables/use-virtual-files-drag', () => ({
  useVirtualFilesDrag: () => ({
    getVirtualFileCount: () => 0,
    claimVirtualFileDrop: vi.fn(),
  }),
}));

async function openManager(selectedFileName: string) {
  const applySelection = vi.fn();
  const target: BackgroundMediaTarget = {
    id: 'test',
    getSelection: () => ({ mediaId: `builtin:${selectedFileName}` }),
    applySelection,
    selectionOptions: { defaultMediaId: bundledMedia.fileName },
  };
  const wrapper = mount(BackgroundManagerDialog, {
    props: {
      open: true,
      target,
    },
    global: {
      stubs: {
        Drawer: slotStub,
        DrawerContent: slotStub,
        DrawerHeader: slotStub,
        DrawerTitle: slotStub,
        ScrollArea: slotStub,
        DeleteConfirmDialog: true,
      },
    },
  });
  await flushPromises();

  return {
    applySelection,
    tiles: wrapper.findAll('.background-manager__item'),
    wrapper,
  };
}

describe('background manager', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    vi.spyOn(globalThis, 'fetch').mockRejectedValue(new TypeError('offline'));
  });

  afterEach(() => {
    vi.restoreAllMocks();
  });

  it('keeps the selected background visible while it can not be loaded', async () => {
    const { applySelection, tiles, wrapper } = await openManager(firstRemote.fileName);
    const selectedTile = wrapper.get('.background-manager__item--selected');

    expect(tiles).toHaveLength(2);
    expect(selectedTile.text()).toContain(firstRemote.name);
    expect(selectedTile.text()).toContain('backgroundManager.notAvailableNow');
    expect(selectedTile.find('img').exists()).toBe(false);

    await selectedTile.trigger('click');
    expect(applySelection).not.toHaveBeenCalled();
    wrapper.unmount();
  });

  it('hides backgrounds that can not be loaded and are not selected', async () => {
    const { tiles, wrapper } = await openManager(bundledMedia.fileName);

    expect(tiles.map(tile => tile.get('.background-manager__item-name').text())).toEqual([bundledMedia.name]);
    expect(wrapper.find('.background-manager__hint').exists()).toBe(true);
    wrapper.unmount();
  });
});
