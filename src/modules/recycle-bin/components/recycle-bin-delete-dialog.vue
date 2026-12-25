<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, shallowRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import DeleteConfirmDialog from '@/modules/navigator/components/file-browser/delete-confirm-dialog.vue';
import { formatBytes } from '@/modules/navigator/components/file-browser/utils';
import { useRecycleBinStore, type RecycleBinDeletion } from '@/stores/runtime/recycle-bin';

const { t } = useI18n();
const recycleBinStore = useRecycleBinStore();

// Keeps the text in place while the dialog fades out.
const shownDeletion = shallowRef<RecycleBinDeletion | null>(null);

watch(() => recycleBinStore.pendingDeletion, (deletion) => {
  if (deletion) {
    shownDeletion.value = deletion;
  }
});

const paths = computed(() =>
  shownDeletion.value?.isWholeBin
    ? []
    : (shownDeletion.value?.entries ?? []).map(entry => entry.trash_metadata.original_path ?? entry.name));

const freedSpaceNote = computed(() => {
  let totalSize = 0;

  for (const entry of shownDeletion.value?.entries ?? []) {
    const size = entry.trash_metadata.size ?? (entry.is_file ? entry.size : null);

    if (size === null) {
      return undefined;
    }

    totalSize += size;
  }

  return t('recycleBin.freesUpSpace', { size: formatBytes(totalSize) });
});
</script>

<template>
  <DeleteConfirmDialog
    :open="recycleBinStore.pendingDeletion !== null"
    :title="shownDeletion?.isWholeBin ? t('recycleBin.empty') : undefined"
    :paths="paths"
    :item-count="shownDeletion?.entries.length"
    :note="shownDeletion?.isWholeBin ? freedSpaceNote : undefined"
    :confirm-text="shownDeletion?.isWholeBin ? t('recycleBin.empty') : undefined"
    @update:open="recycleBinStore.cancelDeletion"
    @confirm="recycleBinStore.confirmDeletion"
  />
</template>
