// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { Release } from './parse-changelog';

export interface ChangelogMedia {
  alt: string;
  path: string;
}

const VIDEO_MIME_TYPES: Record<string, string> = {
  '.mp4': 'video/mp4',
  '.webm': 'video/webm',
  '.mov': 'video/quicktime',
  '.ogg': 'video/ogg',
};

export function getVideoMimeType(mediaPath: string): string | null {
  const lowerPath = mediaPath.toLowerCase();

  for (const [extension, mimeType] of Object.entries(VIDEO_MIME_TYPES)) {
    if (lowerPath.endsWith(extension)) {
      return mimeType;
    }
  }

  return null;
}

export function parseMediaLine(line: string): ChangelogMedia | null {
  const trimmedLine = line.trim();
  const imageMatch = trimmedLine.match(/^!\[([^\]]*)\]\(\.\/public\/([^)]+)\)$/);

  if (imageMatch) {
    return {
      alt: imageMatch[1],
      path: imageMatch[2],
    };
  }

  const videoMatch = trimmedLine.match(/<video[^>]*src="\.\/public\/([^"]+)"[^>]*>/i);

  return videoMatch
    ? {
        alt: '',
        path: videoMatch[1],
      }
    : null;
}

export function getReleaseMediaPaths(release: Release): string[] {
  const lines = [release.contents, ...release.features.map(feature => feature.description)].join('\n').split('\n');
  const mediaPaths = lines.flatMap(line => parseMediaLine(line)?.path ?? []);

  return [...new Set(mediaPaths)];
}

export function getNewestMediaPaths(releases: Release[]): string[] {
  for (const release of releases) {
    const mediaPaths = getReleaseMediaPaths(release);

    if (mediaPaths.length > 0) {
      return mediaPaths;
    }
  }

  return [];
}

export function getMediaDirectory(mediaPath: string): string {
  return mediaPath.slice(0, mediaPath.lastIndexOf('/'));
}

export function getBundledMediaDirectories(releases: Release[]): Set<string> {
  return new Set(getNewestMediaPaths(releases).map(getMediaDirectory));
}
