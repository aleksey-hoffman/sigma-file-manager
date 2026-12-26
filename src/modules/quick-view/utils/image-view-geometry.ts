// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export interface Size {
  width: number;
  height: number;
}

export interface Point {
  x: number;
  y: number;
}

/** `x` and `y` are the offset of the image's top left corner inside the stage. */
export interface ImageView extends Point {
  scale: number;
}

export interface ImageViewGeometry {
  stage: Size;
  image: Size;
  pixelRatio: number;
}

export type WheelDeltaUnit = 'pixel' | 'line' | 'page';

const MAX_ZOOM = 16;
const SMALL_IMAGE_ZOOM = 4;
const WHEEL_ZOOM_SPEED = 0.0018;
const PINCH_ZOOM_SPEED = 0.01;
const MAX_PINCH_DELTA = 50;
const MAX_WHEEL_DELTA = 300;
const WHEEL_UNIT_PIXELS: Record<WheelDeltaUnit, number> = {
  pixel: 1,
  line: 33,
  page: 300,
};

export function getActualSizeScale({ pixelRatio }: ImageViewGeometry): number {
  return 1 / pixelRatio;
}

export function getFitScale(geometry: ImageViewGeometry): number {
  const { stage, image } = geometry;

  return Math.min(
    getActualSizeScale(geometry),
    stage.width / image.width,
    stage.height / image.height,
  );
}

function clampOffset(offset: number, stageLength: number, imageLength: number): number {
  if (imageLength <= stageLength) {
    return (stageLength - imageLength) / 2;
  }

  return Math.min(0, Math.max(stageLength - imageLength, offset));
}

/** Keeps an image larger than the stage covering it, and centers a smaller one. */
export function clampView(view: ImageView, { stage, image }: ImageViewGeometry): ImageView {
  return {
    scale: view.scale,
    x: clampOffset(view.x, stage.width, image.width * view.scale),
    y: clampOffset(view.y, stage.height, image.height * view.scale),
  };
}

export function getFitView(geometry: ImageViewGeometry): ImageView {
  return clampView({
    scale: getFitScale(geometry),
    x: 0,
    y: 0,
  }, geometry);
}

export function zoomViewTo(
  view: ImageView,
  targetScale: number,
  anchor: Point,
  geometry: ImageViewGeometry,
): ImageView {
  const maxScale = MAX_ZOOM * getActualSizeScale(geometry);
  const scale = Math.min(maxScale, Math.max(getFitScale(geometry), targetScale));
  const ratio = scale / view.scale;

  return clampView({
    scale,
    x: anchor.x - (anchor.x - view.x) * ratio,
    y: anchor.y - (anchor.y - view.y) * ratio,
  }, geometry);
}

/** The scale to switch to from the fitted view. An image that already fits at 100% is enlarged. */
export function getDetailScale(geometry: ImageViewGeometry): number {
  const actualSizeScale = getActualSizeScale(geometry);

  return getFitScale(geometry) < actualSizeScale
    ? actualSizeScale
    : actualSizeScale * SMALL_IMAGE_ZOOM;
}

export function isViewFitted(view: ImageView, geometry: ImageViewGeometry): boolean {
  return view.scale <= getFitScale(geometry) * 1.0001;
}

export function isViewPannable(view: ImageView, { stage, image }: ImageViewGeometry): boolean {
  return image.width * view.scale > stage.width + 0.5
    || image.height * view.scale > stage.height + 0.5;
}

/** Trackpad pinches arrive as wheel events with Ctrl held and much smaller deltas. */
export function getWheelZoomFactor(delta: number, unit: WheelDeltaUnit, isCtrlHeld: boolean): number {
  const pixels = delta * WHEEL_UNIT_PIXELS[unit];

  if (isCtrlHeld && Math.abs(pixels) < MAX_PINCH_DELTA) {
    return Math.exp(-pixels * PINCH_ZOOM_SPEED);
  }

  const limitedPixels = Math.min(MAX_WHEEL_DELTA, Math.max(-MAX_WHEEL_DELTA, pixels));

  return Math.exp(-limitedPixels * WHEEL_ZOOM_SPEED);
}
