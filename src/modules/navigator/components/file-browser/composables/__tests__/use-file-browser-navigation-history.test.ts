// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { mount } from '@vue/test-utils';
import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { defineComponent, reactive } from 'vue';
import type { DirContents } from '@/types/dir-entry';
import type { Tab } from '@/types/workspaces';
import { useFileBrowserNavigation } from '../use-file-browser-navigation';

const { readDirectory } = vi.hoisted(() => ({ readDirectory: vi.fn() }));

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn(async () => undefined) }));
vi.mock('@tauri-apps/api/path', () => ({ homeDir: vi.fn(async () => '/home') }));
vi.mock('@tauri-apps/api/event', () => ({ listen: async () => () => {} }));
vi.mock('@/utils/open-path-default', () => ({ openPathsDefault: vi.fn() }));
vi.mock('@/modules/home/composables/use-drives', async () => {
  const { ref } = await import('vue');
  return { sharedDrives: ref([]) };
});
vi.mock('@/utils/virtual-locations', async importOriginal => ({
  ...await importOriginal<typeof import('@/utils/virtual-locations')>(),
  resolveDirectoryContents: readDirectory,
}));
vi.mock('@/stores/storage/workspaces', () => ({
  useWorkspacesStore: () => reactive({
    lastRenamedPaths: null,
    lastMovedPaths: null,
    lastDeletedPaths: null,
    lastModifiedDirectoryPaths: null,
    pathRenameEpoch: 0,
  }),
}));
vi.mock('@/stores/storage/user-stats', () => ({
  useUserStatsStore: () => ({ recordItemOpen: vi.fn() }),
}));
vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({ userSettings: { navigator: { layout: { type: 'list' } } } }),
}));
vi.mock('@/stores/storage/user-paths', () => ({
  useUserPathsStore: () => ({ userPaths: { homeDir: '/home' } }),
}));
vi.mock('@/stores/runtime/navigator-icons', () => ({
  useNavigatorIconsStore: () => ({ prefetchForDirectoryEntries: vi.fn() }),
}));
vi.mock('@/stores/runtime/link-metadata', () => ({
  useLinkMetadataStore: () => ({
    invalidate: vi.fn(),
    primeMetadata: vi.fn(),
  }),
}));
vi.mock('@/stores/runtime/item-counts', () => ({
  useItemCountsStore: () => ({
    invalidate: vi.fn(),
    primeItemCounts: vi.fn(),
  }),
}));
vi.mock('@/stores/runtime/platform', () => ({
  usePlatformStore: () => ({ currentPlatform: 'linux' }),
}));

function createContents(path: string): DirContents {
  return {
    path,
    entries: [],
    total_count: 0,
    dir_count: 0,
    file_count: 0,
    opened_directory_times: {
      modified_time: 0,
      accessed_time: 0,
      created_time: 0,
    },
  };
}

function mountNavigation(rejectsPath?: (path: string) => boolean) {
  const tab = reactive<Tab>({
    id: 'tab',
    name: '',
    path: '/start',
    type: 'directory',
    paneWidth: 100,
    filterQuery: '',
    dirEntries: [],
    selectedDirEntries: [],
  });
  let navigation!: ReturnType<typeof useFileBrowserNavigation>;
  const wrapper = mount(defineComponent({
    setup() {
      navigation = useFileBrowserNavigation(() => tab, undefined, undefined, rejectsPath);
      return () => null;
    },
  }));

  return {
    navigation,
    wrapper,
  };
}

describe('folder history of a new tab', () => {
  beforeEach(() => {
    readDirectory.mockReset();
    readDirectory.mockImplementation(async (path: string) => createContents(path));
  });

  it('goes back to the folder the tab started in', async () => {
    const { navigation, wrapper } = mountNavigation();
    await navigation.init();
    expect(navigation.canGoBack.value).toBe(false);

    await navigation.navigateToPath('/docs');
    await navigation.goBack();
    expect(navigation.currentPath.value).toBe('/start');
    wrapper.unmount();
  });

  it('stays in the folder when the opened path is rejected', async () => {
    const { navigation, wrapper } = mountNavigation(path => path === 'sfm://recycle-bin');
    await navigation.init();

    await navigation.navigateToPath('sfm://recycle-bin');
    expect(navigation.currentPath.value).toBe('/start');
    expect(navigation.canGoBack.value).toBe(false);

    await navigation.navigateToPath('/docs');
    expect(navigation.currentPath.value).toBe('/docs');
    wrapper.unmount();
  });

  it('has no empty entry when the user leaves before the first folder has loaded', async () => {
    const finishReading = new Map<string, () => void>();
    readDirectory.mockImplementation((path: string) => new Promise((resolve) => {
      finishReading.set(path, () => resolve(createContents(path)));
    }));
    const { navigation, wrapper } = mountNavigation();
    const starting = navigation.init();
    const leaving = navigation.navigateToPath('/docs');
    await vi.waitFor(() => expect(finishReading.size).toBe(2));

    finishReading.get('/start')!();
    await starting;
    finishReading.get('/docs')!();
    await leaving;

    expect(navigation.currentPath.value).toBe('/docs');
    expect(navigation.canGoBack.value).toBe(false);
    wrapper.unmount();
  });
});
