<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { BrushCleaningIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import { useRecycleBinStore } from '@/stores/runtime/recycle-bin';
import { useFileBrowserContext } from './composables/use-file-browser-context';

const { t } = useI18n();
const ctx = useFileBrowserContext();
const recycleBinStore = useRecycleBinStore();
</script>

<template>
  <Tooltip>
    <TooltipTrigger as-child>
      <Button
        variant="ghost"
        class="file-browser-toolbar-empty-bin-button"
        :disabled="ctx.directoryEntryCount.value === 0"
        @click="recycleBinStore.requestEmpty"
      >
        <BrushCleaningIcon class="file-browser-toolbar-empty-bin-button__icon" />
        <span class="file-browser-toolbar-empty-bin-button__text">{{ t('recycleBin.empty') }}</span>
      </Button>
    </TooltipTrigger>
    <TooltipContent>
      {{ t('recycleBin.empty') }}
    </TooltipContent>
  </Tooltip>
</template>

<style scoped>
.file-browser-toolbar-empty-bin-button {
  height: 36px;
  padding: 0 9px;
  gap: 8px;
}

.file-browser-toolbar-empty-bin-button__icon {
  width: 18px;
  height: 18px;
}

.file-browser-toolbar-empty-bin-button__text {
  font-size: 13px;
  white-space: nowrap;
}

@container (width < 600px) {
  .file-browser-toolbar-empty-bin-button__text {
    display: none;
  }
}
</style>
