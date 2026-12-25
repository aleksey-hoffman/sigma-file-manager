<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue';
import type { CSSProperties } from 'vue';

const props = defineProps<{
  src: string;
  type: 'image' | 'video';
  mediaClass?: string;
  mediaStyle?: CSSProperties;
  paused?: boolean;
}>();

const emit = defineEmits<{
  ready: [];
  error: [];
}>();

const videoRef = ref<HTMLVideoElement | null>(null);

watch([() => props.paused, videoRef], ([paused, video]) => {
  if (!video) {
    return;
  }

  if (paused) {
    video.pause();
  }
  else {
    void video.play().catch(() => {});
  }
});

async function handleImageLoad(event: Event) {
  // Decoding ahead keeps a large image from stalling the first frames of the transition.
  await (event.target as HTMLImageElement).decode().catch(() => {});
  emit('ready');
}

onBeforeUnmount(() => {
  const video = videoRef.value;

  if (video) {
    // Without this the browser keeps the file and the decoder open until garbage collection.
    video.pause();
    video.removeAttribute('src');
    video.load();
  }
});
</script>

<template>
  <img
    v-if="type === 'image'"
    :src="src"
    :class="mediaClass"
    :style="mediaStyle"
    alt=""
    @load="handleImageLoad"
    @error="emit('error')"
  >
  <video
    v-else
    ref="videoRef"
    :src="src"
    :class="mediaClass"
    :style="mediaStyle"
    preload="auto"
    loop
    muted
    playsinline
    @loadeddata="emit('ready')"
    @error="emit('error')"
  />
</template>
