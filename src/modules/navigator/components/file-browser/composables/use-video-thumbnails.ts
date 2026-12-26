// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { ref } from 'vue';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import type { DirEntry } from '@/types/dir-entry';
import { generateShellThumbnail } from './use-shell-thumbnails';

const MAX_CONCURRENT_THUMBNAILS = 3;
// The size is part of the disk cache key. 384x271 is taken by older thumbnails that were cropped, so do not go back to it.
const VIDEO_THUMBNAIL_SIZE = {
  width: 384,
  height: 272,
};
const MAX_VIDEO_THUMBNAIL_FRAME_DIMENSION = 1024;

export interface VideoThumbnailSize {
  width: number;
  height: number;
}

interface CachedVideoThumbnail {
  path: string | null;
  isSourceOnlineOnly: boolean;
}

interface VideoThumbnailRequest {
  entry: DirEntry;
  generation: number;
  thumbnailKey: string;
  targetSize: VideoThumbnailSize;
}

export function normalizeVideoThumbnailSize(): VideoThumbnailSize {
  return {
    width: VIDEO_THUMBNAIL_SIZE.width,
    height: VIDEO_THUMBNAIL_SIZE.height,
  };
}

function getVideoThumbnailKey(entry: DirEntry, targetSize: VideoThumbnailSize): string {
  return `${entry.path}|${entry.modified_time}|${entry.size}|${targetSize.width}x${targetSize.height}${entry.is_online_only ? '|online' : ''}`;
}

function getProcessingVideoThumbnailKey(thumbnailKey: string, generation: number): string {
  return `${generation}|${thumbnailKey}`;
}

export function getVideoThumbnailFrameSize(
  videoWidth: number,
  videoHeight: number,
  targetSize: VideoThumbnailSize,
): VideoThumbnailSize {
  const coverScale = Math.max(targetSize.width / videoWidth, targetSize.height / videoHeight);
  const maxScale = MAX_VIDEO_THUMBNAIL_FRAME_DIMENSION / Math.max(videoWidth, videoHeight);
  const scale = Math.min(coverScale, maxScale);

  return {
    width: Math.max(1, Math.round(videoWidth * scale)),
    height: Math.max(1, Math.round(videoHeight * scale)),
  };
}

export function useVideoThumbnails() {
  const videoThumbnails = ref<Record<string, string>>({});
  const thumbnailQueue: VideoThumbnailRequest[] = [];
  const processingThumbnails = new Set<string>();
  const cancelledThumbnails = new Set<string>();
  const abortedThumbnails = new Set<string>();
  const activeVideoCleanups = new Map<string, () => void>();
  const failedThumbnails = new Set<string>();
  let thumbnailGeneration = 0;

  function createVideoThumbnailDataUrl(request: VideoThumbnailRequest): Promise<string> {
    return new Promise((resolve) => {
      const processingKey = getProcessingVideoThumbnailKey(request.thumbnailKey, request.generation);
      const video = document.createElement('video');
      let isResolved = false;
      video.preload = 'metadata';
      video.muted = true;
      video.playsInline = true;
      video.crossOrigin = 'anonymous';

      function cleanup() {
        video.onloadeddata = null;
        video.onseeked = null;
        video.onerror = null;
        video.pause();
        video.src = '';
        video.load();
        video.remove();
        activeVideoCleanups.delete(processingKey);
      }

      function resolveThumbnail(thumbnailDataUrl: string) {
        if (isResolved) {
          return;
        }

        isResolved = true;
        resolve(thumbnailDataUrl);
        cleanup();
      }

      activeVideoCleanups.set(processingKey, () => resolveThumbnail(''));

      video.onloadeddata = () => {
        video.currentTime = Math.min(1, video.duration * 0.1);
      };

      video.onseeked = () => {
        const canvas = document.createElement('canvas');
        const canvasContext = canvas.getContext('2d');

        if (canvasContext && video.videoWidth > 0 && video.videoHeight > 0) {
          const frameSize = getVideoThumbnailFrameSize(video.videoWidth, video.videoHeight, request.targetSize);
          canvas.width = frameSize.width;
          canvas.height = frameSize.height;
          canvasContext.drawImage(video, 0, 0, canvas.width, canvas.height);
          resolveThumbnail(canvas.toDataURL('image/jpeg', 0.8));
        }
        else {
          resolveThumbnail('');
        }
      };

      video.onerror = () => {
        resolveThumbnail('');
      };

      video.src = convertFileSrc(request.entry.path);
    });
  }

  async function getCachedVideoThumbnail(request: VideoThumbnailRequest): Promise<CachedVideoThumbnail> {
    return await invoke<CachedVideoThumbnail>('get_cached_video_thumbnail', {
      path: request.entry.path,
      modifiedTime: request.entry.modified_time,
      size: request.entry.size,
      width: request.targetSize.width,
      height: request.targetSize.height,
    });
  }

  async function cacheVideoThumbnail(request: VideoThumbnailRequest, thumbnailDataUrl: string): Promise<string> {
    const thumbnailPath = await invoke<string>('cache_video_thumbnail', {
      path: request.entry.path,
      modifiedTime: request.entry.modified_time,
      size: request.entry.size,
      width: request.targetSize.width,
      height: request.targetSize.height,
      thumbnailDataUrl,
    });

    return convertFileSrc(thumbnailPath);
  }

  async function processVideoThumbnail(request: VideoThumbnailRequest): Promise<void> {
    const processingKey = getProcessingVideoThumbnailKey(request.thumbnailKey, request.generation);

    try {
      const cachedThumbnail = await getCachedVideoThumbnail(request).catch(() => null);

      if (cachedThumbnail?.path) {
        if (request.generation === thumbnailGeneration && !cancelledThumbnails.has(processingKey)) {
          videoThumbnails.value = {
            ...videoThumbnails.value,
            [request.thumbnailKey]: convertFileSrc(cachedThumbnail.path),
          };
        }

        return;
      }

      if (request.generation !== thumbnailGeneration || cancelledThumbnails.has(processingKey)) {
        return;
      }

      const canReadVideo = !request.entry.is_online_only && !cachedThumbnail?.isSourceOnlineOnly;
      const thumbnailDataUrl = canReadVideo ? await createVideoThumbnailDataUrl(request) : '';

      if (request.generation !== thumbnailGeneration || cancelledThumbnails.has(processingKey)) {
        return;
      }

      const thumbnailSrc = thumbnailDataUrl
        ? await cacheVideoThumbnail(request, thumbnailDataUrl).catch(() => thumbnailDataUrl)
        : await generateShellThumbnail(request.entry);

      if (request.generation === thumbnailGeneration && !cancelledThumbnails.has(processingKey)) {
        videoThumbnails.value = {
          ...videoThumbnails.value,
          [request.thumbnailKey]: thumbnailSrc,
        };
      }
    }
    catch {
      if (request.generation === thumbnailGeneration && !cancelledThumbnails.has(processingKey)) {
        failedThumbnails.add(request.thumbnailKey);
      }
    }
    finally {
      processingThumbnails.delete(processingKey);
      cancelledThumbnails.delete(processingKey);
      abortedThumbnails.delete(processingKey);
      activeVideoCleanups.delete(processingKey);
      processNextThumbnail();
    }
  }

  function processNextThumbnail() {
    if (processingThumbnails.size >= MAX_CONCURRENT_THUMBNAILS) {
      return;
    }

    const nextRequest = thumbnailQueue.shift();

    if (!nextRequest) {
      return;
    }

    if (
      videoThumbnails.value[nextRequest.thumbnailKey]
      || processingThumbnails.has(getProcessingVideoThumbnailKey(nextRequest.thumbnailKey, nextRequest.generation))
      || failedThumbnails.has(nextRequest.thumbnailKey)
    ) {
      processNextThumbnail();
      return;
    }

    processingThumbnails.add(getProcessingVideoThumbnailKey(nextRequest.thumbnailKey, nextRequest.generation));
    processVideoThumbnail(nextRequest);
  }

  function enqueueVideoThumbnail(entry: DirEntry, allowProcessingDuplicate = false) {
    const normalizedTargetSize = normalizeVideoThumbnailSize();
    const thumbnailKey = getVideoThumbnailKey(entry, normalizedTargetSize);
    const requestGeneration = thumbnailGeneration;
    const processingKey = getProcessingVideoThumbnailKey(thumbnailKey, requestGeneration);

    if (
      videoThumbnails.value[thumbnailKey]
      || (!allowProcessingDuplicate && processingThumbnails.has(processingKey))
      || failedThumbnails.has(thumbnailKey)
      || thumbnailQueue.some(request => request.thumbnailKey === thumbnailKey)
    ) {
      return;
    }

    thumbnailQueue.push({
      entry,
      generation: requestGeneration,
      thumbnailKey,
      targetSize: normalizedTargetSize,
    });
    processNextThumbnail();
  }

  function getVideoThumbnail(entry: DirEntry): string | undefined {
    const normalizedTargetSize = normalizeVideoThumbnailSize();
    const thumbnailKey = getVideoThumbnailKey(entry, normalizedTargetSize);
    const cached = videoThumbnails.value[thumbnailKey];
    const processingKey = getProcessingVideoThumbnailKey(thumbnailKey, thumbnailGeneration);

    if (cached || failedThumbnails.has(thumbnailKey)) {
      return cached;
    }

    if (processingThumbnails.has(processingKey)) {
      if (abortedThumbnails.has(processingKey)) {
        enqueueVideoThumbnail(entry, true);
      }
      else {
        cancelledThumbnails.delete(processingKey);
      }

      return undefined;
    }

    if (!cached) {
      enqueueVideoThumbnail(entry);
    }

    return cached;
  }

  function cancelVideoThumbnail(entry: DirEntry): void {
    const normalizedTargetSize = normalizeVideoThumbnailSize();
    const thumbnailKey = getVideoThumbnailKey(entry, normalizedTargetSize);
    const processingKey = getProcessingVideoThumbnailKey(thumbnailKey, thumbnailGeneration);

    for (let requestIndex = thumbnailQueue.length - 1; requestIndex >= 0; requestIndex -= 1) {
      const request = thumbnailQueue[requestIndex];

      if (request.thumbnailKey === thumbnailKey && request.generation === thumbnailGeneration) {
        thumbnailQueue.splice(requestIndex, 1);
      }
    }

    if (processingThumbnails.has(processingKey)) {
      cancelledThumbnails.add(processingKey);
      const cleanupActiveVideo = activeVideoCleanups.get(processingKey);

      if (cleanupActiveVideo) {
        abortedThumbnails.add(processingKey);
        cleanupActiveVideo();
      }
    }
  }

  function clearThumbnails() {
    thumbnailGeneration += 1;
    videoThumbnails.value = {};
    thumbnailQueue.length = 0;
    cancelledThumbnails.clear();
    abortedThumbnails.clear();
    failedThumbnails.clear();

    for (const cleanupActiveVideo of Array.from(activeVideoCleanups.values())) {
      cleanupActiveVideo();
    }

    activeVideoCleanups.clear();
  }

  return {
    videoThumbnails,
    getVideoThumbnail,
    cancelVideoThumbnail,
    clearThumbnails,
  };
}
