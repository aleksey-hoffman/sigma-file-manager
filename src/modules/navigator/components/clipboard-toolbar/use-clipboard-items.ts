// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, onBeforeUnmount, watch } from 'vue';
import { convertFileSrc } from '@tauri-apps/api/core';
import { useI18n } from 'vue-i18n';
import { FileIcon, ImageIcon } from '@lucide/vue';
import { useClipboardStore } from '@/stores/runtime/clipboard';
import { useDirSizesStore } from '@/stores/runtime/dir-sizes';
import { useEntryImagePreview } from '@/modules/navigator/composables/use-entry-image-preview';
import { getFileIcon } from '@/modules/navigator/components/file-browser/utils';
import {
  CLIPBOARD_ITEM_PREVIEW_SIZE,
  createFileClipboardItem,
  createSystemClipboardImageItem,
  getClipboardImagePreviewSrc,
  getDisplayedClipboardItems,
  isClipboardImageItem,
  type ClipboardToolbarItem,
} from './clipboard-toolbar-items';

export function useClipboardItems(isOpen: () => boolean) {
  const { t } = useI18n();
  const clipboardStore = useClipboardStore();
  const dirSizesStore = useDirSizesStore();
  const {
    getImagePreviewSrc,
    shouldShowImageFallback,
    cancelImagePreviews,
  } = useEntryImagePreview(CLIPBOARD_ITEM_PREVIEW_SIZE);

  const clipboardToolbarItems = computed<ClipboardToolbarItem[]>(() => {
    if (clipboardStore.clipboardImage) {
      return [createSystemClipboardImageItem(clipboardStore.clipboardImage, t('common.image'))];
    }

    return clipboardStore.clipboardItems.map(entry => createFileClipboardItem(
      entry,
      entry.is_dir ? dirSizesStore.getSize(entry.path) : undefined,
    ));
  });

  function getItemIcon(item: ClipboardToolbarItem) {
    if (item.kind === 'system-image') {
      return ImageIcon;
    }

    if (!item.entry) {
      return FileIcon;
    }

    return getFileIcon(item.entry);
  }

  function getItemImagePreviewSrc(item: ClipboardToolbarItem): string | undefined {
    if (item.kind === 'system-image') {
      if (!clipboardStore.clipboardImage) {
        return undefined;
      }

      return getClipboardImagePreviewSrc(clipboardStore.clipboardImage, convertFileSrc);
    }

    return item.entry && getImagePreviewSrc(item.entry);
  }

  function shouldShowItemImageFallback(item: ClipboardToolbarItem): boolean {
    if (item.kind === 'system-image') {
      return !clipboardStore.clipboardImage?.tempPath;
    }

    return Boolean(item.entry && shouldShowImageFallback(item.entry));
  }

  function toDisplayedClipboardItems(items: ClipboardToolbarItem[]) {
    return getDisplayedClipboardItems(items).map((item) => {
      const showImagePreview = isClipboardImageItem(item);

      return {
        ...item,
        previewSrc: showImagePreview ? getItemImagePreviewSrc(item) : undefined,
        showImageFallback: showImagePreview ? shouldShowItemImageFallback(item) : false,
        icon: getItemIcon(item),
      };
    });
  }

  function cancelClipboardItemImagePreviewRequests() {
    cancelImagePreviews(clipboardToolbarItems.value.flatMap(item => item.entry ?? []));
  }

  function removeClipboardItem(item: ClipboardToolbarItem) {
    if (item.kind === 'system-image') {
      clipboardStore.discardClipboard();
      return;
    }

    const clipboardEntry = clipboardStore.clipboardItems.find(entry => entry.path === item.path);

    if (clipboardEntry) {
      clipboardStore.removeFromClipboard(clipboardEntry);
    }
  }

  watch(isOpen, (open) => {
    if (!open) {
      cancelClipboardItemImagePreviewRequests();
    }
  });

  watch(
    () => [isOpen(), clipboardStore.clipboardImage] as const,
    ([open, image]) => {
      if (!open || !image || image.tempPath) {
        return;
      }

      clipboardStore.ensureSystemClipboardImageSaved();
    },
  );

  onBeforeUnmount(() => {
    cancelClipboardItemImagePreviewRequests();
  });

  return {
    clipboardToolbarItems,
    toDisplayedClipboardItems,
    removeClipboardItem,
  };
}
