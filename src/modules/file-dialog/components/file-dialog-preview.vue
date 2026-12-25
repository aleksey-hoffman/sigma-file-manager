<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  formatBytes,
  formatDate,
  isImageFile,
} from '@/modules/navigator/components/file-browser';
import InfoPanelPreview from '@/modules/navigator/components/info-panel/info-panel-preview.vue';
import type { DirEntry } from '@/types/dir-entry';
import { getImageDimensions } from '../api';

const props = defineProps<{
  entry: DirEntry;
}>();

const { t } = useI18n();
const dimensions = ref('');

watch(() => props.entry.path, async (path) => {
  dimensions.value = '';

  if (!isImageFile(props.entry)) {
    return;
  }

  const imageSize = await getImageDimensions(path);

  if (imageSize && path === props.entry.path) {
    dimensions.value = imageSize.join(' x ');
  }
}, { immediate: true });

const details = computed(() => [
  {
    label: t('fileDialog.dimensions'),
    value: dimensions.value,
  },
  {
    label: t('fileProperties.size'),
    value: formatBytes(props.entry.size),
  },
  {
    label: t('fileProperties.modified'),
    value: formatDate(props.entry.modified_time),
  },
].filter(detail => detail.value));
</script>

<template>
  <aside class="file-dialog-preview">
    <div class="file-dialog-preview__media">
      <InfoPanelPreview :selected-entry="entry" />
    </div>
    <h2 class="file-dialog-preview__name">
      <bdi>{{ entry.name }}</bdi>
    </h2>
    <dl class="file-dialog-preview__details">
      <template
        v-for="detail in details"
        :key="detail.label"
      >
        <dt>{{ detail.label }}</dt>
        <dd>{{ detail.value }}</dd>
      </template>
    </dl>
  </aside>
</template>

<style scoped>
.file-dialog-preview {
  display: flex;
  overflow: auto;
  width: 236px;
  flex-direction: column;
  flex-shrink: 0;
  padding: 12px;
  border-inline-start: 1px solid hsl(var(--border));
  gap: 10px;
}

.file-dialog-preview__media {
  overflow: hidden;
  height: 170px;
  flex-shrink: 0;
  border-radius: var(--radius-md);
}

.file-dialog-preview__name {
  font-size: 14px;
  font-weight: 600;
  line-height: 1.35;
  overflow-wrap: anywhere;
}

.file-dialog-preview__details {
  display: grid;
  font-size: 12px;
  gap: 5px 12px;
  grid-template-columns: auto 1fr;
}

.file-dialog-preview__details dt {
  color: hsl(var(--muted-foreground));
}

.file-dialog-preview__details dd {
  text-align: end;
}

@media (width < 860px) {
  .file-dialog-preview {
    display: none;
  }
}
</style>
