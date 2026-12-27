// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { createPinia, setActivePinia } from 'pinia';
import { mount } from '@vue/test-utils';
import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { defineComponent, reactive } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { sharedDrives } from '@/modules/home/composables/use-drives';
import type { DirContents } from '@/types/dir-entry';
import type { DriveInfo } from '@/types/drive-info';
import { useArchivePasswordStore } from '@/stores/runtime/archive-password';
import { rememberArchiveListing } from '@/utils/archive-paths';
import { useFileBrowserNavigation } from '../use-file-browser-navigation';

const READ_TIME_MS = 3000;

const mocks = vi.hoisted(() => ({
  readDirectory: vi.fn(),
  emitDirectoryChange: vi.fn<(payload: { watchedPath: string }) => void>(),
}));

const workspacesStore = reactive({
  lastRenamedPaths: null,
  lastMovedPaths: null,
  lastDeletedPaths: null as string[] | null,
  lastModifiedDirectoryPaths: null,
  pathRenameEpoch: 0,
});

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn(async () => undefined) }));
vi.mock('@tauri-apps/api/path', () => ({ homeDir: vi.fn(async () => '/home') }));
vi.mock('@tauri-apps/api/event', () => ({
  listen: async (_name: string, handler: (event: { payload: { watchedPath: string } }) => void) => {
    mocks.emitDirectoryChange.mockImplementation(payload => handler({ payload }));

    return () => {};
  },
}));
vi.mock('@/utils/open-path-default', () => ({ openPathsDefault: vi.fn() }));
vi.mock('@/modules/home/composables/use-drives', async () => {
  const { ref } = await import('vue');
  return { sharedDrives: ref([]) };
});
vi.mock('@/utils/virtual-locations', async importOriginal => ({
  ...await importOriginal<typeof import('@/utils/virtual-locations')>(),
  resolveDirectoryContents: mocks.readDirectory,
}));
vi.mock('@/stores/storage/workspaces', () => ({ useWorkspacesStore: () => workspacesStore }));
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

async function openDirectory(onSelectionClear = vi.fn()) {
  let navigation!: ReturnType<typeof useFileBrowserNavigation>;
  const wrapper = mount(defineComponent({
    setup() {
      navigation = useFileBrowserNavigation(() => undefined, undefined, onSelectionClear);
      return () => null;
    },
  }));
  mocks.readDirectory.mockImplementation(async (path: string) => createContents(path));
  await navigation.readDir('/docs');
  await vi.advanceTimersByTimeAsync(0);
  mocks.readDirectory.mockClear();
  onSelectionClear.mockClear();

  return {
    navigation,
    wrapper,
  };
}

describe('useFileBrowserNavigation', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    workspacesStore.lastDeletedPaths = null;
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('shows new contents of a folder that changes faster than it can be read', async () => {
    const { navigation, wrapper } = await openDirectory();
    let runningReads = 0;
    let mostRunningReads = 0;
    mocks.readDirectory.mockImplementation(async (path: string) => {
      runningReads += 1;
      mostRunningReads = Math.max(mostRunningReads, runningReads);
      await new Promise(resolve => setTimeout(resolve, READ_TIME_MS));
      runningReads -= 1;
      return createContents(path);
    });
    const contentsBefore = navigation.dirContents.value;

    for (let elapsed = 0; elapsed < 20_000; elapsed += 100) {
      mocks.emitDirectoryChange({ watchedPath: '/docs' });
      await vi.advanceTimersByTimeAsync(100);
    }

    expect(mostRunningReads).toBe(1);
    expect(navigation.dirContents.value).not.toBe(contentsBefore);

    const readsWhileChanging = mocks.readDirectory.mock.calls.length;
    await vi.advanceTimersByTimeAsync(20_000);
    expect(mocks.readDirectory.mock.calls.length).toBeGreaterThan(readsWhileChanging);
    expect(navigation.isRefreshing.value).toBe(false);
    wrapper.unmount();
  });

  it('refreshes once after a delete and keeps the selection', async () => {
    const onSelectionClear = vi.fn();
    const { wrapper } = await openDirectory(onSelectionClear);

    workspacesStore.lastDeletedPaths = ['/other/a.txt'];
    await vi.advanceTimersByTimeAsync(0);
    expect(mocks.readDirectory).not.toHaveBeenCalled();

    workspacesStore.lastDeletedPaths = ['/docs/a.txt', '/docs/b.txt'];
    await vi.advanceTimersByTimeAsync(0);
    expect(mocks.readDirectory).toHaveBeenCalledTimes(1);
    expect(onSelectionClear).not.toHaveBeenCalled();
    wrapper.unmount();
  });

  it('loads a folder that could not be opened once its drive is connected', async () => {
    async function connectDrives(...paths: string[]) {
      sharedDrives.value = paths.map(path => ({ path }) as DriveInfo);
      await vi.advanceTimersByTimeAsync(0);
    }

    await connectDrives('/');
    const { navigation, wrapper } = await openDirectory();
    vi.spyOn(console, 'error').mockImplementation(() => {});
    mocks.readDirectory.mockRejectedValue(new Error('Path does not exist'));
    await navigation.readDir('/media/usb/photos');
    expect(navigation.error.value).not.toBeNull();

    mocks.readDirectory.mockImplementation(async (path: string) => createContents(path));
    let isFolderOnDrive = false;
    vi.mocked(invoke).mockImplementation(async command => (
      command === 'directory_is_accessible' ? isFolderOnDrive : undefined
    ));

    await connectDrives('/', '/media/usb');
    expect(navigation.error.value).not.toBeNull();

    isFolderOnDrive = true;
    await connectDrives('/');
    await connectDrives('/', '/media/usb2');
    expect(navigation.error.value).not.toBeNull();

    await connectDrives('/', '/media/usb');
    expect(navigation.error.value).toBeNull();
    expect(navigation.dirContents.value?.path).toBe('/media/usb/photos');
    expect(navigation.history.value).toEqual(['/docs', '/media/usb/photos']);
    wrapper.unmount();
  });

  describe('in an archive', () => {
    const archivePath = '/docs/photos.zip';
    let archiveFile = {
      is_file: true,
      size: 10,
      modified_time: 1,
    };

    function createArchiveContents(path: string): DirContents {
      const contents = {
        ...createContents(path),
        archive: {
          archivePath,
          innerPath: '',
          needsPassword: false,
        },
      };
      rememberArchiveListing(contents);
      return contents;
    }

    beforeEach(() => {
      setActivePinia(createPinia());
      archiveFile = {
        ...archiveFile,
        modified_time: 1,
      };
      vi.mocked(invoke).mockImplementation(async command =>
        command === 'get_dir_entry_with_timeout' ? archiveFile : undefined);
    });

    it('watches the folder around it and reads it again only when its file changed', async () => {
      const { navigation, wrapper } = await openDirectory();
      mocks.readDirectory.mockImplementation(async (path: string) => createArchiveContents(path));
      await navigation.navigateToPath(`${archivePath}/2024`);
      await vi.advanceTimersByTimeAsync(0);
      expect(invoke).toHaveBeenCalledWith('watch_directory', { path: '/docs' });
      mocks.readDirectory.mockClear();

      mocks.emitDirectoryChange({ watchedPath: '/docs' });
      await vi.advanceTimersByTimeAsync(2000);
      expect(mocks.readDirectory).not.toHaveBeenCalled();

      archiveFile = {
        ...archiveFile,
        modified_time: 2,
      };
      mocks.emitDirectoryChange({ watchedPath: '/docs' });
      await vi.advanceTimersByTimeAsync(2000);
      expect(mocks.readDirectory).toHaveBeenCalledOnce();
      wrapper.unmount();
    });

    it('asks for the password and then opens it', async () => {
      const { navigation, wrapper } = await openDirectory();
      const passwordStore = useArchivePasswordStore();
      mocks.readDirectory.mockRejectedValueOnce('__ARCHIVE_PASSWORD_REQUIRED__');
      const opening = navigation.navigateToPath(archivePath);
      await vi.advanceTimersByTimeAsync(0);
      expect(passwordStore.archivePath).toBe(archivePath);
      expect(navigation.error.value).toBe('__ARCHIVE_PASSWORD_REQUIRED__');

      mocks.readDirectory.mockImplementation(async (path: string) => createArchiveContents(path));
      await passwordStore.submit('secret');
      await opening;
      expect(navigation.error.value).toBeNull();
      expect(navigation.currentPath.value).toBe(archivePath);
      wrapper.unmount();
    });
  });
});
