// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export type MediaKind = 'image' | 'video' | 'audio';

export type MediaDetails = {
  kind: MediaKind;
  /** Width and height as the picture is shown, after its rotation. */
  width: number | null;
  height: number | null;
  bitDepth: number | null;
  dpi: number | null;
  camera: string | null;
  lens: string | null;
  exposureTime: number | null;
  aperture: number | null;
  iso: number | null;
  focalLength: number | null;
  focalLength35mm: number | null;
  /** The time that the camera showed, or UTC when it ends with "Z". */
  takenAt: string | null;
  location: {
    latitude: number;
    longitude: number;
  } | null;
  duration: number | null;
  frameRate: number | null;
  videoCodec: string | null;
  audioCodec: string | null;
  bitrate: number | null;
  sampleRate: number | null;
  channels: number | null;
  title: string | null;
  artist: string | null;
  album: string | null;
  track: number | null;
  trackCount: number | null;
  year: number | null;
};

export type MediaDetailsResult = {
  isRead: boolean;
  details: MediaDetails | null;
};
