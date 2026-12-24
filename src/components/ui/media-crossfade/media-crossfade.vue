<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue';
import type { CSSProperties } from 'vue';
import { motion } from '@/utils/motion';
import MediaCrossfadeLayer from './media-crossfade-layer.vue';

type MediaLayer = {
  id: number;
  src: string;
  type: 'image' | 'video';
  style?: CSSProperties;
  isVisible: boolean;
};

const props = defineProps<{
  src: string;
  type: 'image' | 'video';
  mediaClass?: string;
  mediaStyle?: CSSProperties;
  paused?: boolean;
}>();

const emit = defineEmits<{
  error: [src: string];
}>();

const layers = ref<MediaLayer[]>([]);
let lastLayerId = 0;
let cleanupTimeout: ReturnType<typeof setTimeout> | null = null;

watch(
  [() => props.src, () => props.type, () => props.mediaStyle],
  () => {
    const visibleLayers = layers.value.filter(layer => layer.isVisible);
    const topVisibleLayer = visibleLayers[visibleLayers.length - 1];

    if (!props.src) {
      layers.value = [];
      return;
    }

    if (topVisibleLayer?.src === props.src) {
      topVisibleLayer.style = props.mediaStyle;
      layers.value = visibleLayers;
      return;
    }

    const pendingLayer = layers.value.find(layer => !layer.isVisible && layer.src === props.src);

    if (pendingLayer) {
      pendingLayer.style = props.mediaStyle;
      return;
    }

    lastLayerId += 1;
    layers.value = [...visibleLayers, {
      id: lastLayerId,
      src: props.src,
      type: props.type,
      style: props.mediaStyle,
      isVisible: visibleLayers.length === 0,
    }];
  },
  { immediate: true },
);

function showLayer(id: number) {
  const readyLayer = layers.value.find(layer => layer.id === id);

  if (!readyLayer || readyLayer.isVisible) {
    return;
  }

  readyLayer.isVisible = true;
  clearCleanupTimeout();
  cleanupTimeout = setTimeout(() => {
    const topVisibleIndex = layers.value.map(layer => layer.isVisible).lastIndexOf(true);
    layers.value = layers.value.slice(Math.max(0, topVisibleIndex));
  }, motion.value.layout * 2);
}

function handleLayerError(failedLayer: MediaLayer) {
  layers.value = layers.value.filter(layer => layer.id !== failedLayer.id);
  emit('error', failedLayer.src);
}

function clearCleanupTimeout() {
  if (cleanupTimeout) {
    clearTimeout(cleanupTimeout);
    cleanupTimeout = null;
  }
}

onBeforeUnmount(clearCleanupTimeout);
</script>

<template>
  <div class="media-crossfade">
    <div
      v-for="layer in layers"
      :key="layer.id"
      class="media-crossfade__layer"
      :class="{ 'media-crossfade__layer--visible': layer.isVisible }"
    >
      <MediaCrossfadeLayer
        :src="layer.src"
        :type="layer.type"
        :media-class="mediaClass"
        :media-style="layer.style"
        :paused="paused"
        @ready="showLayer(layer.id)"
        @error="handleLayerError(layer)"
      />
    </div>
  </div>
</template>

<style>
.media-crossfade {
  position: relative;
  width: 100%;
  height: 100%;
}

.media-crossfade__layer {
  position: absolute;
  inset: 0;
  opacity: 0;
  transition: opacity calc(var(--motion-layout) * 2) ease-in-out;
}

.media-crossfade__layer--visible {
  opacity: 1;
}
</style>
