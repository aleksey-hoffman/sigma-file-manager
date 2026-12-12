<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';

const props = defineProps<{
  text: string;
}>();

const parts = computed(() => {
  const separatorIndex = Math.max(props.text.lastIndexOf('/'), props.text.lastIndexOf('\\'));

  if (separatorIndex <= 0 || separatorIndex === props.text.length - 1) {
    return {
      directory: '',
      name: props.text,
    };
  }

  return {
    directory: props.text.slice(0, separatorIndex),
    name: props.text.slice(separatorIndex),
  };
});
</script>

<template>
  <span class="file-unlock-path-text">
    <span
      class="file-unlock-path-text__content"
      dir="ltr"
    >
      <span
        v-if="parts.directory"
        class="file-unlock-path-text__directory"
      >{{ parts.directory }}</span>
      <span class="file-unlock-path-text__name">{{ parts.name }}</span>
    </span>
  </span>
</template>

<style>
.file-unlock-path-text {
  display: flex;
  overflow: hidden;
  min-width: 0;
  white-space: nowrap;
}

.file-unlock-path-text__content {
  display: flex;
  overflow: hidden;
  min-width: 0;
}

.file-unlock-path-text__directory {
  overflow: hidden;
  min-width: 0;
  text-overflow: ellipsis;
}

.file-unlock-path-text__name {
  overflow: hidden;
  max-width: 100%;
  flex-shrink: 0;
  text-overflow: ellipsis;
}
</style>
