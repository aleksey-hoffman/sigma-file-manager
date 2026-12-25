// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  computed, onScopeDispose, ref, watch, type Ref,
} from 'vue';
import { useEventListener } from '@vueuse/core';
import externalLinks from '@/data/external-links';
import { getReleaseMediaPaths, getVideoMimeType } from '@/modules/changelog/utils/changelog-media';
import type { Release } from '@/modules/changelog/utils/parse-changelog';

const RESPONSE_TIMEOUT_MS = 20000;

export interface ResolvedChangelogMedia {
  status: 'ready' | 'loading' | 'unavailable';
  url?: string;
}

async function fetchMedia(url: string, signal: AbortSignal): Promise<Response> {
  const cachedResponse = await fetch(url, {
    cache: 'force-cache',
    signal,
  });

  // The HTTP cache keeps error responses too, and "force-cache" would return them forever.
  const response = cachedResponse.ok
    ? cachedResponse
    : await fetch(url, {
        cache: 'reload',
        signal,
      });

  if (!response.ok) {
    throw new Error(`HTTP ${response.status}`);
  }

  return response;
}

export function useChangelogMedia(options: {
  isOpen: Ref<boolean>;
  release: Ref<Release | undefined>;
  appVersion: Ref<string>;
  isBundled: (mediaPath: string) => boolean;
}) {
  const { isOpen, release, appVersion, isBundled } = options;
  const objectUrls = ref(new Map<string, string>());
  const unavailablePaths = ref(new Set<string>());
  const requests = new Map<string, AbortController>();

  const remotePaths = computed(() => {
    return release.value
      ? getReleaseMediaPaths(release.value).filter(mediaPath => !isBundled(mediaPath))
      : [];
  });

  const hasUnavailableMedia = computed(() => {
    return remotePaths.value.some(mediaPath => unavailablePaths.value.has(mediaPath));
  });

  async function loadMedia(mediaPath: string) {
    const request = new AbortController();
    const timeout = setTimeout(() => request.abort(), RESPONSE_TIMEOUT_MS);
    requests.set(mediaPath, request);

    try {
      const url = `${externalLinks.githubRepoRawLink}/v${appVersion.value}/public/${mediaPath}`;
      const response = await fetchMedia(url, request.signal);
      clearTimeout(timeout);
      const blob = await response.blob();

      if (requests.get(mediaPath) !== request) {
        return;
      }

      // GitHub serves videos as "application/octet-stream" with "nosniff", so they need their real type.
      const typedBlob = blob.slice(0, blob.size, getVideoMimeType(mediaPath) ?? blob.type);
      objectUrls.value.set(mediaPath, URL.createObjectURL(typedBlob));
      unavailablePaths.value.delete(mediaPath);
    }
    catch {
      if (requests.get(mediaPath) === request) {
        unavailablePaths.value.add(mediaPath);
      }
    }
    finally {
      clearTimeout(timeout);

      if (requests.get(mediaPath) === request) {
        requests.delete(mediaPath);
      }
    }
  }

  function loadMissingMedia() {
    if (!isOpen.value || !appVersion.value) {
      return;
    }

    for (const mediaPath of remotePaths.value) {
      if (!objectUrls.value.has(mediaPath) && !requests.has(mediaPath)) {
        loadMedia(mediaPath);
      }
    }
  }

  function cancelRequests() {
    for (const request of requests.values()) {
      request.abort();
    }

    requests.clear();
  }

  function resolveMedia(mediaPath: string): ResolvedChangelogMedia {
    if (isBundled(mediaPath)) {
      return {
        status: 'ready',
        url: `/${mediaPath}`,
      };
    }

    const objectUrl = objectUrls.value.get(mediaPath);

    if (objectUrl) {
      return {
        status: 'ready',
        url: objectUrl,
      };
    }

    return { status: unavailablePaths.value.has(mediaPath) ? 'unavailable' : 'loading' };
  }

  watch([isOpen, remotePaths, appVersion], () => {
    cancelRequests();

    if (isOpen.value) {
      unavailablePaths.value.clear();
      loadMissingMedia();
    }
  }, { immediate: true });

  useEventListener(window, 'online', loadMissingMedia);

  onScopeDispose(() => {
    cancelRequests();
    objectUrls.value.forEach(objectUrl => URL.revokeObjectURL(objectUrl));
  });

  return {
    hasUnavailableMedia,
    loadMissingMedia,
    resolveMedia,
  };
}
