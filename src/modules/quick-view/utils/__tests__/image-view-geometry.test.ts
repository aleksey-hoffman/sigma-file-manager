// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import {
  getDetailScale,
  getFitView,
  getWheelZoomFactor,
  isViewPannable,
  zoomViewTo,
  type ImageView,
  type ImageViewGeometry,
  type Point,
} from '../image-view-geometry';

const photo: ImageViewGeometry = {
  stage: {
    width: 1000,
    height: 600,
  },
  image: {
    width: 4000,
    height: 3000,
  },
  pixelRatio: 1,
};
const icon: ImageViewGeometry = {
  ...photo,
  image: {
    width: 32,
    height: 32,
  },
};

function getImagePointAt(view: ImageView, stagePoint: Point): Point {
  return {
    x: (stagePoint.x - view.x) / view.scale,
    y: (stagePoint.y - view.y) / view.scale,
  };
}

describe('getFitView', () => {
  it('centers an image scaled down by its tighter side', () => {
    expect(getFitView(photo)).toEqual({
      scale: 0.2,
      x: 100,
      y: 0,
    });
  });

  it('does not enlarge an image past its physical pixels', () => {
    expect(getFitView({
      ...icon,
      pixelRatio: 2,
    })).toEqual({
      scale: 0.5,
      x: 492,
      y: 292,
    });
  });
});

describe('zoomViewTo', () => {
  it('keeps the image point under the cursor in place', () => {
    const cursor = {
      x: 430,
      y: 250,
    };
    const fitView = getFitView(photo);
    const zoomedView = zoomViewTo(fitView, 1.5, cursor, photo);
    const before = getImagePointAt(fitView, cursor);
    const after = getImagePointAt(zoomedView, cursor);

    expect(zoomedView.scale).toBe(1.5);
    expect(after.x).toBeCloseTo(before.x);
    expect(after.y).toBeCloseTo(before.y);
  });

  it('does not leave a gap at the edges when zooming out near a corner', () => {
    const corner = {
      scale: 1,
      x: -3000,
      y: -2400,
    };
    const zoomedOut = zoomViewTo(corner, 0.5, {
      x: 0,
      y: 0,
    }, photo);

    expect(zoomedOut.x + photo.image.width * zoomedOut.scale).toBeGreaterThanOrEqual(photo.stage.width);
    expect(zoomedOut.y + photo.image.height * zoomedOut.scale).toBeGreaterThanOrEqual(photo.stage.height);
  });

  it('stops at the fitted size and at the maximum zoom', () => {
    const center = {
      x: 500,
      y: 300,
    };

    expect(zoomViewTo(getFitView(photo), 0.01, center, photo)).toEqual(getFitView(photo));
    expect(zoomViewTo(getFitView(photo), 1000, center, {
      ...photo,
      pixelRatio: 2,
    }).scale).toBe(8);
  });
});

describe('getDetailScale', () => {
  it('shows a large image at 100% and enlarges one that already fits', () => {
    expect(getDetailScale(photo)).toBe(1);
    expect(getDetailScale(icon)).toBe(4);
  });
});

describe('isViewPannable', () => {
  it('is pannable only when the image is larger than the stage', () => {
    const fitView = getFitView(photo);

    expect(isViewPannable(fitView, photo)).toBe(false);
    expect(isViewPannable({
      ...fitView,
      scale: 0.25,
    }, photo)).toBe(true);
  });
});

describe('getWheelZoomFactor', () => {
  it('zooms in on scroll up by a similar step for pixel and line deltas', () => {
    const pixelFactor = getWheelZoomFactor(-100, 'pixel', false);
    const lineFactor = getWheelZoomFactor(-3, 'line', false);

    expect(pixelFactor).toBeGreaterThan(1);
    expect(lineFactor).toBeCloseTo(pixelFactor, 1);
  });

  it('makes small pinch deltas stronger but not a mouse wheel turned with Ctrl held', () => {
    expect(getWheelZoomFactor(-4, 'pixel', true)).toBeGreaterThan(getWheelZoomFactor(-4, 'pixel', false));
    expect(getWheelZoomFactor(-120, 'pixel', true)).toBe(getWheelZoomFactor(-120, 'pixel', false));
  });
});
