<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { motion } from '@/utils/motion';
import {
  computed, onBeforeUnmount, onMounted, ref, watch,
} from 'vue';
import { storeToRefs } from 'pinia';
import { useI18n } from 'vue-i18n';
import { FileImageIcon, FileVideoIcon, LoaderCircleIcon } from '@lucide/vue';
import type { DirEntry } from '@/types/dir-entry';
import { formatBytes } from './utils';
import { useClipboardStore } from '@/stores/runtime/clipboard';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { useItemCountsStore } from '@/stores/runtime/item-counts';
import { Skeleton } from '@/components/ui/skeleton';
import FileBrowserEntryIcon from './file-browser-entry-icon.vue';
import FileBrowserOnlineOnlyIcon from './file-browser-online-only-icon.vue';
import FileBrowserGridFolderMeter from './file-browser-grid-folder-meter.vue';
import { getEntryAccessibleName } from './utils/entry-accessible-name';
import { formatAbsoluteDateDisplay } from '@/utils/relative-date-display';
import { getFolderMeterFraction } from './utils/file-browser-folder-meter';
import { useFileBrowserContext } from './composables/use-file-browser-context';
import { usePlatformStore } from '@/stores/runtime/platform';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { BUILTIN_NAVIGATOR_ICON_THEME_IDS, normalizeNavigatorIconThemeId } from '@/types/icon-theme';
import { isVirtualLocationPath } from '@/utils/virtual-locations';
import { resolveImageDisplaySrc } from '@/modules/navigator/utils/resolve-image-display-src';
import { useMediaFit } from '@/modules/navigator/composables/use-media-fit';
import { useDevicePixelPreviewSize } from '@/modules/navigator/composables/use-device-pixel-preview-size';
import { getImageSrc } from './utils';
import {
  DIR_SIZE_HINT_MESSAGE_KEYS,
  getKnownDirSizeBytes,
  getSettledDirSizeDisplay,
  UNKNOWN_DIR_SIZE,
} from '@/utils/dir-size-display';
import { isInsideArchive } from '@/utils/archive-paths';

const DEFAULT_GRID_THUMBNAIL_SIZE = {
  width: 340,
  height: 240,
};

const props = defineProps<{
  entry: DirEntry;
  variant: 'dir' | 'image' | 'video' | 'other';
  dirCardSize?: 'compact' | 'large';
}>();

const ctx = useFileBrowserContext();
const platformStore = usePlatformStore();
const userSettingsStore = useUserSettingsStore();
const clipboardStore = useClipboardStore();
const dirSizesStore = useDirSizesStore();
const itemCountsStore = useItemCountsStore();
const { clipboardItems, clipboardType, showClipboardUi } = storeToRefs(clipboardStore);
const { mediaFit: thumbnailFit } = useMediaFit('navigator.gridThumbnailFit');
const { t, locale } = useI18n();
const previewRef = ref<HTMLElement | null>(null);
// A portrait photo that fills the card is as wide as the card, so its long side has to be longer.
const PORTRAIT_PHOTO_RATIO = 1.5;
const isPreviewInLoadRange = ref(false);
const loadedImagePreviewSrc = ref<string | undefined>();
const loadedImagePreviewPlaceholderSrc = ref<string | undefined>();
let previewIntersectionObserver: IntersectionObserver | null = null;
let imagePreviewLoadFrame: number | null = null;
let imagePreviewPlaceholderLoadFrame: number | null = null;

const { previewSize } = useDevicePixelPreviewSize({
  previewRef,
  defaultSize: DEFAULT_GRID_THUMBNAIL_SIZE,
  enabled: isPreviewInLoadRange,
});

const clipboardPathsMap = computed(() => {
  if (!showClipboardUi.value) {
    return new Map<string, string>();
  }

  const map = new Map<string, string>();

  for (const item of clipboardItems.value) {
    map.set(item.path, clipboardType.value || '');
  }

  return map;
});
const showFolderMeter = computed(() => props.variant === 'dir'
  && !props.entry.drive_metadata
  && !isVirtualLocationPath(props.entry.path));
const showFolderMeterIcon = computed(() => {
  if (!showFolderMeter.value) {
    return false;
  }

  const folderIconTheme = normalizeNavigatorIconThemeId(userSettingsStore.userSettings.navigator.folderIconTheme);
  return folderIconTheme !== BUILTIN_NAVIGATOR_ICON_THEME_IDS.default;
});
const isFolderMeterLarge = computed(() => props.dirCardSize === 'large');
const isFolderSizing = computed(() => {
  if (!showFolderMeter.value) {
    return false;
  }

  return dirSizesStore.isLoading(props.entry.path)
    || dirSizesStore.getSize(props.entry.path)?.status === 'Loading';
});
const folderMeterFraction = computed(() => {
  if (!showFolderMeter.value) {
    return 0;
  }

  const knownSize = getKnownDirSizeBytes(props.entry);

  if (knownSize !== null) {
    return getFolderMeterFraction(knownSize);
  }

  const sizeInfo = dirSizesStore.getSize(props.entry.path);
  return sizeInfo?.status === 'Complete' || sizeInfo?.status === 'Partial'
    ? getFolderMeterFraction(sizeInfo.size)
    : 0;
});
const imageThumbnailMaxDimension = computed(() => {
  const longestSide = Math.max(previewSize.value.width, previewSize.value.height);

  return thumbnailFit.value === 'contain' ? longestSide : longestSide * PORTRAIT_PHOTO_RATIO;
});
// A thumbnail would have to unpack the file first.
const isInArchive = computed(() => isInsideArchive(props.entry.path));
const imagePreviewSrc = computed(() => {
  if (props.variant !== 'image' || !isPreviewInLoadRange.value || isInArchive.value) {
    return undefined;
  }

  return resolveImageDisplaySrc({
    entry: props.entry,
    preferOriginal: false,
    originalSrc: props.entry.is_online_only ? '' : getImageSrc(props.entry),
    maxDimension: imageThumbnailMaxDimension.value,
    getThumbnail: (entry, maxDimension) => ctx.getImageThumbnail(entry, maxDimension),
  });
});
const imagePreviewPlaceholderSrc = computed(() => {
  if (props.variant !== 'image' || !isPreviewInLoadRange.value || isInArchive.value) {
    return undefined;
  }

  return ctx.getImageThumbnailPlaceholder(props.entry, imageThumbnailMaxDimension.value);
});
const shouldShowImageFallback = computed(() => props.variant === 'image'
  && isPreviewInLoadRange.value
  && !imagePreviewSrc.value
  && (isInArchive.value || ctx.shouldShowImageThumbnailFallback(props.entry, imageThumbnailMaxDimension.value)));
const videoThumbnail = computed(() => {
  if (props.variant !== 'video' || !isPreviewInLoadRange.value || isInArchive.value) {
    return undefined;
  }

  return ctx.getVideoThumbnail(props.entry);
});
const shellThumbnail = computed(() => {
  if (props.variant !== 'other' || !isPreviewInLoadRange.value || isInArchive.value) {
    return undefined;
  }

  return ctx.getShellThumbnail(props.entry);
});
const fileThumbnail = computed(() => videoThumbnail.value ?? shellThumbnail.value);

function shouldLoadPreviewNearViewport(): boolean {
  return props.variant !== 'dir';
}

function disconnectPreviewIntersectionObserver(): void {
  previewIntersectionObserver?.disconnect();
  previewIntersectionObserver = null;
}

function markPreviewOutOfLoadRange(): void {
  if (!isPreviewInLoadRange.value) {
    return;
  }

  isPreviewInLoadRange.value = false;
  cancelPreviewThumbnail();
  cancelImagePreviewLoadFrame();
  cancelImagePreviewPlaceholderLoadFrame();
  loadedImagePreviewSrc.value = undefined;
  loadedImagePreviewPlaceholderSrc.value = undefined;
}

function handlePreviewIntersection(entries: IntersectionObserverEntry[]): void {
  if (entries.some(entry => entry.isIntersecting)) {
    if (!isPreviewInLoadRange.value) {
      isPreviewInLoadRange.value = true;
    }

    return;
  }

  markPreviewOutOfLoadRange();
}

function handleEntryKeydown(event: KeyboardEvent): void {
  if (event.code === 'Space') {
    event.preventDefault();
    return;
  }

  if (event.key === 'Enter' && event.altKey && platformStore.isWindows) {
    event.preventDefault();
    event.stopPropagation();

    const entriesForProperties = ctx.selectedEntries.value.length > 0
      ? [...ctx.selectedEntries.value]
      : [props.entry];

    void ctx.openProperties(entriesForProperties);
  }
}

function cancelImagePreviewLoadFrame(): void {
  if (
    imagePreviewLoadFrame !== null
    && typeof window !== 'undefined'
    && typeof window.cancelAnimationFrame === 'function'
  ) {
    window.cancelAnimationFrame(imagePreviewLoadFrame);
  }

  imagePreviewLoadFrame = null;
}

function cancelImagePreviewPlaceholderLoadFrame(): void {
  if (
    imagePreviewPlaceholderLoadFrame !== null
    && typeof window !== 'undefined'
    && typeof window.cancelAnimationFrame === 'function'
  ) {
    window.cancelAnimationFrame(imagePreviewPlaceholderLoadFrame);
  }

  imagePreviewPlaceholderLoadFrame = null;
}

function handleImagePreviewLoad(): void {
  const loadedSource = imagePreviewSrc.value;
  cancelImagePreviewLoadFrame();

  if (
    !motion.value.standard
    || !loadedSource
    || typeof window === 'undefined'
    || typeof window.requestAnimationFrame !== 'function'
  ) {
    loadedImagePreviewSrc.value = loadedSource;
    return;
  }

  imagePreviewLoadFrame = window.requestAnimationFrame(() => {
    imagePreviewLoadFrame = window.requestAnimationFrame(() => {
      loadedImagePreviewSrc.value = loadedSource;
      imagePreviewLoadFrame = null;
    });
  });
}

function handleImagePreviewPlaceholderLoad(): void {
  const loadedSource = imagePreviewPlaceholderSrc.value;
  cancelImagePreviewPlaceholderLoadFrame();

  if (
    !motion.value.standard
    || !loadedSource
    || typeof window === 'undefined'
    || typeof window.requestAnimationFrame !== 'function'
  ) {
    loadedImagePreviewPlaceholderSrc.value = loadedSource;
    return;
  }

  imagePreviewPlaceholderLoadFrame = window.requestAnimationFrame(() => {
    imagePreviewPlaceholderLoadFrame = window.requestAnimationFrame(() => {
      loadedImagePreviewPlaceholderSrc.value = loadedSource;
      imagePreviewPlaceholderLoadFrame = null;
    });
  });
}

function cancelPreviewThumbnail(): void {
  if (props.variant === 'image') {
    ctx.cancelImageThumbnail(props.entry, imageThumbnailMaxDimension.value);
  }
  else if (props.variant === 'video') {
    ctx.cancelVideoThumbnail(props.entry);
  }
  else if (props.variant === 'other') {
    ctx.cancelShellThumbnail(props.entry);
  }
}

function getDirSizeDisplay(entry: DirEntry): string | null {
  const itemCount = getDirItemCount(entry);
  const itemCountStr = itemCount !== null ? t('common.itemCount', { count: itemCount }) : null;
  const knownSize = getKnownDirSizeBytes(entry);

  if (knownSize !== null) {
    const sizeStr = formatBytes(knownSize);
    return itemCountStr ? `${itemCountStr} · ${sizeStr}` : sizeStr;
  }

  const sizeInfo = dirSizesStore.getSize(entry.path);

  if (!sizeInfo) {
    return itemCountStr || UNKNOWN_DIR_SIZE;
  }

  if (sizeInfo.status === 'Loading') {
    if (sizeInfo.size > 0) {
      const progressStr = formatBytes(sizeInfo.size);
      return itemCountStr ? `${itemCountStr} · ${progressStr}` : progressStr;
    }

    return itemCountStr || null;
  }

  const settledSize = getSettledDirSizeDisplay(sizeInfo);

  if (settledSize && settledSize.text !== UNKNOWN_DIR_SIZE) {
    return itemCountStr ? `${itemCountStr} · ${settledSize.text}` : settledSize.text;
  }

  return itemCountStr || UNKNOWN_DIR_SIZE;
}

const accessibleName = computed(() => getEntryAccessibleName({
  entry: props.entry,
  clipboardType: clipboardPathsMap.value.get(props.entry.path),
  size: props.entry.is_dir ? getDirSizeDisplay(props.entry) : formatBytes(props.entry.size),
  date: props.entry.modified_time > 0
    ? formatAbsoluteDateDisplay(props.entry.modified_time, userSettingsStore.userSettings.dateTime, locale.value)
    : '',
  translate: t,
}));

function getDirSizeHint(entry: DirEntry): string | undefined {
  const hint = getSettledDirSizeDisplay(dirSizesStore.getSize(entry.path))?.hint;
  return hint ? t(DIR_SIZE_HINT_MESSAGE_KEYS[hint]) : undefined;
}

function getDirItemCount(entry: DirEntry): number | null {
  return itemCountsStore.getItemCount(entry.path, ctx.showHiddenFiles.value) ?? entry.item_count;
}

function shouldShowSizeSkeleton(entry: DirEntry): boolean {
  const sizeInfo = dirSizesStore.getSize(entry.path);
  return !!(sizeInfo && sizeInfo.status === 'Loading' && sizeInfo.size === 0);
}

function isDirLoadingWithProgress(entry: DirEntry): boolean {
  const sizeInfo = dirSizesStore.getSize(entry.path);
  return dirSizesStore.isRefreshing(entry.path)
    || !!(sizeInfo && sizeInfo.status === 'Loading' && sizeInfo.size > 0);
}

onMounted(() => {
  if (!shouldLoadPreviewNearViewport()) {
    return;
  }

  if (typeof IntersectionObserver === 'undefined' || !previewRef.value) {
    isPreviewInLoadRange.value = true;
    return;
  }

  previewIntersectionObserver = new IntersectionObserver(handlePreviewIntersection, {
    rootMargin: '800px 0px',
    threshold: 0,
  });
  previewIntersectionObserver.observe(previewRef.value);
});

onBeforeUnmount(() => {
  cancelPreviewThumbnail();
  disconnectPreviewIntersectionObserver();
  cancelImagePreviewLoadFrame();
  cancelImagePreviewPlaceholderLoadFrame();
});

watch(imagePreviewSrc, () => {
  cancelImagePreviewLoadFrame();
  loadedImagePreviewSrc.value = undefined;
});

watch(imagePreviewPlaceholderSrc, () => {
  cancelImagePreviewPlaceholderLoadFrame();
  loadedImagePreviewPlaceholderSrc.value = undefined;
});
</script>

<template>
  <button
    type="button"
    role="option"
    :tabindex="ctx.tabStopPath.value === props.entry.path ? 0 : -1"
    :aria-selected="ctx.isEntrySelected(props.entry)"
    :aria-label="accessibleName"
    class="file-browser-grid-card"
    :class="[
      `file-browser-grid-card--${props.variant}`,
      {
        'file-browser-grid-card--hidden': props.entry.is_hidden,
        'file-browser-grid-card--dimmed': ctx.isEntryDimmed(props.entry),
        'file-browser-grid-card--thumbnail-contain': thumbnailFit === 'contain',
        'file-browser-grid-card--image': fileThumbnail,
        'file-browser-grid-card--icon-full': shouldShowImageFallback
          || ((props.variant === 'video' || props.variant === 'other') && !fileThumbnail),
        'file-browser-grid-card--folder-meter': showFolderMeter,
        'file-browser-grid-card--folder-meter-large': showFolderMeter && isFolderMeterLarge,
        'file-browser-grid-card--folder-meter-icon': showFolderMeterIcon,
      },
    ]"
    :data-entry-path="props.entry.path"
    :data-selected="ctx.isEntrySelected(props.entry) || undefined"
    :data-in-clipboard="clipboardPathsMap.has(props.entry.path) || undefined"
    :data-clipboard-type="clipboardPathsMap.get(props.entry.path) || undefined"
    :data-drop-target="(props.variant === 'dir' && !props.entry.trash_metadata) || undefined"
    @mousedown="ctx.onEntryMouseDown(props.entry, $event)"
    @mouseup="ctx.onEntryMouseUp(props.entry, $event)"
    @focus="ctx.handleEntryFocus(props.entry, $event)"
    @contextmenu="ctx.handleEntryContextMenu(props.entry)"
    @keydown="handleEntryKeydown"
  >
    <div class="file-browser-grid-card__overlay-container">
      <div class="file-browser-grid-card__overlay file-browser-grid-card__overlay--selected" />
      <div class="file-browser-grid-card__overlay file-browser-grid-card__overlay--clipboard" />
      <div class="file-browser-grid-card__overlay file-browser-grid-card__overlay--hover" />
    </div>

    <div
      ref="previewRef"
      class="file-browser-grid-card__preview"
    >
      <FileBrowserGridFolderMeter
        v-if="showFolderMeter"
        :fraction="folderMeterFraction"
        :sizing="isFolderSizing"
        :large="isFolderMeterLarge"
      />
      <FileBrowserEntryIcon
        v-else-if="props.variant === 'dir'"
        :entry="props.entry"
        :size="24"
        class="file-browser-grid-card__icon file-browser-grid-card__icon--folder"
      />
      <template v-else-if="props.variant === 'image'">
        <img
          v-if="imagePreviewPlaceholderSrc && !shouldShowImageFallback"
          :src="imagePreviewPlaceholderSrc"
          :alt="props.entry.name"
          class="file-browser-grid-card__image file-browser-grid-card__image--placeholder"
          :class="{
            'file-browser-grid-card__image--placeholder-loaded':
              loadedImagePreviewPlaceholderSrc === imagePreviewPlaceholderSrc,
          }"
          @load="handleImagePreviewPlaceholderLoad"
        >
        <img
          v-if="imagePreviewSrc"
          :src="imagePreviewSrc"
          :alt="props.entry.name"
          class="file-browser-grid-card__image file-browser-grid-card__image--final"
          :class="{ 'file-browser-grid-card__image--final-loaded': loadedImagePreviewSrc === imagePreviewSrc }"
          loading="lazy"
          @load="handleImagePreviewLoad"
        >
        <FileImageIcon
          v-if="shouldShowImageFallback"
          :size="48"
          class="file-browser-grid-card__icon"
        />
      </template>
      <img
        v-else-if="fileThumbnail"
        :src="fileThumbnail"
        :alt="props.entry.name"
        class="file-browser-grid-card__image animate-fade-in"
      >
      <FileVideoIcon
        v-else-if="props.variant === 'video'"
        :size="48"
        class="file-browser-grid-card__icon"
      />
      <FileBrowserEntryIcon
        v-else
        :entry="props.entry"
        :size="48"
        class="file-browser-grid-card__icon"
      />
    </div>

    <div
      class="file-browser-grid-card__info"
      :class="{
        'file-browser-grid-card__info--overlay': props.variant === 'image' || props.variant === 'video' || shellThumbnail,
        'file-browser-grid-card__info--bottom': props.variant === 'other' && !shellThumbnail,
      }"
    >
      <FileBrowserEntryIcon
        v-if="showFolderMeterIcon"
        :entry="props.entry"
        :size="24"
        class="file-browser-grid-card__icon file-browser-grid-card__icon--folder file-browser-grid-card__folder-meter-icon"
      />
      <span class="file-browser-grid-card__name"><bdi>{{ entry.name }}</bdi></span>
      <div class="file-browser-grid-card__meta">
        <LoaderCircleIcon
          v-if="props.variant === 'dir' && !showFolderMeter && isDirLoadingWithProgress(props.entry)"
          :size="12"
          class="file-browser-grid-card__spinner"
        />
        <span
          v-if="props.variant === 'dir'"
          class="file-browser-grid-card__size"
          :title="getDirSizeHint(props.entry)"
        >
          <template v-if="getDirSizeDisplay(props.entry)">{{ getDirSizeDisplay(props.entry) }}</template>
          <template v-else-if="!showFolderMeter && shouldShowSizeSkeleton(props.entry)">
            <span
              v-if="getDirItemCount(props.entry) !== null"
              class="file-browser-grid-card__separator"
            />
            <Skeleton class="file-browser-grid-card__size-skeleton" />
          </template>
        </span>
        <template v-else>
          <span
            v-if="props.variant === 'other'"
            class="file-browser-grid-card__type"
          >{{ props.entry.ext?.toUpperCase() || t('common.file') }}</span>
          <span
            v-else-if="props.variant === 'video'"
            class="file-browser-grid-card__type"
          >{{ t('common.video') }}</span>
          <span
            v-else
            class="file-browser-grid-card__type"
          >{{ props.entry.ext?.toUpperCase() }}</span>
          <span class="file-browser-grid-card__size">{{ formatBytes(props.entry.size) }}</span>
          <FileBrowserOnlineOnlyIcon v-if="props.entry.is_online_only" />
        </template>
      </div>
    </div>
  </button>
</template>

<style scoped>
.file-browser-grid-card {
  position: relative;
  display: flex;
  overflow: hidden;
  height: var(--navigator-grid-view-entry-height);
  flex-direction: column;
  border: 1px solid hsl(var(--border));
  border-radius: 8px;
  background: hsl(var(--background-2));
  contain-intrinsic-size: auto var(--navigator-grid-view-entry-height);
  content-visibility: auto;
  cursor: default;
  scroll-margin-top: calc(var(--file-browser-grid-section-header-height) + 8px);
  text-align: start;
  user-select: none;
}

.file-browser-grid-card:focus-visible {
  outline: none;
}

.file-browser-grid-card--hidden {
  opacity: 0.5;
}

.file-browser-grid-card--dimmed {
  opacity: 0.4;
}

.file-browser-grid-card--dir {
  height: var(--navigator-grid-view-dir-entry-height);
  flex-direction: row;
  align-items: center;
  padding: 8px 12px;
  contain-intrinsic-size: auto var(--navigator-grid-view-dir-entry-height);
  gap: 10px;
}

.file-browser-grid-card--dir .file-browser-grid-card__preview {
  position: relative;
  z-index: 1;
  display: flex;
  width: auto;
  height: auto;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
}

.file-browser-grid-card--dir .file-browser-grid-card__info {
  position: relative;
  z-index: 1;
  overflow: hidden;
  min-width: 0;
  flex: 1;
}

.file-browser-grid-card--folder-meter {
  --folder-meter-tab-height: 6px;
  --folder-meter-radius: 9px;

  padding: 0;
  border: 0;
  border-radius: 0;
  background: transparent;
}

.file-browser-grid-card--folder-meter-large {
  --folder-meter-tab-height: 12px;
  --folder-meter-radius: 12px;
}

.file-browser-grid-card--folder-meter .file-browser-grid-card__preview {
  position: static;
}

.file-browser-grid-card--folder-meter .file-browser-grid-card__info {
  position: absolute;
  justify-content: center;
  inset: var(--folder-meter-tab-height) 28px 0 12px;
}

.file-browser-grid-card--folder-meter-large .file-browser-grid-card__info {
  justify-content: flex-start;
  inset: calc(var(--folder-meter-tab-height) + 11px) 14px auto;
}

.file-browser-grid-card--folder-meter-icon .file-browser-grid-card__info {
  display: grid;
  align-content: center;
  gap: 2px 8px;
  grid-template-columns: auto minmax(0, 1fr);
}

.file-browser-grid-card--folder-meter-icon.file-browser-grid-card--folder-meter-large .file-browser-grid-card__info {
  align-content: start;
}

.file-browser-grid-card__folder-meter-icon {
  flex-shrink: 0;
  align-self: center;
  grid-row: 1 / span 2;
}

.file-browser-grid-card--folder-meter-large .file-browser-grid-card__name {
  height: 20px;
  font-size: 14px;
  font-weight: 600;
  line-height: 20px;
}

.file-browser-grid-card--folder-meter .file-browser-grid-card__overlay-container {
  top: var(--folder-meter-tab-height);
}

.file-browser-grid-card--folder-meter .file-browser-grid-card__overlay {
  border-radius: 0 var(--folder-meter-radius) var(--folder-meter-radius) var(--folder-meter-radius);
}

.file-browser-grid-card--image,
.file-browser-grid-card--video,
.file-browser-grid-card--other {
  height: var(--navigator-grid-view-entry-height);
}

.file-browser-grid-card__preview {
  position: relative;
  z-index: 1;
  display: flex;
  width: 100%;
  height: 100%;
  align-items: center;
  justify-content: center;
}

.file-browser-grid-card__image {
  position: absolute;
  width: 100%;
  height: 100%;
  inset: 0;
  object-fit: cover;
  pointer-events: none;
}

.file-browser-grid-card__image--placeholder {
  z-index: 1;
  filter: blur(12px);
  opacity: 0;
  transition: opacity var(--motion-standard) var(--motion-ease);
}

.file-browser-grid-card__image--placeholder-loaded {
  opacity: 0.5;
}

.file-browser-grid-card__image--final {
  z-index: 2;
  opacity: 0;
  transition: opacity var(--motion-standard) var(--motion-ease);
}

.file-browser-grid-card__image--final-loaded {
  opacity: 1;
}

.file-browser-grid-card--thumbnail-contain .file-browser-grid-card__image {
  object-fit: contain;
}

.file-browser-grid-card--thumbnail-contain .file-browser-grid-card__image--placeholder:has(+ .file-browser-grid-card__image--final-loaded) {
  opacity: 0;
}

.file-browser-grid-card__icon {
  color: hsl(var(--muted-foreground));
}

.file-browser-grid-card__icon--folder {
  color: hsl(var(--primary));
}

.file-browser-grid-card__info {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.file-browser-grid-card__info--overlay {
  position: absolute;
  z-index: 2;
  bottom: 0;
  padding: 8px 10px;
  background: linear-gradient(to top, hsl(0deg 0% 0% / 80%) 0%, transparent 100%);
  color: white;
  inset-inline: 0;
}

.file-browser-grid-card--other .file-browser-grid-card__info--bottom {
  position: absolute;
  z-index: 2;
  bottom: 0;
  padding: 8px 10px;
  color: hsl(var(--foreground));
  inset-inline: 0;
}

.file-browser-grid-card--icon-full .file-browser-grid-card__preview {
  position: absolute;
  width: 100%;
  height: 100%;
  align-items: flex-start;
  justify-content: flex-start;
  background-color: transparent;
  inset: 0;
}

.file-browser-grid-card--icon-full .file-browser-grid-card__icon {
  width: 48px;
  height: 48px;
  margin: 8px;
}

.file-browser-grid-card__name {
  overflow: hidden;
  height: 18px;
  flex-shrink: 0;
  font-size: 13px;
  font-weight: 500;
  line-height: 18px;
  overflow-wrap: break-word;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-browser-grid-card__meta {
  display: flex;
  height: 16px;
  flex-shrink: 0;
  align-items: center;
  font-size: 11px;
  gap: 6px;
  line-height: 16px;
  opacity: 0.8;
}

.file-browser-grid-card--dir .file-browser-grid-card__meta {
  color: hsl(var(--muted-foreground));
  opacity: 1;
}

.file-browser-grid-card__spinner {
  flex-shrink: 0;
  animation: file-browser-grid-card-spin 1s linear infinite;
  color: hsl(var(--muted-foreground));
}

@keyframes file-browser-grid-card-spin {
  from {
    transform: rotate(0deg);
  }

  to {
    transform: rotate(360deg);
  }
}

.file-browser-grid-card__size {
  display: inline-flex;
  align-items: center;
}

.file-browser-grid-card__separator::after {
  content: ' · ';
}

.file-browser-grid-card__size-skeleton {
  width: 40px;
  height: 11px;
}

.file-browser-grid-card__overlay-container {
  position: absolute;
  z-index: 3;
  inset: 0;
  pointer-events: none;
}

.file-browser-grid-card__overlay {
  position: absolute;
  border-radius: 7px;
  inset: 0;
  pointer-events: none;
}

.file-browser-grid-card__overlay--selected {
  background-color: hsl(var(--primary) / 20%);
  box-shadow: inset 0 0 0 2px hsl(var(--primary) / 60%);
  opacity: 0;
}

.file-browser-grid-card[data-selected] .file-browser-grid-card__overlay--selected {
  opacity: 1;
}

.file-browser-grid-card[data-in-clipboard] .file-browser-grid-card__overlay--selected {
  opacity: 0;
}

.file-browser-grid-card--image[data-selected] .file-browser-grid-card__overlay--selected {
  background-color: hsl(var(--primary) / 50%);
}

.file-browser-grid-card__overlay--clipboard {
  opacity: 0;
}

.file-browser-grid-card[data-in-clipboard][data-clipboard-type="copy"] .file-browser-grid-card__overlay--clipboard {
  background-color: hsl(var(--success) / 6%);
  box-shadow: inset 0 0 0 2px hsl(var(--success) / 40%);
  opacity: 1;
}

.file-browser-grid-card[data-in-clipboard][data-clipboard-type="move"] .file-browser-grid-card__overlay--clipboard {
  background-color: hsl(var(--dangerous) / 6%);
  box-shadow: inset 0 0 0 2px hsl(var(--dangerous) / 40%);
  opacity: 1;
}

.file-browser-grid-card[data-selected][data-in-clipboard][data-clipboard-type="copy"] .file-browser-grid-card__overlay--clipboard {
  background-color: hsl(var(--success) / 10%);
  box-shadow: inset 0 0 0 2px hsl(var(--success) / 60%);
  opacity: 1;
}

.file-browser-grid-card[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-grid-card__overlay--clipboard {
  background-color: hsl(var(--dangerous) / 10%);
  box-shadow: inset 0 0 0 2px hsl(var(--dangerous) / 60%);
  opacity: 1;
}

.file-browser-grid-card[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-grid-card__name,
.file-browser-grid-card[data-selected][data-in-clipboard][data-clipboard-type="move"] .file-browser-grid-card__meta {
  color: hsl(var(--dangerous));
}

.file-browser-grid-card[data-in-clipboard][data-clipboard-type="copy"] .file-browser-grid-card__name,
.file-browser-grid-card[data-in-clipboard][data-clipboard-type="copy"] .file-browser-grid-card__meta {
  color: hsl(var(--success));
}

.file-browser-grid-card[data-in-clipboard][data-clipboard-type="move"] .file-browser-grid-card__name,
.file-browser-grid-card[data-in-clipboard][data-clipboard-type="move"] .file-browser-grid-card__meta {
  color: hsl(var(--dangerous));
}

.file-browser-grid-card--image[data-in-clipboard][data-clipboard-type="copy"] .file-browser-grid-card__overlay--clipboard {
  background-color: hsl(var(--success) / 15%);
  opacity: 1;
}

.file-browser-grid-card--image[data-in-clipboard][data-clipboard-type="move"] .file-browser-grid-card__overlay--clipboard {
  background-color: hsl(var(--dangerous) / 15%);
  opacity: 1;
}

.file-browser-grid-card__overlay--hover {
  background-color: hsl(var(--foreground) / 5%);
  opacity: 0;
  transition: opacity var(--hover-transition-duration-out) var(--hover-transition-easing-out);
}

.file-browser-grid-card:hover .file-browser-grid-card__overlay--hover {
  opacity: 1;
  transition: opacity var(--hover-transition-duration-in);
}

.file-browser-grid-card[data-drag-over] .file-browser-grid-card__overlay--hover {
  background-color: var(--drop-target-background);
  opacity: 1;
  outline: var(--drop-target-outline);
  outline-offset: var(--drop-target-outline-offset);
  transition: opacity var(--hover-transition-duration-in);
}
</style>
