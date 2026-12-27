<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { FolderDownIcon, FolderInputIcon, FolderPlusIcon, PackageOpenIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import { getParentDirectory, getPathLeafName } from '@/utils/normalize-path';
import { useArchiveExtraction } from './composables/use-archive-extraction';

const props = defineProps<{
  archivePath: string;
}>();

const { t } = useI18n();
const { getNamedFolderLabel, extractHere, extractToNamedFolder, extractToPicker } = useArchiveExtraction();
const archive = computed(() => ({
  path: props.archivePath,
  name: getPathLeafName(props.archivePath),
}));
</script>

<template>
  <Tooltip>
    <DropdownMenu>
      <TooltipTrigger as-child>
        <DropdownMenuTrigger as-child>
          <Button
            variant="ghost"
            class="file-browser-toolbar-extract-button"
            :aria-label="t('archive.browse.extractAll')"
          >
            <PackageOpenIcon class="file-browser-toolbar-extract-button__icon" />
            <span class="file-browser-toolbar-extract-button__text">{{ t('archive.browse.extractAll') }}</span>
          </Button>
        </DropdownMenuTrigger>
      </TooltipTrigger>
      <TooltipContent>
        {{ t('archive.browse.extractAll') }}
      </TooltipContent>
      <DropdownMenuContent
        align="end"
        side="bottom"
        class="file-browser-toolbar-extract-button__dropdown"
      >
        <DropdownMenuItem @select="extractToNamedFolder(archive)">
          <FolderPlusIcon :size="14" />
          <span class="file-browser-toolbar-extract-button__label">{{ getNamedFolderLabel(archive) }}</span>
        </DropdownMenuItem>
        <DropdownMenuItem @select="extractHere(archive, getParentDirectory(archivePath))">
          <FolderDownIcon :size="14" />
          <span class="file-browser-toolbar-extract-button__label">{{ t('archive.browse.extractBesideArchive') }}</span>
        </DropdownMenuItem>
        <DropdownMenuItem @select="extractToPicker(archive)">
          <FolderInputIcon :size="14" />
          <span class="file-browser-toolbar-extract-button__label">{{ t('archive.extractToPicker') }}</span>
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  </Tooltip>
</template>

<style scoped>
.file-browser-toolbar-extract-button {
  height: 36px;
  padding: 0 9px;
  gap: 8px;
}

.file-browser-toolbar-extract-button__icon {
  width: 18px;
  height: 18px;
}

.file-browser-toolbar-extract-button__text {
  font-size: 13px;
  white-space: nowrap;
}

.file-browser-toolbar-extract-button__dropdown {
  min-width: 200px;
  max-width: min(420px, calc(100vw - 32px));
}

.file-browser-toolbar-extract-button__dropdown :deep(.sigma-ui-dropdown-menu-item) {
  gap: 8px;
}

.file-browser-toolbar-extract-button__label {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

@container (width < 600px) {
  .file-browser-toolbar-extract-button__text {
    display: none;
  }
}
</style>
