<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, onBeforeUnmount, ref } from 'vue';
import { useResizeObserver } from '@vueuse/core';
import type { ImageViewController } from '@/modules/quick-view/composables/use-image-view';
import {
  getWheelZoomFactor,
  type Point,
  type WheelDeltaUnit,
} from '@/modules/quick-view/utils/image-view-geometry';

const props = defineProps<{
  src: string;
  alt: string;
  canBeTransparent: boolean;
  controller: ImageViewController;
}>();

const emit = defineEmits<{
  error: [];
}>();

const { view, isPannable } = props.controller;
const stageRef = ref<HTMLElement | null>(null);
const dragOrigin = ref<Point | null>(null);
let isUnmounted = false;

const imageStyle = computed(() => {
  const imageSize = props.controller.imageSize.value;

  if (!view.value || !imageSize) {
    return { visibility: 'hidden' as const };
  }

  return {
    width: `${imageSize.width * view.value.scale}px`,
    height: `${imageSize.height * view.value.scale}px`,
    transform: `translate(${view.value.x}px, ${view.value.y}px)`,
  };
});

useResizeObserver(stageRef, ([entry]) => {
  props.controller.setStageSize({
    width: entry.contentRect.width,
    height: entry.contentRect.height,
  });
});

async function handleLoad(event: Event) {
  const image = event.target as HTMLImageElement;

  // Showing the image before it is decoded flashes the transparency grid.
  await image.decode().catch(() => undefined);

  if (isUnmounted) {
    return;
  }

  const stage = stageRef.value;

  props.controller.setImageSize({
    width: image.naturalWidth || stage?.clientWidth || 1,
    height: image.naturalHeight || stage?.clientHeight || 1,
  });
}

function getStagePoint(event: MouseEvent): Point {
  const bounds = stageRef.value?.getBoundingClientRect();

  return {
    x: event.clientX - (bounds?.left ?? 0),
    y: event.clientY - (bounds?.top ?? 0),
  };
}

function getWheelDeltaUnit(event: WheelEvent): WheelDeltaUnit {
  if (event.deltaMode === WheelEvent.DOM_DELTA_LINE) {
    return 'line';
  }

  return event.deltaMode === WheelEvent.DOM_DELTA_PAGE ? 'page' : 'pixel';
}

function handleWheel(event: WheelEvent) {
  props.controller.zoomBy(
    getWheelZoomFactor(event.deltaY, getWheelDeltaUnit(event), event.ctrlKey),
    getStagePoint(event),
  );
}

function handlePointerDown(event: PointerEvent) {
  if (event.button !== 0 || !view.value || !isPannable.value) {
    return;
  }

  stageRef.value?.setPointerCapture(event.pointerId);
  dragOrigin.value = {
    x: event.clientX - view.value.x,
    y: event.clientY - view.value.y,
  };
}

function handlePointerMove(event: PointerEvent) {
  if (dragOrigin.value) {
    props.controller.moveTo({
      x: event.clientX - dragOrigin.value.x,
      y: event.clientY - dragOrigin.value.y,
    });
  }
}

function stopDragging() {
  dragOrigin.value = null;
}

onBeforeUnmount(() => {
  isUnmounted = true;
  props.controller.setImageSize(null);
});
</script>

<template>
  <div
    ref="stageRef"
    class="quick-view-image"
    :class="{
      'quick-view-image--pannable': isPannable,
      'quick-view-image--dragging': dragOrigin,
    }"
    @wheel.prevent="handleWheel"
    @pointerdown="handlePointerDown"
    @pointermove="handlePointerMove"
    @pointerup="stopDragging"
    @pointercancel="stopDragging"
    @lostpointercapture="stopDragging"
    @dblclick="controller.toggleFit(getStagePoint($event))"
  >
    <img
      class="quick-view-image__content"
      :class="{ 'quick-view-image__content--grid': canBeTransparent }"
      :src="src"
      :alt="alt"
      :style="imageStyle"
      draggable="false"
      @load="handleLoad"
      @error="emit('error')"
    >
  </div>
</template>

<style scoped>
.quick-view-image {
  position: relative;
  overflow: hidden;
  width: 100%;
  height: 100%;
  touch-action: none;
  user-select: none;
}

.quick-view-image--pannable {
  cursor: grab;
}

.quick-view-image--dragging {
  cursor: grabbing;
}

.quick-view-image__content {
  position: absolute;
  top: 0;
  left: 0;
  max-width: none;
}

.quick-view-image__content--grid {
  background: repeating-conic-gradient(hsl(0deg 0% 50% / 38%) 0 25%, hsl(0deg 0% 50% / 22%) 0 50%) 0 0 / 16px 16px;
}
</style>
