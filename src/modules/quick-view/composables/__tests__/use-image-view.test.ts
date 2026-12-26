// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { effectScope } from 'vue';
import { describe, expect, it } from 'vitest';
import { useImageView } from '../use-image-view';

function createImageView() {
  const imageView = effectScope().run(() => useImageView())!;

  imageView.setStageSize({
    width: 1000,
    height: 600,
  });
  imageView.setImageSize({
    width: 4000,
    height: 3000,
  });

  return imageView;
}

describe('useImageView', () => {
  it('refits a fitted image but keeps the zoom level of a zoomed one when the stage resizes', () => {
    const imageView = createImageView();

    imageView.setStageSize({
      width: 500,
      height: 300,
    });
    expect(imageView.zoomPercent.value).toBe(10);

    imageView.zoomToActualSize();
    imageView.setStageSize({
      width: 800,
      height: 600,
    });
    expect(imageView.zoomPercent.value).toBe(100);
    expect(imageView.isFitted.value).toBe(false);
  });

  it('opens the next image fitted after the previous one was zoomed', () => {
    const imageView = createImageView();

    imageView.zoomToActualSize();
    imageView.setImageSize(null);
    expect(imageView.zoomPercent.value).toBeNull();

    imageView.setImageSize({
      width: 2000,
      height: 600,
    });
    expect(imageView.zoomPercent.value).toBe(50);
    expect(imageView.isFitted.value).toBe(true);
  });

  it('becomes fitted when the stage grows past a zoomed image', () => {
    const imageView = createImageView();

    imageView.zoomBy(1.5);
    expect(imageView.isFitted.value).toBe(false);

    imageView.setStageSize({
      width: 4000,
      height: 2400,
    });
    expect(imageView.isFitted.value).toBe(true);
    expect(imageView.zoomPercent.value).toBe(80);
  });
});
