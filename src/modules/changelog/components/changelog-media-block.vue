<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, ref } from 'vue';
import { Skeleton } from '@/components/ui/skeleton';
import type { ResolvedChangelogMedia } from '@/modules/changelog/composables/use-changelog-media';
import { getVideoMimeType, type ChangelogMedia } from '@/modules/changelog/utils/changelog-media';

const props = defineProps<{
  media: ChangelogMedia;
  resolvedMedia: ResolvedChangelogMedia;
}>();

const isShown = ref(false);
const isVideo = computed(() => getVideoMimeType(props.media.path) !== null);
</script>

<template>
  <div
    v-if="resolvedMedia.status !== 'unavailable'"
    class="changelog-media-block"
    :class="{ 'changelog-media-block--pending': !isShown }"
  >
    <Skeleton
      v-if="resolvedMedia.status === 'loading'"
      class="changelog-media-block__placeholder"
    />
    <video
      v-else-if="isVideo"
      class="changelog-media-block__video"
      :src="resolvedMedia.url"
      controls
      muted
      loop
      playsinline
      @loadedmetadata="isShown = true"
      @error="isShown = true"
    />
    <img
      v-else
      class="changelog-media-block__image"
      :src="resolvedMedia.url"
      :alt="media.alt"
      @load="isShown = true"
      @error="isShown = true"
    >
  </div>
</template>

<style>
.changelog-media-block {
  overflow: hidden;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-lg);
  margin: 24px;
  box-shadow: 0 2px 24px rgb(0 0 0 / 20%);
}

.changelog-media-block--pending {
  aspect-ratio: 16 / 9;
}

.changelog-media-block__placeholder {
  height: 100%;
}

.changelog-media-block__image,
.changelog-media-block__video {
  width: 100%;
  transition: opacity var(--motion-standard) var(--motion-ease);
}

.changelog-media-block__image {
  object-fit: cover;
}

.changelog-media-block__video {
  display: block;
}

.changelog-media-block--pending .changelog-media-block__image,
.changelog-media-block--pending .changelog-media-block__video {
  opacity: 0;
}

@media (width <= 768px) {
  .changelog-media-block--pending {
    height: 180px;
    aspect-ratio: auto;
  }

  .changelog-media-block__image {
    height: 180px;
  }

  .changelog-media-block__video {
    max-height: 280px;
  }
}
</style>
