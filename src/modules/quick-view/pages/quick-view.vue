<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import {
  ref, computed, onMounted, onUnmounted, watch, nextTick,
  type ComponentPublicInstance,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { emitTo, listen, type UnlistenFn } from '@tauri-apps/api/event';
import {
  Loader2Icon,
  FileWarningIcon,
  FileImageIcon,
  FileTextIcon,
  Music2Icon,
  SaveIcon,
  Undo2Icon,
  VideoIcon,
} from '@lucide/vue';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Button } from '@/components/ui/button';
import { toast } from '@/components/ui/toaster';
import {
  determineFileType,
  getFileName,
  getFileExtension,
  getQuickViewDisplayUrl,
  isHttpOrHttpsUrl,
  fetchQuickViewSiblingPathsFromDisk,
  QUICK_VIEW_DISPLAYED_PATH_CHANGED_EVENT,
  QUICK_VIEW_LOAD_FILE_EVENT,
  type QuickViewFileType,
} from '@/stores/runtime/quick-view';
import {
  decodeTextFileBytesWithEncoding,
  encodeTextFileBytes,
  type TextFileSourceEncoding,
} from '@/utils/decode-text-file-bytes';
import { rewriteMarkdownAssetUrls } from '@/utils/readme-relative-urls';
import { renderMarkdownToSafeHtml } from '@/utils/safe-markdown';
import type { DirContents, DirEntry } from '@/types/dir-entry';
import { getParentDirectory } from '@/utils/normalize-path';
import {
  buildAuxiliaryWindowReadyPayload,
  QUICK_VIEW_WINDOW_READY_EVENT,
  releaseAuxiliaryWindow,
} from '@/utils/auxiliary-windows';
import { useImageThumbnails } from '@/modules/navigator/components/file-browser/composables/use-image-thumbnails';
import { useHorizontalFixedVirtualList } from '@/composables/use-horizontal-fixed-virtual-list';
import QuickViewBar from '@/modules/quick-view/components/quick-view-bar.vue';
import QuickViewImage from '@/modules/quick-view/components/quick-view-image.vue';
import { useConvertedImageView } from '@/modules/quick-view/composables/use-converted-image-view';
import { useImageView } from '@/modules/quick-view/composables/use-image-view';
import { isRawImageExtension } from '@/modules/navigator/utils/resolve-image-display-src';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { toggleCurrentWindowFullscreen } from '@/utils/window-fullscreen';

const { t } = useI18n();
const userSettingsStore = useUserSettingsStore();
const imageView = useImageView();
const isFullscreen = ref(false);

const QUICK_VIEW_TEXT_PREVIEW_MAX_BYTES = 4 * 1024 * 1024;
const OPAQUE_IMAGE_EXTENSIONS = new Set(['jpg', 'jpeg', 'bmp']);

const currentFilePath = ref<string | null>(null);
const resolvedSiblingPaths = ref<string[]>([]);
const siblingPathsProvidedByMain = ref(false);

const stripThumbnails = useImageThumbnails();
const stripDirEntryByPath = ref<Record<string, DirEntry>>({});
let stripEntryLoadToken = 0;
let stripThumbnailParentKey: string | null = null;
let stripVirtualThumbRangePrevious: {
  start: number;
  end: number;
} = {
  start: 0,
  end: 0,
};

const isLoading = ref(true);
const stripScrollAreaRef = ref<InstanceType<typeof ScrollArea> | null>(null);
const stripScrollViewportRef = ref<HTMLElement | null>(null);

function uniqueSiblingPaths(paths: string[]): string[] {
  return Array.from(new Set(paths));
}

function syncQuickViewStripViewportRef() {
  const instance = stripScrollAreaRef.value as unknown as ComponentPublicInstance | null;
  const rawElement = instance && '$el' in instance ? instance.$el : null;
  const root = rawElement instanceof HTMLElement ? rawElement : null;
  stripScrollViewportRef.value = root?.querySelector<HTMLElement>('.sigma-ui-scroll-area__viewport') ?? null;
}

watch([stripScrollAreaRef, () => resolvedSiblingPaths.value.length], () => {
  void nextTick(syncQuickViewStripViewportRef);
}, { immediate: true });

const pdfIframeRef = ref<HTMLIFrameElement | null>(null);
const textEditorRef = ref<HTMLTextAreaElement | null>(null);
const textEditorValue = ref('');
const textSavedBaseline = ref('');
const textSourceEncoding = ref<TextFileSourceEncoding>('utf8');
const textSaveRoundTripSafe = ref(true);
const textWasTruncated = ref(false);
const textPreviewError = ref<string | null>(null);
const textPreviewLoading = ref(false);
const textSaveInProgress = ref(false);
let textPreviewRequestId = 0;
let markdownPreviewRequestId = 0;
let unlistenLoadFile: UnlistenFn | null = null;
let unlistenCloseRequested: UnlistenFn | null = null;

watch(
  resolvedSiblingPaths,
  async (paths) => {
    const loadToken = ++stripEntryLoadToken;

    if (paths.length === 0) {
      stripDirEntryByPath.value = {};
      stripThumbnailParentKey = null;
      stripThumbnails.clearThumbnails();
      return;
    }

    const localPaths = paths.filter(pathItem => !isHttpOrHttpsUrl(pathItem));
    const parentDirs = [...new Set(
      localPaths
        .map(pathItem => getParentDirectory(pathItem))
        .filter((directory): directory is string => Boolean(directory)),
    )].sort();

    const nextParentKey = parentDirs.join('\0');

    if (nextParentKey !== stripThumbnailParentKey) {
      stripThumbnailParentKey = nextParentKey;
      stripThumbnails.clearThumbnails();
      stripVirtualThumbRangePrevious = {
        start: 0,
        end: 0,
      };
    }

    const nextMap: Record<string, DirEntry> = {};
    const pathSet = new Set(paths);

    try {
      for (const parentDir of parentDirs) {
        const contents = await invoke<DirContents>('read_dir', { path: parentDir });

        if (loadToken !== stripEntryLoadToken) {
          return;
        }

        for (const entry of contents.entries) {
          if (entry.is_file && pathSet.has(entry.path)) {
            nextMap[entry.path] = entry;
          }
        }
      }
    }
    catch {
      if (loadToken !== stripEntryLoadToken) {
        return;
      }

      stripDirEntryByPath.value = {};
      stripThumbnailParentKey = null;
      stripThumbnails.clearThumbnails();
      stripVirtualThumbRangePrevious = {
        start: 0,
        end: 0,
      };
      return;
    }

    if (loadToken !== stripEntryLoadToken) {
      return;
    }

    stripDirEntryByPath.value = nextMap;
  },
  { immediate: true },
);

interface PendingTextState {
  text: string;
  baseline: string;
  encoding: TextFileSourceEncoding;
  truncated: boolean;
  saveRoundTripSafe: boolean;
}

interface ReadTextPreviewResult {
  bytes: number[];
  truncated: boolean;
}

interface MarkdownSplitViewports {
  source: HTMLElement;
  preview: HTMLElement;
}

const pendingTextEdits = ref<Record<string, PendingTextState>>({});

const markdownSplitSourcePane = ref<HTMLElement | null>(null);
const markdownSplitPreviewPane = ref<HTMLElement | null>(null);
const plainTextScrollPane = ref<HTMLElement | null>(null);

let markdownScrollSyncLock = false;
let markdownScrollSyncTeardown: (() => void) | null = null;

const fileType = computed((): QuickViewFileType => {
  if (!currentFilePath.value) return 'unsupported';
  return determineFileType(currentFilePath.value);
});

const fileName = computed((): string => {
  if (!currentFilePath.value) return '';
  return getFileName(currentFilePath.value);
});

const fileAssetUrl = computed((): string => {
  if (!currentFilePath.value) return '';
  return getQuickViewDisplayUrl(currentFilePath.value);
});

const {
  isConvertedImage,
  viewSrc: convertedImageViewSrc,
  isLoading: isConvertedImageViewLoading,
  hasFailed: hasConvertedImageViewFailed,
} = useConvertedImageView(currentFilePath);

const imageSrc = computed((): string => {
  return isConvertedImage.value ? convertedImageViewSrc.value : fileAssetUrl.value;
});

const failedImageSrc = ref('');
const hasImageFailed = computed(() =>
  hasConvertedImageViewFailed.value || Boolean(imageSrc.value && failedImageSrc.value === imageSrc.value),
);

const imageExtension = computed(() => currentFilePath.value ? getFileExtension(currentFilePath.value) : '');
const isRawImage = computed(() => isRawImageExtension(imageExtension.value));
const canImageBeTransparent = computed(
  () => !isRawImage.value && !OPAQUE_IMAGE_EXTENSIONS.has(imageExtension.value),
);

const filePixelSize = computed(() => {
  const isPreviewOrVector = isRawImage.value || imageExtension.value === 'svg';

  return isPreviewOrVector ? null : imageView.imageSize.value;
});

const fileSize = computed(() => {
  return currentFilePath.value ? stripDirEntryByPath.value[currentFilePath.value]?.size ?? null : null;
});

const fileIndex = computed(() => {
  return currentFilePath.value ? resolvedSiblingPaths.value.indexOf(currentFilePath.value) : -1;
});

const isStripVisible = computed(() => userSettingsStore.userSettings.quickView.showFileStrip);

function toggleStrip() {
  void userSettingsStore.set('quickView.showFileStrip', !isStripVisible.value);
}

async function syncFullscreenState() {
  isFullscreen.value = await getCurrentWindow().isFullscreen();
}

async function toggleFullscreen() {
  isFullscreen.value = await toggleCurrentWindowFullscreen();
}

const textIsDirty = computed(() => {
  if (!currentFilePath.value || determineFileType(currentFilePath.value) !== 'text') {
    return false;
  }

  return textEditorValue.value !== textSavedBaseline.value;
});

const canSaveText = computed(() => {
  if (!currentFilePath.value || determineFileType(currentFilePath.value) !== 'text') {
    return false;
  }

  if (
    textPreviewLoading.value
    || textPreviewError.value
    || textWasTruncated.value
    || !textSaveRoundTripSafe.value
    || textSaveInProgress.value
  ) {
    return false;
  }

  return textIsDirty.value;
});

const textEditorReadOnly = computed(() => textWasTruncated.value || !textSaveRoundTripSafe.value);

const isMarkdownQuickView = computed(() => {
  if (!currentFilePath.value) {
    return false;
  }

  return getFileExtension(currentFilePath.value) === 'md';
});

const markdownPreviewHtml = ref('');

watch(
  [textEditorValue, currentFilePath, isMarkdownQuickView, textPreviewLoading],
  async () => {
    if (!isMarkdownQuickView.value || textPreviewLoading.value) {
      markdownPreviewHtml.value = '';
      return;
    }

    const markdownPath = currentFilePath.value;

    if (!markdownPath || isHttpOrHttpsUrl(markdownPath)) {
      markdownPreviewHtml.value = renderMarkdownToSafeHtml(textEditorValue.value);
      return;
    }

    const requestId = ++markdownPreviewRequestId;
    const baseHtml = renderMarkdownToSafeHtml(textEditorValue.value);

    try {
      const rewritten = await rewriteMarkdownAssetUrls(baseHtml, {
        kind: 'localMarkdownFile',
        markdownFilePath: markdownPath,
      });

      if (requestId !== markdownPreviewRequestId) {
        return;
      }

      markdownPreviewHtml.value = rewritten;
    }
    catch {
      if (requestId !== markdownPreviewRequestId) {
        return;
      }

      markdownPreviewHtml.value = baseHtml;
    }
  },
  { immediate: true },
);

function thumbStripKind(path: string): 'image' | 'video' | 'audio' | 'document' {
  const type = determineFileType(path);

  if (type === 'image' || type === 'video' || type === 'audio') {
    return type;
  }

  return 'document';
}

const thumbsWithKind = computed(() =>
  resolvedSiblingPaths.value.map(path => ({
    path,
    kind: thumbStripKind(path),
    hasUnsavedBadge: Boolean(pendingTextEdits.value[path])
      || (path === currentFilePath.value && textIsDirty.value),
  })),
);

function quickViewStripImageSrc(path: string): string | undefined {
  if (determineFileType(path) !== 'image') {
    return undefined;
  }

  if (isHttpOrHttpsUrl(path) || getFileExtension(path) === 'svg') {
    return getQuickViewDisplayUrl(path);
  }

  void stripThumbnails.imageThumbnails.value;

  const entry = stripDirEntryByPath.value[path];

  if (!entry) {
    return undefined;
  }

  return stripThumbnails.getImageThumbnail(entry);
}

function quickViewStripImageShowsSpinner(path: string): boolean {
  if (determineFileType(path) !== 'image') {
    return false;
  }

  if (isHttpOrHttpsUrl(path) || getFileExtension(path) === 'svg') {
    return false;
  }

  void stripThumbnails.imageThumbnails.value;

  const entry = stripDirEntryByPath.value[path];

  if (!entry) {
    return true;
  }

  const readySrc = stripThumbnails.getImageThumbnail(entry);

  if (readySrc) {
    return false;
  }

  return !stripThumbnails.shouldShowImageThumbnailFallback(entry);
}

function cancelQuickViewStripThumbnailForSiblingIndex(entryIndex: number) {
  const paths = resolvedSiblingPaths.value;

  if (entryIndex < 0 || entryIndex >= paths.length) {
    return;
  }

  cancelQuickViewStripThumbnailForPath(paths[entryIndex]);
}

function cancelQuickViewStripThumbnailForPath(path: string | undefined) {
  if (!path) {
    return;
  }

  if (determineFileType(path) !== 'image' || isHttpOrHttpsUrl(path)) {
    return;
  }

  if (getFileExtension(path) === 'svg') {
    return;
  }

  const entry = stripDirEntryByPath.value[path];

  if (entry) {
    stripThumbnails.cancelImageThumbnail(entry);
  }
}

const QUICK_VIEW_STRIP_THUMB_WIDTH = 48;
const QUICK_VIEW_STRIP_THUMB_GAP = 6;

const stripVirtualItemCount = computed(() => resolvedSiblingPaths.value.length);

const stripVirtual = useHorizontalFixedVirtualList({
  itemCount: stripVirtualItemCount,
  itemWidthPx: QUICK_VIEW_STRIP_THUMB_WIDTH,
  itemGapPx: QUICK_VIEW_STRIP_THUMB_GAP,
  viewportRef: stripScrollViewportRef,
});

const stripVirtualTotalWidthPx = stripVirtual.totalWidthPx;
const stripVirtualRowLeftPx = stripVirtual.rowAbsoluteLeftPx;

const stripVirtualVisibleThumbs = computed(() => {
  const { start, end } = stripVirtual.visibleRange.value;
  return thumbsWithKind.value.slice(start, end);
});

watch(
  () => ({
    paths: resolvedSiblingPaths.value,
    start: stripVirtual.visibleRange.value.start,
    end: stripVirtual.visibleRange.value.end,
  }),
  (next, previous) => {
    if (next.paths.length === 0) {
      stripVirtualThumbRangePrevious = {
        start: 0,
        end: 0,
      };
      return;
    }

    const pathsChanged = !previous || next.paths !== previous.paths;

    const { start: rangeStart, end: rangeEnd } = next;
    const { start: previousStart, end: previousEnd } = stripVirtualThumbRangePrevious;
    const nextVisiblePaths = pathsChanged ? new Set(next.paths.slice(rangeStart, rangeEnd)) : null;

    for (let entryIndex = previousStart; entryIndex < previousEnd; entryIndex += 1) {
      const previousPath = previous?.paths[entryIndex];
      const shouldCancel = pathsChanged
        ? !nextVisiblePaths?.has(previousPath ?? '')
        : entryIndex < rangeStart || entryIndex >= rangeEnd;

      if (shouldCancel) {
        if (pathsChanged) {
          cancelQuickViewStripThumbnailForPath(previousPath);
          continue;
        }

        cancelQuickViewStripThumbnailForSiblingIndex(entryIndex);
      }
    }

    stripVirtualThumbRangePrevious = {
      start: rangeStart,
      end: rangeEnd,
    };
  },
  { flush: 'post' },
);

function getScrollViewportFromPane(pane: HTMLElement | null): HTMLElement | null {
  return pane?.querySelector('.sigma-ui-scroll-area__viewport') ?? null;
}

function getTextEditorScrollViewport(): HTMLElement | null {
  if (isMarkdownQuickView.value) {
    return getScrollViewportFromPane(markdownSplitSourcePane.value);
  }

  return getScrollViewportFromPane(plainTextScrollPane.value);
}

function clampScrollTop(viewport: HTMLElement, scrollTop: number): number {
  const maxScroll = Math.max(0, viewport.scrollHeight - viewport.clientHeight);

  return Math.min(Math.max(0, scrollTop), maxScroll);
}

function getMarkdownSplitViewports(): MarkdownSplitViewports | null {
  const sourceViewport = getScrollViewportFromPane(markdownSplitSourcePane.value);
  const previewViewport = getScrollViewportFromPane(markdownSplitPreviewPane.value);

  if (!sourceViewport || !previewViewport) {
    return null;
  }

  return {
    source: sourceViewport,
    preview: previewViewport,
  };
}

function syncMarkdownPreviewToSourceRatio() {
  if (markdownScrollSyncLock) {
    return;
  }

  const viewports = getMarkdownSplitViewports();

  if (!viewports) {
    return;
  }

  const { source: sourceViewport, preview: previewViewport } = viewports;
  const sourceRange = sourceViewport.scrollHeight - sourceViewport.clientHeight;
  const previewRange = previewViewport.scrollHeight - previewViewport.clientHeight;

  if (previewRange <= 0) {
    return;
  }

  const ratio = sourceRange > 0 ? sourceViewport.scrollTop / sourceRange : 0;
  const nextPreviewTop = ratio * previewRange;

  if (Math.abs(previewViewport.scrollTop - nextPreviewTop) < 0.5) {
    return;
  }

  markdownScrollSyncLock = true;
  previewViewport.scrollTop = nextPreviewTop;
  queueMicrotask(() => {
    markdownScrollSyncLock = false;
  });
}

function syncMarkdownSourceToPreviewRatio() {
  if (markdownScrollSyncLock) {
    return;
  }

  const viewports = getMarkdownSplitViewports();

  if (!viewports) {
    return;
  }

  const { source: sourceViewport, preview: previewViewport } = viewports;
  const sourceRange = sourceViewport.scrollHeight - sourceViewport.clientHeight;
  const previewRange = previewViewport.scrollHeight - previewViewport.clientHeight;

  if (sourceRange <= 0) {
    return;
  }

  const ratio = previewRange > 0 ? previewViewport.scrollTop / previewRange : 0;
  const nextSourceTop = ratio * sourceRange;

  if (Math.abs(sourceViewport.scrollTop - nextSourceTop) < 0.5) {
    return;
  }

  markdownScrollSyncLock = true;
  sourceViewport.scrollTop = nextSourceTop;
  queueMicrotask(() => {
    markdownScrollSyncLock = false;
  });
}

function teardownMarkdownScrollSync() {
  markdownScrollSyncTeardown?.();
  markdownScrollSyncTeardown = null;
}

function setupMarkdownScrollSync(): (() => void) | null {
  const sourceViewport = getScrollViewportFromPane(markdownSplitSourcePane.value);
  const previewViewport = getScrollViewportFromPane(markdownSplitPreviewPane.value);

  if (!sourceViewport || !previewViewport) {
    return null;
  }

  function onSourceScroll() {
    syncMarkdownPreviewToSourceRatio();
  }

  function onPreviewScroll() {
    syncMarkdownSourceToPreviewRatio();
  }

  sourceViewport.addEventListener('scroll', onSourceScroll, { passive: true });
  previewViewport.addEventListener('scroll', onPreviewScroll, { passive: true });

  const resizeObserver = new ResizeObserver(() => {
    syncMarkdownPreviewToSourceRatio();
  });

  resizeObserver.observe(sourceViewport);
  resizeObserver.observe(previewViewport);

  return () => {
    sourceViewport.removeEventListener('scroll', onSourceScroll);
    previewViewport.removeEventListener('scroll', onPreviewScroll);
    resizeObserver.disconnect();
  };
}

function syncTextEditorScrollHeight() {
  const element = textEditorRef.value;

  if (!element) {
    return;
  }

  element.style.height = 'auto';
  element.style.height = `${element.scrollHeight}px`;
}

function onTextEditorInput() {
  const viewport = getTextEditorScrollViewport();
  const scrollTopBefore = viewport?.scrollTop ?? 0;

  syncTextEditorScrollHeight();

  if (!viewport) {
    return;
  }

  const textScrollViewport: HTMLElement = viewport;

  function restoreScrollPosition() {
    textScrollViewport.scrollTop = clampScrollTop(textScrollViewport, scrollTopBefore);
  }

  void nextTick(() => {
    restoreScrollPosition();
    requestAnimationFrame(() => {
      restoreScrollPosition();
      requestAnimationFrame(restoreScrollPosition);
    });
  });
}

function isEditableKeyboardTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) {
    return false;
  }

  if (target.isContentEditable) {
    return true;
  }

  const tag = target.tagName;
  return tag === 'TEXTAREA' || tag === 'INPUT' || tag === 'SELECT';
}

function resetQuickViewWindowState(shouldNotifyMainWindow = true) {
  pendingTextEdits.value = {};
  currentFilePath.value = null;
  resolvedSiblingPaths.value = [];
  siblingPathsProvidedByMain.value = false;

  if (shouldNotifyMainWindow) {
    void emitTo(
      {
        kind: 'WebviewWindow',
        label: 'main',
      },
      QUICK_VIEW_DISPLAYED_PATH_CHANGED_EVENT,
      { path: null },
    );
  }
}

async function closeWindow() {
  resetQuickViewWindowState(true);
  await nextTick();

  await releaseAuxiliaryWindow('quick-view');
}

async function setQuickViewWindowTitle(path: string) {
  const quickWindow = getCurrentWindow();
  await quickWindow.setTitle(`Sigma File Manager | Quick View - ${getFileName(path)}`);
}

async function ensureResolvedSiblingPaths(): Promise<string[]> {
  if (!currentFilePath.value) {
    return [];
  }

  let paths = resolvedSiblingPaths.value;

  if (paths.length <= 1 && !siblingPathsProvidedByMain.value) {
    paths = await fetchQuickViewSiblingPathsFromDisk(currentFilePath.value);
    paths = uniqueSiblingPaths(paths);
    resolvedSiblingPaths.value = paths;
  }

  return paths;
}

function stashCurrentTextIfDirty() {
  const path = currentFilePath.value;

  if (!path || determineFileType(path) !== 'text') {
    return;
  }

  if (textPreviewLoading.value || textPreviewError.value) {
    return;
  }

  if (textEditorValue.value === textSavedBaseline.value) {
    return;
  }

  pendingTextEdits.value = {
    ...pendingTextEdits.value,
    [path]: {
      text: textEditorValue.value,
      baseline: textSavedBaseline.value,
      encoding: textSourceEncoding.value,
      truncated: textWasTruncated.value,
      saveRoundTripSafe: textSaveRoundTripSafe.value,
    },
  };
}

function removePendingEditForPath(path: string) {
  if (!pendingTextEdits.value[path]) {
    return;
  }

  const next = { ...pendingTextEdits.value };
  delete next[path];
  pendingTextEdits.value = next;
}

async function selectPath(path: string) {
  if (path === currentFilePath.value) {
    return;
  }

  stashCurrentTextIfDirty();

  currentFilePath.value = path;
  await setQuickViewWindowTitle(path);
  void emitTo(
    {
      kind: 'WebviewWindow',
      label: 'main',
    },
    QUICK_VIEW_DISPLAYED_PATH_CHANGED_EVENT,
    { path },
  );
}

async function loadTextPreview(path: string) {
  if (isHttpOrHttpsUrl(path)) {
    textPreviewLoading.value = false;
    textPreviewError.value = t('quickView.unsupportedFileType');
    return;
  }

  const pending = pendingTextEdits.value[path];

  if (pending) {
    ++textPreviewRequestId;
    textPreviewLoading.value = true;
    textPreviewError.value = null;
    removePendingEditForPath(path);
    textWasTruncated.value = pending.truncated;
    textSaveRoundTripSafe.value = pending.saveRoundTripSafe ?? true;
    textSourceEncoding.value = pending.encoding;
    textEditorValue.value = pending.text;
    textSavedBaseline.value = pending.baseline;
    textPreviewLoading.value = false;
    await nextTick();
    syncTextEditorScrollHeight();
    return;
  }

  const requestId = ++textPreviewRequestId;
  textPreviewLoading.value = true;
  textPreviewError.value = null;
  textEditorValue.value = '';
  textSavedBaseline.value = '';
  textWasTruncated.value = false;
  textSaveRoundTripSafe.value = true;

  try {
    const preview = await invoke<ReadTextPreviewResult>('read_text_preview', {
      path,
      maxBytes: QUICK_VIEW_TEXT_PREVIEW_MAX_BYTES,
    });

    if (requestId !== textPreviewRequestId) {
      return;
    }

    const bytes = new Uint8Array(preview.bytes);
    textWasTruncated.value = preview.truncated;

    const { text, encoding, saveRoundTripSafe } = decodeTextFileBytesWithEncoding(bytes);
    textSaveRoundTripSafe.value = saveRoundTripSafe;
    textSourceEncoding.value = encoding;
    textEditorValue.value = text;
    textSavedBaseline.value = text;
  }
  catch (caught) {
    if (requestId !== textPreviewRequestId) {
      return;
    }

    const message = caught instanceof Error ? caught.message : String(caught);
    textPreviewError.value = message;
  }
  finally {
    if (requestId === textPreviewRequestId) {
      textPreviewLoading.value = false;
    }
  }

  if (requestId !== textPreviewRequestId) {
    return;
  }

  await nextTick();
  syncTextEditorScrollHeight();
}

async function revertTextChanges() {
  if (!canSaveText.value) {
    return;
  }

  textEditorValue.value = textSavedBaseline.value;
  await nextTick();
  syncTextEditorScrollHeight();
}

async function saveTextFile() {
  const path = currentFilePath.value;

  if (!path || isHttpOrHttpsUrl(path) || determineFileType(path) !== 'text' || textWasTruncated.value || !canSaveText.value) {
    return;
  }

  textSaveInProgress.value = true;

  try {
    const bytes = encodeTextFileBytes(textEditorValue.value, textSourceEncoding.value);
    await invoke('write_file_binary', {
      path,
      data: Array.from(bytes),
    });
    textSavedBaseline.value = textEditorValue.value;
    removePendingEditForPath(path);
    toast.success(t('quickView.textSaved'), { duration: 2500 });
  }
  catch {
    toast.error(t('quickView.textSaveFailed'));
  }
  finally {
    textSaveInProgress.value = false;
  }
}

async function goToSibling(offset: number) {
  if (!currentFilePath.value) {
    return;
  }

  const paths = await ensureResolvedSiblingPaths();

  if (paths.length <= 1) {
    return;
  }

  const currentIndex = paths.indexOf(currentFilePath.value);
  const fromIndex = currentIndex >= 0 ? currentIndex : 0;
  const nextIndex = fromIndex + offset;

  if (nextIndex < 0 || nextIndex >= paths.length) {
    return;
  }

  const nextPath = paths[nextIndex];

  if (nextPath === currentFilePath.value) {
    return;
  }

  stashCurrentTextIfDirty();

  currentFilePath.value = nextPath;
  await setQuickViewWindowTitle(nextPath);
  void emitTo(
    {
      kind: 'WebviewWindow',
      label: 'main',
    },
    QUICK_VIEW_DISPLAYED_PATH_CHANGED_EVENT,
    { path: nextPath },
  );
}

watch(isStripVisible, scrollActiveThumbIntoView);

function scrollActiveThumbIntoView() {
  const activePath = currentFilePath.value;

  if (!activePath) {
    return;
  }

  const activeIndex = resolvedSiblingPaths.value.indexOf(activePath);

  if (activeIndex < 0) {
    return;
  }

  void nextTick(() => {
    requestAnimationFrame(() => {
      stripVirtual.scrollItemIntoViewCentered(activeIndex, 'auto');
    });
  });
}

function getImageShortcutAction(event: KeyboardEvent): (() => void) | null {
  if (fileType.value !== 'image') {
    return null;
  }

  if (event.key === '+' || event.key === '=') {
    return imageView.zoomIn;
  }

  if (event.key === '-') {
    return imageView.zoomOut;
  }

  if (event.code === 'Digit0' || event.code === 'Numpad0') {
    return imageView.fit;
  }

  if (event.code === 'Digit1' || event.code === 'Numpad1') {
    return imageView.zoomToActualSize;
  }

  return null;
}

function getWindowShortcutAction(event: KeyboardEvent): (() => void) | null {
  if (event.ctrlKey || event.metaKey) {
    return null;
  }

  if (event.code === 'F11' || event.code === 'KeyF') {
    return event.repeat ? null : () => void toggleFullscreen();
  }

  if (event.code === 'KeyT' && resolvedSiblingPaths.value.length > 1) {
    return event.repeat ? null : toggleStrip;
  }

  return null;
}

async function handleKeydown(event: KeyboardEvent) {
  const saveShortcut = (event.ctrlKey || event.metaKey) && event.code === 'KeyS';

  if (saveShortcut) {
    if (currentFilePath.value && determineFileType(currentFilePath.value) === 'text') {
      event.preventDefault();

      if (canSaveText.value) {
        await saveTextFile();
      }
    }

    return;
  }

  const printPdfShortcut = (event.ctrlKey || event.metaKey)
    && event.code === 'KeyP'
    && !event.altKey;

  if (printPdfShortcut) {
    if (
      currentFilePath.value
      && determineFileType(currentFilePath.value) === 'pdf'
      && !isEditableKeyboardTarget(event.target)
    ) {
      const pdfInnerWindow = pdfIframeRef.value?.contentWindow;

      if (pdfInnerWindow) {
        event.preventDefault();
        event.stopPropagation();
        pdfInnerWindow.focus();
        pdfInnerWindow.print();
        return;
      }
    }
  }

  if (event.code === 'Escape') {
    event.preventDefault();

    if (isFullscreen.value) {
      await toggleFullscreen();
      return;
    }

    await closeWindow();
    return;
  }

  if (event.code === 'Space' && !isEditableKeyboardTarget(event.target)) {
    event.preventDefault();
    await closeWindow();
    return;
  }

  if (!event.altKey && !isEditableKeyboardTarget(event.target)) {
    const shortcutAction = getImageShortcutAction(event) ?? getWindowShortcutAction(event);

    if (shortcutAction) {
      event.preventDefault();
      shortcutAction();
      return;
    }
  }

  if (event.code === 'ArrowLeft' || event.code === 'ArrowRight') {
    if (isEditableKeyboardTarget(event.target)) {
      return;
    }

    event.preventDefault();
    await goToSibling(event.code === 'ArrowLeft' ? -1 : 1);
  }
}

async function setupEventListeners() {
  const currentWindow = getCurrentWindow();

  unlistenLoadFile = await listen<{
    path: string;
    siblingPaths: string[] | null;
  }>(
    QUICK_VIEW_LOAD_FILE_EVENT,
    async (event) => {
      stashCurrentTextIfDirty();
      currentFilePath.value = event.payload.path;
      resolvedSiblingPaths.value = uniqueSiblingPaths(event.payload.siblingPaths ?? []);
      siblingPathsProvidedByMain.value = event.payload.siblingPaths !== null;
      isLoading.value = false;
      void syncFullscreenState();
      await setQuickViewWindowTitle(event.payload.path);
      await ensureResolvedSiblingPaths();
      await nextTick();
      scrollActiveThumbIntoView();
    },
  );

  unlistenCloseRequested = await currentWindow.onCloseRequested(async (event) => {
    event.preventDefault();
    await closeWindow();
  });
}

watch(fileType, (newType) => {
  if (newType === 'unsupported' && currentFilePath.value) {
    closeWindow();
  }
});

watch(
  [isMarkdownQuickView, textPreviewLoading],
  async () => {
    teardownMarkdownScrollSync();

    if (textPreviewLoading.value) {
      return;
    }

    await nextTick();
    syncTextEditorScrollHeight();

    if (!isMarkdownQuickView.value) {
      return;
    }

    await nextTick();
    let scrollSyncCleanup = setupMarkdownScrollSync();

    if (!scrollSyncCleanup) {
      await new Promise<void>(resolve => requestAnimationFrame(() => resolve()));
      scrollSyncCleanup = setupMarkdownScrollSync();
    }

    markdownScrollSyncTeardown = scrollSyncCleanup ?? null;
  },
);

watch(currentFilePath, (path) => {
  failedImageSrc.value = '';

  void nextTick(() => {
    scrollActiveThumbIntoView();
  });

  if (!path || determineFileType(path) !== 'text') {
    textEditorValue.value = '';
    textSavedBaseline.value = '';
    textSourceEncoding.value = 'utf8';
    textSaveRoundTripSafe.value = true;
    textWasTruncated.value = false;
    textPreviewError.value = null;
    textPreviewLoading.value = false;
    return;
  }

  void loadTextPreview(path);
});

onMounted(async () => {
  window.addEventListener('keydown', handleKeydown, true);
  window.addEventListener('resize', syncFullscreenState);
  await setupEventListeners();
  void emitTo(
    {
      kind: 'WebviewWindow',
      label: 'main',
    },
    QUICK_VIEW_WINDOW_READY_EVENT,
    buildAuxiliaryWindowReadyPayload(),
  );
  void invoke('configure_webview_hide_pdf_more_settings').catch(() => {});
  isLoading.value = false;
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown, true);
  window.removeEventListener('resize', syncFullscreenState);
  teardownMarkdownScrollSync();
  stripThumbnails.clearThumbnails();

  if (unlistenLoadFile) {
    unlistenLoadFile();
  }

  if (unlistenCloseRequested) {
    unlistenCloseRequested();
  }
});
</script>

<template>
  <div class="quick-view">
    <div
      v-if="isLoading"
      class="quick-view__loading"
    >
      <Loader2Icon
        :size="48"
        class="quick-view__loading-icon"
      />
    </div>

    <template v-else-if="currentFilePath">
      <div
        class="quick-view__body"
        :class="{
          'quick-view__body--stretch': fileType === 'text',
          'quick-view__body--image': fileType === 'image',
        }"
      >
        <template v-if="fileType === 'image'">
          <div
            v-if="hasImageFailed"
            class="quick-view__unsupported"
          >
            <FileWarningIcon
              :size="64"
              class="quick-view__unsupported-icon"
            />
            <p class="quick-view__unsupported-text">
              {{ t('quickView.unsupportedFileType') }}
            </p>
          </div>
          <QuickViewImage
            v-else-if="imageSrc"
            :key="`${currentFilePath}-image`"
            :src="imageSrc"
            :alt="fileName"
            :can-be-transparent="canImageBeTransparent"
            :controller="imageView"
            @error="failedImageSrc = imageSrc"
          />
          <Loader2Icon
            v-else-if="isConvertedImageViewLoading"
            :size="48"
            class="quick-view__loading-icon"
          />
        </template>

        <video
          v-else-if="fileType === 'video'"
          :key="`${currentFilePath}-video`"
          :src="fileAssetUrl"
          class="quick-view__video"
          controls
          autoplay
        />

        <audio
          v-else-if="fileType === 'audio'"
          :key="`${currentFilePath}-audio`"
          :src="fileAssetUrl"
          class="quick-view__audio"
          controls
          autoplay
        />

        <iframe
          ref="pdfIframeRef"
          v-else-if="fileType === 'pdf'"
          :key="`${currentFilePath}-pdf`"
          :src="fileAssetUrl"
          class="quick-view__pdf"
        />

        <div
          v-else-if="fileType === 'text'"
          :key="`${currentFilePath}-text`"
          class="quick-view__text-panel"
        >
          <div class="quick-view__text-toolbar">
            <Button
              size="sm"
              variant="outline"
              :disabled="!canSaveText"
              @click="void revertTextChanges()"
            >
              <Undo2Icon
                :size="16"
                class="quick-view__toolbar-icon"
                aria-hidden="true"
              />
              {{ t('quickView.revert') }}
            </Button>
            <Button
              size="sm"
              :disabled="!canSaveText"
              :is-loading="textSaveInProgress"
              @click="void saveTextFile()"
            >
              <SaveIcon
                v-if="!textSaveInProgress"
                :size="16"
                class="quick-view__toolbar-icon"
                aria-hidden="true"
              />
              {{ t('common.save') }}
            </Button>
            <span
              v-if="textWasTruncated"
              class="quick-view__text-toolbar-hint"
            >
              {{ t('quickView.readOnlyTruncated') }}
            </span>
            <span
              v-else-if="!textSaveRoundTripSafe"
              class="quick-view__text-toolbar-hint"
            >
              {{ t('quickView.readOnlyEncoding') }}
            </span>
          </div>
          <div
            v-if="textPreviewLoading"
            class="quick-view__text-loading"
          >
            <Loader2Icon
              :size="48"
              class="quick-view__loading-icon"
            />
          </div>
          <p
            v-else-if="textPreviewError"
            class="quick-view__text-error"
          >
            {{ textPreviewError }}
          </p>
          <div
            v-else-if="isMarkdownQuickView"
            class="quick-view__text-split"
            role="group"
            :aria-label="t('quickView.markdownSplitGroup')"
          >
            <div
              ref="markdownSplitSourcePane"
              class="quick-view__text-split-pane quick-view__text-split-pane--source"
              :aria-label="t('quickView.markdownSource')"
            >
              <ScrollArea class="quick-view__text-scroll">
                <textarea
                  ref="textEditorRef"
                  v-model="textEditorValue"
                  class="quick-view__text-area"
                  spellcheck="false"
                  :readonly="textEditorReadOnly"
                  @input="onTextEditorInput"
                />
              </ScrollArea>
            </div>
            <div
              ref="markdownSplitPreviewPane"
              class="quick-view__text-split-pane quick-view__text-split-pane--preview"
              :aria-label="t('quickView.markdownPreview')"
            >
              <ScrollArea class="quick-view__text-scroll">
                <div
                  class="markdown-content quick-view__markdown-preview"
                  v-html="markdownPreviewHtml"
                />
              </ScrollArea>
            </div>
          </div>
          <div
            v-else
            ref="plainTextScrollPane"
            class="quick-view__text-scroll-wrap"
          >
            <ScrollArea class="quick-view__text-scroll">
              <textarea
                ref="textEditorRef"
                v-model="textEditorValue"
                class="quick-view__text-area"
                spellcheck="false"
                :readonly="textEditorReadOnly"
                @input="onTextEditorInput"
              />
            </ScrollArea>
          </div>
        </div>

        <div
          v-else
          :key="`${currentFilePath}-unsupported`"
          class="quick-view__unsupported"
        >
          <FileWarningIcon
            :size="64"
            class="quick-view__unsupported-icon"
          />
          <p class="quick-view__unsupported-text">
            {{ t('quickView.unsupportedFileType') }}
          </p>
        </div>
      </div>

      <div
        v-if="isStripVisible && resolvedSiblingPaths.length > 1"
        class="quick-view__strip"
      >
        <ScrollArea
          ref="stripScrollAreaRef"
          orientation="horizontal"
          class="quick-view__strip-scroll"
        >
          <div
            class="quick-view__strip-virtual-spacer"
            :style="{
              width: `${stripVirtualTotalWidthPx}px`,
              minHeight: `${QUICK_VIEW_STRIP_THUMB_WIDTH}px`,
            }"
          >
            <div
              class="quick-view__strip-row quick-view__strip-row--virtual"
              role="tablist"
              :aria-label="t('quickView.thumbnailStripLabel')"
              :style="{ left: `${stripVirtualRowLeftPx}px` }"
            >
              <button
                v-for="thumb in stripVirtualVisibleThumbs"
                :key="thumb.path"
                type="button"
                role="tab"
                class="quick-view__thumb"
                :class="{ 'quick-view__thumb--active': thumb.path === currentFilePath }"
                :aria-selected="thumb.path === currentFilePath"
                :aria-setsize="resolvedSiblingPaths.length"
                :aria-posinset="resolvedSiblingPaths.indexOf(thumb.path) + 1"
                :data-quick-view-thumb="thumb.path"
                :title="thumb.hasUnsavedBadge ? t('quickView.thumbnailUnsavedHint') : undefined"
                @click="void selectPath(thumb.path)"
              >
                <img
                  v-if="thumb.kind === 'image' && quickViewStripImageSrc(thumb.path)"
                  class="quick-view__thumb-image"
                  :src="quickViewStripImageSrc(thumb.path)"
                  alt=""
                >
                <Loader2Icon
                  v-else-if="thumb.kind === 'image' && quickViewStripImageShowsSpinner(thumb.path)"
                  :size="22"
                  class="quick-view__thumb-loading-icon"
                  aria-hidden="true"
                />
                <FileImageIcon
                  v-else-if="thumb.kind === 'image'"
                  class="quick-view__thumb-icon"
                  :size="22"
                  aria-hidden="true"
                />
                <VideoIcon
                  v-else-if="thumb.kind === 'video'"
                  class="quick-view__thumb-icon"
                  :size="22"
                  aria-hidden="true"
                />
                <Music2Icon
                  v-else-if="thumb.kind === 'audio'"
                  class="quick-view__thumb-icon"
                  :size="22"
                  aria-hidden="true"
                />
                <FileTextIcon
                  v-else-if="thumb.kind === 'document'"
                  class="quick-view__thumb-icon"
                  :size="22"
                  aria-hidden="true"
                />
                <span
                  v-if="thumb.hasUnsavedBadge"
                  class="quick-view__thumb-unsaved-badge"
                  aria-hidden="true"
                />
              </button>
            </div>
          </div>
        </ScrollArea>
      </div>

      <QuickViewBar
        :file-name="fileName"
        :file-size="fileSize"
        :image-size="filePixelSize"
        :file-index="fileIndex"
        :file-count="resolvedSiblingPaths.length"
        :image-controller="fileType === 'image' ? imageView : null"
        :is-fullscreen="isFullscreen"
        :is-strip-visible="isStripVisible"
        @toggle-fullscreen="void toggleFullscreen()"
        @toggle-strip="toggleStrip"
      />
    </template>

    <div
      v-else
      class="quick-view__empty"
    >
      <p>{{ t('quickView.noFileSelected') }}</p>
    </div>
  </div>
</template>

<style scoped>
.quick-view {
  display: flex;
  overflow: hidden;
  width: 100vw;
  height: 100vh;
  flex-direction: column;
  align-items: stretch;
  background: hsl(var(--background, 0 0% 100%));
}

.quick-view__loading {
  display: flex;
  flex: 1 1 auto;
  align-items: center;
  justify-content: center;
}

.quick-view__loading-icon {
  animation: spin 1s linear infinite;
  color: hsl(var(--muted-foreground, 0 0% 45%));
}

@keyframes spin {
  from {
    transform: rotate(0deg);
  }

  to {
    transform: rotate(360deg);
  }
}

.quick-view__body {
  display: flex;
  min-height: 0;
  box-sizing: border-box;
  flex: 1 1 0;
  align-items: center;
  justify-content: center;
  padding: 8px;
}

.quick-view__body--stretch {
  width: 100%;
  align-items: stretch;
  align-self: stretch;
}

.quick-view__body--image {
  padding: 0;
}

.quick-view__video {
  max-width: 100%;
  max-height: 100%;
  background: black;
}

.quick-view__audio {
  width: 80%;
  max-width: 500px;
}

.quick-view__pdf {
  width: 100%;
  height: 100%;
  min-height: 0;
  border: none;
  background: white;
}

.quick-view__text-panel {
  display: flex;
  width: 100%;
  height: 100%;
  min-height: 0;
  flex: 1 1 0;
  flex-direction: column;
  align-self: stretch;
}

.quick-view__text-toolbar {
  display: flex;
  flex: 0 0 auto;
  align-items: center;
  padding: 8px 10px;
  border-bottom: 1px solid hsl(var(--border, 0 0% 90%));
  gap: 12px;
}

.quick-view__text-toolbar-hint {
  color: hsl(var(--muted-foreground, 0 0% 45%));
  font-size: 12px;
}

.quick-view__toolbar-icon {
  flex-shrink: 0;
}

.quick-view__text-loading {
  display: flex;
  min-height: 120px;
  flex: 1 1 auto;
  align-items: center;
  justify-content: center;
  padding: 24px;
}

.quick-view__text-error {
  padding: 16px;
  margin: 0;
  color: hsl(var(--destructive, 0 84% 45%));
  font-size: 14px;
}

.quick-view__text-split {
  display: flex;
  width: 100%;
  min-height: 0;
  flex: 1 1 0;
  flex-direction: row;
}

.quick-view__text-split-pane {
  display: flex;
  min-width: 0;
  min-height: 0;
  flex: 1 1 50%;
  flex-direction: column;
}

.quick-view__text-split-pane--source {
  border-right: 1px solid hsl(var(--border, 0 0% 90%));
}

.quick-view__text-split-pane--source .quick-view__text-scroll {
  min-height: 0;
  flex: 1 1 0;
}

.quick-view__text-scroll-wrap {
  display: flex;
  min-height: 0;
  flex: 1 1 0;
  flex-direction: column;
}

.quick-view__text-scroll {
  width: 100%;
  height: 100%;
  min-height: 0;
  flex: 1 1 0;
}

.quick-view__text-scroll :deep(.sigma-ui-scroll-area__viewport) {
  max-height: 100%;
  overflow-anchor: none;
}

.quick-view__markdown-preview {
  box-sizing: border-box;
  padding: 12px 16px;
  margin: 0;
  color: hsl(var(--foreground, 0 0% 9%));
  font-size: 0.875rem;
  line-height: 1.6;
  overflow-wrap: anywhere;
}

@media (width <= 720px) {
  .quick-view__text-split {
    flex-direction: column;
  }

  .quick-view__text-split-pane--source {
    min-height: 120px;
    flex: 1 1 40%;
    border-right: none;
    border-bottom: 1px solid hsl(var(--border, 0 0% 90%));
  }
}

.quick-view__text-area {
  display: block;
  overflow: hidden;
  width: 100%;
  min-height: 3.6em;
  box-sizing: border-box;
  padding: 12px 16px;
  border: none;
  margin: 0;
  background: hsl(var(--background, 0 0% 100%));
  color: hsl(var(--foreground, 0 0% 9%));
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, 'Liberation Mono', 'Courier New', monospace;
  font-size: 13px;
  line-height: 1.45;
  outline: none;
  overflow-x: auto;
  resize: none;
}

.quick-view__unsupported {
  display: flex;
  flex-direction: column;
  align-items: center;
  color: hsl(var(--muted-foreground, 0 0% 45%));
  gap: 16px;
}

.quick-view__unsupported-icon {
  opacity: 0.5;
}

.quick-view__unsupported-text {
  margin: 0;
  font-size: 14px;
}

.quick-view__empty {
  display: flex;
  flex: 1 1 auto;
  align-items: center;
  justify-content: center;
  color: hsl(var(--muted-foreground, 0 0% 45%));
  font-size: 14px;
}

.quick-view__strip {
  width: 100%;
  flex: 0 0 auto;
  padding: 8px 12px 0;
}

.quick-view__strip-scroll {
  width: 100%;
  height: 60px;
}

.quick-view__strip-scroll :deep(.sigma-ui-scroll-area__viewport > div) {
  width: max-content;
  max-width: none;
}

.quick-view__strip-virtual-spacer {
  position: relative;
  box-sizing: border-box;
}

.quick-view__strip-row--virtual {
  position: absolute;
  top: 0;
  left: 0;
}

.quick-view__strip-row {
  display: flex;
  flex-flow: row nowrap;
  align-items: center;
  gap: 8px;
}

.quick-view__thumb {
  position: relative;
  display: flex;
  overflow: hidden;
  width: 48px;
  height: 48px;
  flex: 0 0 auto;
  align-items: center;
  justify-content: center;
  padding: 0;
  border: 2px solid transparent;
  border-radius: 6px;
  background: hsl(var(--muted, 0 0% 96%));
  cursor: pointer;
  transition:
    border-color var(--motion-quick) var(--motion-ease),
    box-shadow var(--motion-quick) var(--motion-ease),
    opacity var(--motion-quick) var(--motion-ease);
}

.quick-view__thumb-unsaved-badge {
  position: absolute;
  top: 4px;
  right: 4px;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background: hsl(var(--destructive, 0 84% 45%));
  box-shadow: 0 0 0 2px hsl(var(--background, 0 0% 100%));
  pointer-events: none;
}

.quick-view__thumb:hover {
  opacity: 0.92;
}

.quick-view__thumb--active {
  border-color: hsl(var(--ring, 220 90% 50%));
  box-shadow: 0 0 0 1px hsl(var(--ring, 220 90% 50%) / 35%);
}

.quick-view__thumb-image {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.quick-view__thumb-icon {
  color: hsl(var(--muted-foreground, 0 0% 45%));
  opacity: 0.85;
}

.quick-view__thumb-loading-icon {
  animation: spin 1s linear infinite;
  color: hsl(var(--muted-foreground, 0 0% 45%));
  opacity: 0.85;
}

@media (height <= 360px) {
  .quick-view__strip {
    display: none;
  }
}

@media (prefers-color-scheme: dark) {
  .quick-view {
    background: hsl(var(--background, 0 0% 10%));
  }

  .quick-view__text-area {
    background: hsl(var(--background, 0 0% 10%));
    color: hsl(var(--foreground, 0 0% 95%));
  }

  .quick-view__text-toolbar {
    border-bottom-color: hsl(var(--border, 0 0% 20%));
  }

  .quick-view__text-split-pane--source {
    border-right-color: hsl(var(--border, 0 0% 20%));
  }

  .quick-view__thumb {
    background: hsl(var(--muted, 0 0% 18%));
  }

  .quick-view__thumb-unsaved-badge {
    box-shadow: 0 0 0 2px hsl(var(--background, 0 0% 10%));
  }

  .quick-view__markdown-preview {
    color: hsl(var(--foreground, 0 0% 95%));
  }
}

@media (prefers-color-scheme: dark) and (width <= 720px) {
  .quick-view__text-split-pane--source {
    border-bottom-color: hsl(var(--border, 0 0% 20%));
  }
}
</style>

<style>
@import '@/styles/markdown-content.css';
</style>
