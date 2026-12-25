// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { mount } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';
import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';
import { defineComponent, nextTick, reactive } from 'vue';
import { backgroundMedia } from '@/data/background-media';
import { useBackgroundMediaStore } from '@/stores/runtime/background-media';
import { useUserPathsStore } from '@/stores/storage/user-paths';
import { useBackgroundMedia } from '../use-background-media';
import { useDisplayMedia } from '../use-display-media';

const { invokeMock } = vi.hoisted(() => ({ invokeMock: vi.fn() }));
const [defaultMedia, firstRemote, secondRemote] = backgroundMedia;
const userSettings = reactive({
  homeBannerMediaId: '',
  homeBannerIndex: 0,
  homeBannerPositions: {},
});

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
  convertFileSrc: (path: string) => `asset://${path}`,
}));
vi.mock('@tauri-apps/plugin-dialog', () => ({ open: vi.fn() }));
vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({
    userSettings,
    set: async (key: string, value: unknown) => {
      Object.assign(userSettings, { [key]: value });
    },
  }),
}));
vi.mock('pinia', async importOriginal => ({
  ...await importOriginal<typeof import('pinia')>(),
  storeToRefs: (await import('vue')).toRefs,
}));

type DownloadArguments = {
  filename: string;
  cacheDir: string;
  replaceExisting: boolean;
};

function mockDownloads(download: (fileName: string) => Promise<string>) {
  invokeMock.mockImplementation((command: string, commandArguments: DownloadArguments) => {
    return command === 'resolve_background_source_to_cache'
      ? download(commandArguments.filename)
      : Promise.resolve([]);
  });
}

function getDownloadedNames() {
  return invokeMock.mock.calls
    .filter(([command, commandArguments]) => (
      command === 'resolve_background_source_to_cache' && commandArguments.cacheDir === 'sources'
    ))
    .map(([, commandArguments]) => commandArguments.filename);
}

function createDeferred() {
  let resolve!: (path: string) => void;
  const promise = new Promise<string>((resolvePromise) => {
    resolve = resolvePromise;
  });

  return {
    promise,
    resolve,
  };
}

function mountDisplay() {
  let display!: ReturnType<typeof useDisplayMedia>;
  const wrapper = mount(defineComponent({
    setup() {
      const { currentItem } = useBackgroundMedia();
      display = useDisplayMedia(() => currentItem.value);
      return () => null;
    },
  }));

  return {
    display,
    wrapper,
  };
}

async function settle() {
  await new Promise(resolve => setTimeout(resolve, 0));
  await nextTick();
}

describe('background media selection', () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    invokeMock.mockReset();
    vi.spyOn(console, 'warn').mockImplementation(() => {});
    userSettings.homeBannerMediaId = `builtin:${defaultMedia.fileName}`;
    userSettings.homeBannerIndex = 0;
    Object.assign(useUserPathsStore().customPaths, {
      appUserDataSourceBackgroundsPath: 'sources',
      appUserDataSourceBackgroundPreviewsPath: 'previews',
      appStorageCustomBackgroundsPath: 'custom',
    });
  });

  it('skips to the next downloaded background when the source can not be reached', async () => {
    const store = useBackgroundMediaStore();
    const lastMedia = backgroundMedia[backgroundMedia.length - 1];
    store.cachedBackgrounds = { [lastMedia.fileName]: `sources/${lastMedia.fileName}` };
    mockDownloads(() => Promise.reject(new Error('offline')));
    const media = useBackgroundMedia();

    expect(await media.selectAdjacentMedia(1)).toBe('selected');
    expect(userSettings.homeBannerMediaId).toBe(`builtin:${lastMedia.fileName}`);
    expect(getDownloadedNames()).toEqual([firstRemote.fileName]);
  });

  it('keeps the current background when there is nothing else to show', async () => {
    mockDownloads(() => Promise.reject(new Error('offline')));
    const media = useBackgroundMedia();

    expect(await media.selectAdjacentMedia(1)).toBe('failed');
    expect(userSettings.homeBannerMediaId).toBe(`builtin:${defaultMedia.fileName}`);
    expect(media.pendingMediaId.value).toBeNull();
  });

  it('applies the last requested background even if an earlier one finishes later', async () => {
    const finishDownload = new Map<string, () => void>();
    mockDownloads(fileName => new Promise((resolve) => {
      finishDownload.set(fileName, () => resolve(`sources/${fileName}`));
    }));
    const media = useBackgroundMedia();

    const firstRequest = media.selectAdjacentMedia(1);
    const secondRequest = media.selectAdjacentMedia(1);
    finishDownload.get(secondRemote.fileName)?.();
    expect(await secondRequest).toBe('selected');
    finishDownload.get(firstRemote.fileName)?.();
    expect(await firstRequest).toBe('superseded');

    expect(userSettings.homeBannerMediaId).toBe(`builtin:${secondRemote.fileName}`);
  });

  it('applies the newest choice when the banner and the manager are used together', async () => {
    const store = useBackgroundMediaStore();
    store.cachedBackgrounds = { [secondRemote.fileName]: `sources/${secondRemote.fileName}` };
    const download = createDeferred();
    mockDownloads(() => download.promise);
    const banner = useBackgroundMedia();
    const manager = useBackgroundMedia();

    const bannerRequest = banner.selectAdjacentMedia(1);
    expect(manager.pendingMediaId.value).toBe(`builtin:${firstRemote.fileName}`);
    expect(await manager.selectMedia(manager.allMediaItems.value[2])).toBe('selected');
    download.resolve(`sources/${firstRemote.fileName}`);

    expect(await bannerRequest).toBe('superseded');
    expect(userSettings.homeBannerMediaId).toBe(`builtin:${secondRemote.fileName}`);
  });

  it('does not select an added file when another background was chosen meanwhile', async () => {
    const download = createDeferred();
    invokeMock.mockImplementation((command: string) => (
      command === 'download_custom_background' ? download.promise : Promise.resolve([])
    ));
    const store = useBackgroundMediaStore();
    store.cachedBackgrounds = { [firstRemote.fileName]: `sources/${firstRemote.fileName}` };
    const media = useBackgroundMedia();

    const adding = media.addMediaUrl('https://example.com/photo.jpg');
    await media.selectAdjacentMedia(1);
    download.resolve('custom/photo.jpg');
    await adding;

    expect(store.customBackgrounds.map(entry => entry.fileName)).toEqual(['photo.jpg']);
    expect(userSettings.homeBannerMediaId).toBe(`builtin:${firstRemote.fileName}`);
  });

  it('keeps a pending choice when a custom background is deleted', async () => {
    const download = createDeferred();
    mockDownloads(() => download.promise);
    const media = useBackgroundMedia();

    const request = media.selectAdjacentMedia(1);
    await media.handleCustomMediaDeleted('custom/photo.jpg');
    download.resolve(`sources/${firstRemote.fileName}`);

    expect(await request).toBe('selected');
    expect(userSettings.homeBannerMediaId).toBe(`builtin:${firstRemote.fileName}`);
  });

  it('offers a file again after it was replaced under the same name', async () => {
    invokeMock.mockImplementation((command: string) => (
      Promise.resolve(command === 'copy_files_to_backgrounds' ? ['custom/photo.jpg'] : [])
    ));
    const store = useBackgroundMediaStore();
    const media = useBackgroundMedia();
    await media.addFilesFromPaths(['photo.jpg']);

    function isPhotoReady() {
      return media.isMediaReady(media.allMediaItems.value[0]);
    }

    store.markMediaUnusable(media.getMediaUrl(media.allMediaItems.value[0]));
    expect(isPhotoReady()).toBe(false);
    await media.addFilesFromPaths(['photo.jpg']);
    expect(isPhotoReady()).toBe(true);

    store.markMediaUnusable(media.getMediaUrl(media.allMediaItems.value[0]));
    store.retryCustomBackgrounds();
    expect(isPhotoReady()).toBe(true);
  });

  it('downloads a broken cached background again, but only once', async () => {
    const store = useBackgroundMediaStore();
    userSettings.homeBannerMediaId = `builtin:${firstRemote.fileName}`;
    store.cachedBackgrounds = { [firstRemote.fileName]: `sources/${firstRemote.fileName}` };
    mockDownloads(fileName => Promise.resolve(`sources/${fileName}`));
    const { display, wrapper } = mountDisplay();
    const brokenUrl = display.displayUrl.value;

    store.markMediaUnusable(brokenUrl);
    await settle();
    expect(getDownloadedNames()).toEqual([firstRemote.fileName]);
    expect(invokeMock).toHaveBeenCalledWith(
      'resolve_background_source_to_cache',
      expect.objectContaining({
        cacheDir: 'sources',
        replaceExisting: true,
      }),
    );
    expect(display.displayUrl.value).toContain(firstRemote.fileName);
    expect(display.displayUrl.value).not.toBe(brokenUrl);

    store.markMediaUnusable(display.displayUrl.value);
    await settle();
    expect(display.displayUrl.value).toContain('Exile');
    expect(getDownloadedNames()).toHaveLength(1);
    wrapper.unmount();
  });

  it.each(['the source becomes reachable', 'time passes'])('downloads a missing selection when %s', async (trigger) => {
    vi.useFakeTimers();
    const store = useBackgroundMediaStore();
    userSettings.homeBannerMediaId = `builtin:${firstRemote.fileName}`;
    mockDownloads(() => Promise.reject(new Error('offline')));
    const { display, wrapper } = mountDisplay();
    await vi.advanceTimersByTimeAsync(0);
    expect(display.displayUrl.value).toContain('Exile');

    mockDownloads(fileName => Promise.resolve(`sources/${fileName}`));

    if (trigger === 'time passes') {
      await vi.advanceTimersByTimeAsync(60_000);
    }
    else {
      const fetchMock = vi.spyOn(globalThis, 'fetch').mockImplementation(async () => new Response('preview'));
      await store.checkRemoteBackgrounds();
      await vi.advanceTimersByTimeAsync(0);
      fetchMock.mockRestore();
    }

    expect(display.displayUrl.value).toContain(firstRemote.fileName);
    wrapper.unmount();
    vi.useRealTimers();
  });

  it('offers a background that is not downloaded only while its preview can be reached', async () => {
    const store = useBackgroundMediaStore();
    const media = useBackgroundMedia();
    const cachedItem = media.allMediaItems.value[1];
    const remoteItem = media.allMediaItems.value[2];
    store.cachedBackgrounds = { [firstRemote.fileName]: `sources/${firstRemote.fileName}` };
    mockDownloads(() => Promise.reject(new Error('offline')));
    const fetchMock = vi.spyOn(globalThis, 'fetch').mockRejectedValue(new TypeError('offline'));

    await store.checkRemoteBackgrounds();
    expect(media.getMediaAvailability(cachedItem)).toBe('available');
    expect(media.getMediaAvailability(remoteItem)).toBe('unavailable');

    fetchMock.mockImplementation(async () => new Response('preview'));
    await store.checkRemoteBackgrounds();
    expect(media.getMediaAvailability(remoteItem)).toBe('available');

    fetchMock.mockImplementation(async () => new Response('missing', { status: 404 }));
    await store.checkRemoteBackgrounds();
    expect(media.getMediaAvailability(remoteItem)).toBe('unavailable');
    fetchMock.mockRestore();
  });

  it('shows the bundled background instead of a selected one that is missing, until it is downloaded', async () => {
    const store = useBackgroundMediaStore();
    userSettings.homeBannerMediaId = `builtin:${firstRemote.fileName}`;
    mockDownloads(() => Promise.reject(new Error('offline')));
    const { display, wrapper } = mountDisplay();
    expect(display.displayUrl.value).toBe('');

    await settle();
    expect(display.displayUrl.value).toContain('Exile');
    expect(userSettings.homeBannerMediaId).toBe(`builtin:${firstRemote.fileName}`);

    mockDownloads(fileName => Promise.resolve(`sources/${fileName}`));
    window.dispatchEvent(new Event('online'));
    await settle();
    expect(display.displayUrl.value).toBe(`asset://sources/${firstRemote.fileName}`);

    store.markMediaUnusable(display.displayUrl.value);
    expect(display.displayUrl.value).toContain('Exile');
    wrapper.unmount();
  });
});
