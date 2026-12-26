// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { DirEntry } from '@/types/dir-entry';
import { getImageSrc, isImageFile } from '@/modules/navigator/components/file-browser/utils';
import { useNavigatorImageThumbnails } from './use-navigator-image-thumbnails';

export function useEntryImagePreview(maxDimension: number) {
  const imageThumbnails = useNavigatorImageThumbnails();

  function getImagePreviewSrc(entry: DirEntry): string | undefined {
    if (!isImageFile(entry)) {
      return undefined;
    }

    return imageThumbnails.getImageThumbnail(entry, maxDimension)
      ?? imageThumbnails.getImageThumbnailPlaceholder(entry, maxDimension)
      ?? (entry.ext?.toLowerCase() === 'svg' && !entry.is_online_only ? getImageSrc(entry) : undefined);
  }

  function shouldShowImageFallback(entry: DirEntry): boolean {
    return isImageFile(entry) && imageThumbnails.shouldShowImageThumbnailFallback(entry, maxDimension);
  }

  function cancelImagePreviews(entries: DirEntry[]) {
    for (const entry of entries) {
      if (isImageFile(entry)) {
        imageThumbnails.cancelImageThumbnail(entry, maxDimension);
      }
    }
  }

  return {
    getImagePreviewSrc,
    shouldShowImageFallback,
    cancelImagePreviews,
  };
}
