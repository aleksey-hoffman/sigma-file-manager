// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { effectScope, nextTick, ref, type EffectScope } from 'vue';
import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { useChangelogMedia } from '@/modules/changelog/composables/use-changelog-media';
import { parseChangelog, type Release } from '@/modules/changelog/utils/parse-changelog';

const BUNDLED_IMAGE = 'changelog/assets/2.3.0/group-by.webp';
const OLD_IMAGE = 'changelog/assets/beta-1/tabs.png';
const OLD_VIDEO = 'changelog/assets/beta-1/drag-and-drop.mp4';
const RAW_ROOT = 'https://raw.githubusercontent.com/aleksey-hoffman/sigma-file-manager/v2.3.0/public';

const [currentRelease, oldRelease] = parseChangelog(`
## [2.3.0] - November 2026

**Summary:** Grouping.

### Grouping

![group-by](./public/${BUNDLED_IMAGE})

## [2.0.0-beta.1] - February 2026

**Summary:** Tabs.

### Tabs

![tabs](./public/${OLD_IMAGE})

<video width="100%" mute autoplay loop controls src="./public/${OLD_VIDEO}"></video>
`);

const fetchMock = vi.fn<typeof fetch>();
const createObjectUrl = vi.fn<typeof URL.createObjectURL>(() => 'blob:media');

const isOpen = ref(false);
const release = ref<Release | undefined>(currentRelease);
let scope: EffectScope;
let changelogMedia: ReturnType<typeof useChangelogMedia>;

function respondOnline() {
  fetchMock.mockImplementation(async () => new Response('media', {
    headers: { 'Content-Type': 'application/octet-stream' },
  }));
}

function respondOffline() {
  fetchMock.mockImplementation(async () => {
    throw new TypeError('Failed to fetch');
  });
}

function getStatuses() {
  return [OLD_IMAGE, OLD_VIDEO].map(mediaPath => changelogMedia.resolveMedia(mediaPath).status);
}

async function select(selectedRelease: Release) {
  release.value = selectedRelease;
  await nextTick();
}

describe('changelog media', () => {
  beforeEach(() => {
    vi.stubGlobal('fetch', fetchMock);
    URL.createObjectURL = createObjectUrl;
    URL.revokeObjectURL = vi.fn();
    fetchMock.mockReset();
    createObjectUrl.mockClear();
    respondOnline();
    isOpen.value = true;
    release.value = currentRelease;
    scope = effectScope();
    changelogMedia = scope.run(() => useChangelogMedia({
      isOpen,
      release,
      appVersion: ref('2.3.0'),
      isBundled: mediaPath => mediaPath === BUNDLED_IMAGE,
    }))!;
  });

  afterEach(() => {
    scope.stop();
    vi.useRealTimers();
    vi.unstubAllGlobals();
  });

  it('uses bundled media without contacting GitHub', () => {
    expect(changelogMedia.resolveMedia(BUNDLED_IMAGE)).toEqual({
      status: 'ready',
      url: `/${BUNDLED_IMAGE}`,
    });
    expect(fetchMock).not.toHaveBeenCalled();
  });

  it('downloads old media from the tag of the running version and gives videos their real type', async () => {
    await select(oldRelease);
    expect(getStatuses()).toEqual(['loading', 'loading']);

    await vi.waitFor(() => expect(getStatuses()).toEqual(['ready', 'ready']));
    expect(fetchMock.mock.calls.map(([url]) => url)).toEqual([`${RAW_ROOT}/${OLD_IMAGE}`, `${RAW_ROOT}/${OLD_VIDEO}`]);
    expect(createObjectUrl.mock.calls.map(([blob]) => (blob as Blob).type)).toContain('video/mp4');
  });

  it('reports unavailable media and downloads it when the connection returns', async () => {
    respondOffline();
    await select(oldRelease);
    await vi.waitFor(() => expect(getStatuses()).toEqual(['unavailable', 'unavailable']));
    expect(changelogMedia.hasUnavailableMedia.value).toBe(true);

    respondOnline();
    window.dispatchEvent(new Event('online'));

    await vi.waitFor(() => expect(getStatuses()).toEqual(['ready', 'ready']));
    expect(changelogMedia.hasUnavailableMedia.value).toBe(false);
  });

  it('retries when the release is selected again', async () => {
    respondOffline();
    await select(oldRelease);
    await vi.waitFor(() => expect(changelogMedia.hasUnavailableMedia.value).toBe(true));

    await select(currentRelease);
    expect(changelogMedia.hasUnavailableMedia.value).toBe(false);
    respondOnline();
    await select(oldRelease);

    await vi.waitFor(() => expect(getStatuses()).toEqual(['ready', 'ready']));
  });

  it('does not trust an error response from the HTTP cache', async () => {
    fetchMock.mockImplementation(async (_url, init) => {
      return init?.cache === 'force-cache' ? new Response('', { status: 404 }) : new Response('media');
    });
    await select(oldRelease);

    await vi.waitFor(() => expect(getStatuses()).toEqual(['ready', 'ready']));
  });

  it('ignores requests of a release that is no longer shown', async () => {
    const pendingRequests: Array<(error: Error) => void> = [];
    fetchMock.mockImplementation((_url, init) => new Promise((_resolve, reject) => {
      pendingRequests.push(reject);
      init?.signal?.addEventListener('abort', () => reject(new DOMException('Aborted', 'AbortError')));
    }));
    await select(oldRelease);
    expect(pendingRequests).toHaveLength(2);

    await select(currentRelease);
    respondOnline();
    await select(oldRelease);

    await vi.waitFor(() => expect(getStatuses()).toEqual(['ready', 'ready']));
    expect(changelogMedia.hasUnavailableMedia.value).toBe(false);
  });

  it('gives up on a host that never responds', async () => {
    vi.useFakeTimers();
    fetchMock.mockImplementation((_url, init) => new Promise((_resolve, reject) => {
      init?.signal?.addEventListener('abort', () => reject(new DOMException('Aborted', 'AbortError')));
    }));
    await select(oldRelease);

    await vi.advanceTimersByTimeAsync(60000);

    expect(getStatuses()).toEqual(['unavailable', 'unavailable']);
  });
});
