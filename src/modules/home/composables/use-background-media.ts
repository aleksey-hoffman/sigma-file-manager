// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed } from 'vue';
import { open } from '@tauri-apps/plugin-dialog';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useBackgroundMediaStore } from '@/stores/runtime/background-media';
import type { RemoteBackgroundStatus } from '@/stores/runtime/background-media';
import { storeToRefs } from 'pinia';
import defaultBannerImage from '@/assets/media/default-background/Exile by Aleksey Hoffman.jpg';
import {
  backgroundMedia,
  DEFAULT_BACKGROUND_FILE_NAME,
  getBackgroundPreviewFileName,
  getBackgroundPreviewSourceUrl,
  isBundledBackground,
} from '@/data/background-media';
import type { BackgroundMedia } from '@/data/background-media';
import { homeBannerStorageKeys } from '../background-storage-keys';
import {
  resolveMediaSelectionIndex as resolveSelectionIndex,
  resolveOffsetMediaSelectionIndex,
} from './background-media-selection';
import type {
  MediaSelectionState,
  ResolveMediaSelectionOptions,
} from './background-media-selection';

export type MediaItem
  = | {
    kind: 'builtin';
    index: number;
    data: BackgroundMedia;
  }
  | {
    kind: 'custom';
    index: number;
    path: string;
    id: string;
    fileName: string;
    type: 'image' | 'video';
  };

export type MediaSelectionOption = {
  name: string;
  value: string;
  item: MediaItem;
};

export type ResolvedMediaSelection = MediaSelectionOption & {
  index: number;
  mediaId: string;
  type: 'image' | 'video';
  path: string;
};

export type { MediaSelectionState } from './background-media-selection';

export type BackgroundMediaTarget = {
  id: string;
  getSelection: () => MediaSelectionState;
  applySelection: (selection: ResolvedMediaSelection) => Promise<void> | void;
  selectionOptions: ResolveMediaSelectionOptions<MediaSelectionOption>;
};

export type MediaPreview = {
  url: string;
  type: 'image' | 'video';
};

export type SelectMediaResult = 'selected' | 'failed' | 'superseded';

function getExtension(pathOrUrl: string): string {
  const lastDot = pathOrUrl.lastIndexOf('.');

  return lastDot >= 0 ? pathOrUrl.slice(lastDot + 1).toLowerCase() : '';
}

function isVideoExtension(ext: string): boolean {
  return ['mp4', 'webm', 'ogg', 'mov', 'avi', 'mkv'].includes(ext);
}

export function useBackgroundMedia(target?: BackgroundMediaTarget) {
  const backgroundMediaStore = useBackgroundMediaStore();
  const userSettingsStore = useUserSettingsStore();
  const { userSettings } = storeToRefs(userSettingsStore);
  const { customBackgrounds } = storeToRefs(backgroundMediaStore);
  const homeBannerTarget: BackgroundMediaTarget = {
    id: 'home-banner',
    getSelection: () => ({
      mediaId: userSettings.value.homeBannerMediaId,
      index: userSettings.value.homeBannerIndex,
    }),
    applySelection: async (selection) => {
      await userSettingsStore.set(homeBannerStorageKeys.mediaId, selection.mediaId);
      await userSettingsStore.set(homeBannerStorageKeys.mediaIndex, selection.index);
    },
    selectionOptions: {
      defaultMediaId: DEFAULT_BACKGROUND_FILE_NAME,
      resolveMediaIdFromIndex: () => null,
    },
  };
  const activeTarget = target ?? homeBannerTarget;

  const customItems = computed(() => customBackgrounds.value);
  const selectionRequests = backgroundMediaStore.getSelectionRequests(activeTarget.id);
  const pendingMediaId = computed(() => selectionRequests.pendingMediaId);

  const allMediaItems = computed((): MediaItem[] => {
    const items: MediaItem[] = [];
    const itemsRaw = customItems.value;

    itemsRaw.forEach((entry, index) => {
      const path = entry.path;
      const fileName = entry.fileName;
      const ext = getExtension(fileName);
      const type = isVideoExtension(ext) ? 'video' : 'image';
      items.push({
        kind: 'custom',
        index,
        path,
        id: fileName,
        fileName,
        type,
      });
    });

    backgroundMedia.forEach((data, index) => {
      items.push({
        kind: 'builtin',
        index,
        data,
      });
    });

    return items;
  });

  const mediaOptions = computed((): MediaSelectionOption[] => {
    return allMediaItems.value.map(item => ({
      name: getItemDisplayName(item),
      value: getMediaSelectionId(item),
      item,
    }));
  });

  const normalizedIndex = computed(() => {
    return resolveMediaSelectionIndex(activeTarget.getSelection(), activeTarget.selectionOptions);
  });

  const currentItem = computed((): MediaItem | null => {
    const items = allMediaItems.value;

    return items[normalizedIndex.value] ?? null;
  });

  function getPositionKey(item: MediaItem): string {
    if (item.kind === 'builtin') {
      return item.data.fileName;
    }

    return item.id;
  }

  function getMediaSelectionId(item: MediaItem): string {
    if (item.kind === 'builtin') {
      return `builtin:${item.data.fileName}`;
    }

    return `custom:${item.id}`;
  }

  function getItemDisplayName(item: MediaItem): string {
    if (item.kind === 'builtin') {
      return item.data.name;
    }

    return item.fileName;
  }

  function getMediaType(item: MediaItem): 'image' | 'video' {
    return item.kind === 'builtin' ? item.data.type : item.type;
  }

  function getMediaPath(item: MediaItem): string {
    return item.kind === 'builtin' ? item.data.fileName : item.path;
  }

  function resolveMediaSelectionIndex(
    selection: MediaSelectionState,
    options: ResolveMediaSelectionOptions<MediaSelectionOption>,
  ): number {
    return resolveSelectionIndex(selection, options, mediaOptions.value);
  }

  function buildResolvedMediaSelection(option: MediaSelectionOption | null): ResolvedMediaSelection | null {
    if (!option) {
      return null;
    }

    const index = mediaOptions.value.findIndex(currentOption => currentOption.value === option.value);
    const resolvedIndex = index >= 0 ? index : 0;
    const item = option.item;

    return {
      ...option,
      index: resolvedIndex,
      mediaId: option.value,
      type: getMediaType(item),
      path: getMediaPath(item),
    };
  }

  function resolveMediaSelection(
    selection: MediaSelectionState,
    options: ResolveMediaSelectionOptions<MediaSelectionOption>,
  ): ResolvedMediaSelection | null {
    const optionsList = mediaOptions.value;

    if (optionsList.length === 0) {
      return null;
    }

    return buildResolvedMediaSelection(
      optionsList[resolveMediaSelectionIndex(selection, options)] ?? null,
    );
  }

  function getMediaUrl(item: MediaItem): string {
    if (item.kind === 'custom') {
      return backgroundMediaStore.getLocalMediaUrl(item.path);
    }

    if (isBundledBackground(item.data)) {
      return defaultBannerImage;
    }

    const cachedPath = backgroundMediaStore.cachedBackgrounds[item.data.fileName];

    return cachedPath ? backgroundMediaStore.getLocalMediaUrl(cachedPath) : '';
  }

  /** The media is stored locally and has not failed to display. */
  function isMediaReady(item: MediaItem): boolean {
    const url = getMediaUrl(item);

    return url !== '' && !backgroundMediaStore.unusableMediaUrls.has(url);
  }

  function getMediaAvailability(item: MediaItem): RemoteBackgroundStatus {
    if (isMediaReady(item)) {
      return 'available';
    }

    return item.kind === 'builtin'
      ? backgroundMediaStore.remoteStatuses[item.data.fileName] ?? 'checking'
      : 'unavailable';
  }

  function getMediaPreview(item: MediaItem): MediaPreview {
    const url = getMediaUrl(item);

    if (item.kind === 'custom' || isBundledBackground(item.data)) {
      return {
        url,
        type: getMediaType(item),
      };
    }

    const cachedPreviewPath = backgroundMediaStore.cachedPreviews[getBackgroundPreviewFileName(item.data)];

    if (isMediaReady(item) && !cachedPreviewPath) {
      return {
        url,
        type: item.data.type,
      };
    }

    return {
      url: cachedPreviewPath ? backgroundMediaStore.getLocalMediaUrl(cachedPreviewPath) : getBackgroundPreviewSourceUrl(item.data),
      type: 'image',
    };
  }

  async function ensureMediaCached(item: MediaItem): Promise<boolean> {
    return item.kind === 'custom' || backgroundMediaStore.ensureBackgroundCached(item.data);
  }

  function startRequest(): number {
    selectionRequests.lastRequest += 1;
    return selectionRequests.lastRequest;
  }

  async function selectAddedMedia(fileName: string, request: number) {
    if (request < selectionRequests.oldestValidRequest) {
      return;
    }

    const selection = resolveMediaSelection({ mediaId: `custom:${fileName}` }, activeTarget.selectionOptions);

    if (selection) {
      selectionRequests.oldestValidRequest = request;
      selectionRequests.pendingMediaId = null;
      await activeTarget.applySelection(selection);
    }
  }

  /** Applies the first of the candidates that can be shown, unless another selection was made meanwhile. */
  async function selectFirstReady(candidates: Iterable<MediaSelectionOption>): Promise<SelectMediaResult> {
    const request = startRequest();
    selectionRequests.oldestValidRequest = request;

    for (const candidate of candidates) {
      selectionRequests.pendingMediaId = candidate.value;
      const isReady = await ensureMediaCached(candidate.item) && isMediaReady(candidate.item);

      if (request < selectionRequests.oldestValidRequest) {
        return 'superseded';
      }

      const selection = isReady ? buildResolvedMediaSelection(candidate) : null;

      if (selection) {
        selectionRequests.pendingMediaId = null;
        await activeTarget.applySelection(selection);
        return 'selected';
      }
    }

    selectionRequests.pendingMediaId = null;
    return 'failed';
  }

  async function selectMedia(item: MediaItem): Promise<SelectMediaResult> {
    const mediaId = getMediaSelectionId(item);

    return selectFirstReady(mediaOptions.value.filter(option => option.value === mediaId));
  }

  /** Steps through the media in the given direction, skipping what can't be shown or downloaded right now. */
  async function selectAdjacentMedia(direction: 1 | -1): Promise<SelectMediaResult> {
    const options = mediaOptions.value;
    const selection = pendingMediaId.value
      ? { mediaId: pendingMediaId.value }
      : activeTarget.getSelection();

    function* getCandidates() {
      for (let distance = 1; distance < options.length; distance += 1) {
        const index = resolveOffsetMediaSelectionIndex(
          selection,
          direction * distance,
          activeTarget.selectionOptions,
          options,
        );
        const candidate = options[index];
        const canTry = isMediaReady(candidate.item)
          || (candidate.item.kind === 'builtin' && backgroundMediaStore.shouldTryDownloading());

        if (canTry) {
          yield candidate;
        }
      }
    }

    return selectFirstReady(getCandidates());
  }

  async function openFilePicker() {
    const selected = await open({
      multiple: true,
      directory: false,
      filters: [
        {
          name: 'Images & Videos',
          extensions: ['jpg', 'jpeg', 'png', 'gif', 'webp', 'mp4', 'webm', 'ogg', 'mov', 'avi', 'mkv'],
        },
      ],
    });

    if (!selected || selected.length === 0) {
      return;
    }

    const sourcePaths = Array.isArray(selected) ? selected : [selected];
    await addFilesFromPaths(sourcePaths);
  }

  async function addFilesFromPaths(sourcePaths: string[]) {
    const request = startRequest();

    try {
      const addedEntries = await backgroundMediaStore.addFilesFromPaths(sourcePaths);

      if (addedEntries.length === 0) {
        return;
      }

      const currentCustom = customBackgrounds.value;
      const firstAddedEntry = addedEntries[0];
      const firstSourceName = sourcePaths[0]?.split(/[/\\]/).pop() ?? '';
      const newEntry = currentCustom.find(entry => entry.fileName === firstAddedEntry.fileName)
        ?? currentCustom.find(entry => entry.fileName === firstSourceName
          || entry.fileName.startsWith(firstSourceName.replace(/\.[^.]+$/, '')));
      const newFileName = newEntry?.fileName ?? firstAddedEntry.fileName;
      await selectAddedMedia(newFileName, request);
    }
    catch (error) {
      throw new Error(error instanceof Error ? error.message : String(error));
    }
  }

  async function addMediaUrl(url: string) {
    const request = startRequest();

    try {
      const addedEntry = await backgroundMediaStore.addMediaUrl(url);

      if (!addedEntry) {
        return;
      }

      await selectAddedMedia(addedEntry.fileName, request);
    }
    catch (error) {
      console.error('Failed to download media:', error);
      throw error;
    }
  }

  async function handleCustomMediaDeleted(path: string) {
    const fileName = path.split(/[/\\]/).pop() ?? path;

    if (userSettings.value.homeBannerPositions?.[fileName]) {
      const positions = { ...userSettings.value.homeBannerPositions };

      delete positions[fileName];
      await userSettingsStore.set(homeBannerStorageKeys.positions, positions);
    }

    await backgroundMediaStore.refreshCustomBackgrounds();

    const selection = buildResolvedMediaSelection(mediaOptions.value[normalizedIndex.value] ?? null);

    if (selection) {
      await activeTarget.applySelection(selection);
    }
  }

  return {
    allMediaItems,
    currentItem,
    pendingMediaId,
    getPositionKey,
    getMediaSelectionId,
    getItemDisplayName,
    getMediaType,
    getMediaUrl,
    getMediaPreview,
    getMediaAvailability,
    isMediaReady,
    resolveMediaSelection,
    selectMedia,
    selectAdjacentMedia,
    ensureMediaCached,
    openFilePicker,
    addFilesFromPaths,
    addMediaUrl,
    handleCustomMediaDeleted,
  };
}
