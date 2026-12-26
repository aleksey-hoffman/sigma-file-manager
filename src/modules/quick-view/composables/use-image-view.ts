// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, ref, watch } from 'vue';
import { useDevicePixelRatio } from '@vueuse/core';
import {
  clampView,
  getActualSizeScale,
  getDetailScale,
  getFitView,
  isViewFitted,
  isViewPannable,
  zoomViewTo,
  type ImageView,
  type ImageViewGeometry,
  type Point,
  type Size,
} from '@/modules/quick-view/utils/image-view-geometry';

const ZOOM_STEP = 1.25;

export function useImageView() {
  const { pixelRatio } = useDevicePixelRatio();
  const stageSize = ref<Size | null>(null);
  const imageSize = ref<Size | null>(null);
  const isFitted = ref(true);
  const view = ref<ImageView | null>(null);

  const geometry = computed((): ImageViewGeometry | null => {
    if (!stageSize.value?.width || !stageSize.value.height || !imageSize.value) {
      return null;
    }

    return {
      stage: stageSize.value,
      image: imageSize.value,
      pixelRatio: pixelRatio.value,
    };
  });

  const zoomPercent = computed(() => {
    if (!view.value) {
      return null;
    }

    return Math.max(1, Math.round(view.value.scale * pixelRatio.value * 100));
  });

  const isPannable = computed(() => Boolean(
    view.value && geometry.value && isViewPannable(view.value, geometry.value),
  ));

  watch(geometry, (nextGeometry) => {
    if (!nextGeometry) {
      view.value = null;
      return;
    }

    view.value = isFitted.value || !view.value
      ? getFitView(nextGeometry)
      : zoomViewTo(view.value, view.value.scale, {
          x: 0,
          y: 0,
        }, nextGeometry);
    isFitted.value = isViewFitted(view.value, nextGeometry);
  }, { flush: 'sync' });

  function setStageSize(size: Size) {
    stageSize.value = size;
  }

  function setImageSize(size: Size | null) {
    isFitted.value = true;
    imageSize.value = size;
  }

  function zoomTo(scale: number, anchor?: Point) {
    if (!view.value || !geometry.value) {
      return;
    }

    const { stage } = geometry.value;

    view.value = zoomViewTo(view.value, scale, anchor ?? {
      x: stage.width / 2,
      y: stage.height / 2,
    }, geometry.value);
    isFitted.value = isViewFitted(view.value, geometry.value);
  }

  function zoomBy(factor: number, anchor?: Point) {
    if (view.value) {
      zoomTo(view.value.scale * factor, anchor);
    }
  }

  function fit() {
    if (geometry.value) {
      view.value = getFitView(geometry.value);
      isFitted.value = true;
    }
  }

  function zoomToActualSize() {
    if (geometry.value) {
      zoomTo(getActualSizeScale(geometry.value));
    }
  }

  function toggleFit(anchor?: Point) {
    if (!geometry.value) {
      return;
    }

    if (isFitted.value) {
      zoomTo(getDetailScale(geometry.value), anchor);
    }
    else {
      fit();
    }
  }

  function moveTo(position: Point) {
    if (view.value && geometry.value) {
      view.value = clampView({
        scale: view.value.scale,
        ...position,
      }, geometry.value);
    }
  }

  return {
    view,
    imageSize,
    isFitted,
    isPannable,
    zoomPercent,
    setStageSize,
    setImageSize,
    zoomBy,
    zoomIn: () => zoomBy(ZOOM_STEP),
    zoomOut: () => zoomBy(1 / ZOOM_STEP),
    zoomToActualSize,
    fit,
    toggleFit,
    moveTo,
  };
}

export type ImageViewController = ReturnType<typeof useImageView>;
