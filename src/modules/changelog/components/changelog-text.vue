<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import ChangelogMediaBlock from '@/modules/changelog/components/changelog-media-block.vue';
import type { ResolvedChangelogMedia } from '@/modules/changelog/composables/use-changelog-media';
import type { ChangelogMedia } from '@/modules/changelog/utils/changelog-media';

export type ChangelogBlock
  = | {
    type: 'html';
    html: string;
  }
  | {
    type: 'media';
    media: ChangelogMedia;
  };

defineProps<{
  blocks: ChangelogBlock[];
  resolveMedia: (mediaPath: string) => ResolvedChangelogMedia;
}>();
</script>

<template>
  <div>
    <template
      v-for="(block, blockIndex) in blocks"
      :key="blockIndex"
    >
      <ChangelogMediaBlock
        v-if="block.type === 'media'"
        :media="block.media"
        :resolved-media="resolveMedia(block.media.path)"
      />
      <div
        v-else
        v-html="block.html"
      />
    </template>
  </div>
</template>
