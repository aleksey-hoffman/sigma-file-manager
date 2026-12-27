<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, inject } from 'vue';
import { useI18n } from 'vue-i18n';
import { save as saveDialog } from '@tauri-apps/plugin-dialog';
import type { DirEntry } from '@/types/dir-entry';
import { ContextMenuSub } from 'reka-ui';
import {
  ContextMenuItem,
  ContextMenuSubTrigger,
  ContextMenuSubContent,
} from '@/components/ui/context-menu';
import { FileArchiveIcon, PackageOpenIcon } from '@lucide/vue';
import {
  COMPRESS_FORMATS,
  type CompressFormat,
  ensureCompressExtension,
  getArchiveNameStem,
  isArchiveFileName,
} from '@/utils/archive-name';
import { getParentDirectory, joinPath } from '@/utils/normalize-path';
import { FILE_BROWSER_CONTEXT_KEY } from './composables/use-file-browser-context';
import { useArchiveExtraction } from './composables/use-archive-extraction';

const props = defineProps<{
  selectedEntries: DirEntry[];
}>();

const { t } = useI18n();

const fileBrowserContext = inject(FILE_BROWSER_CONTEXT_KEY, undefined);
const {
  getNamedFolderLabel,
  startArchiveJob,
  extractHere,
  extractToNamedFolder,
  extractToPicker,
} = useArchiveExtraction(fileBrowserContext);

const parentDirectory = computed(() => {
  if (fileBrowserContext) {
    return fileBrowserContext.currentPath.value;
  }

  const firstEntry = props.selectedEntries[0];
  return firstEntry ? getParentDirectory(firstEntry.path) : undefined;
});

const archiveEntry = computed(() => {
  const [entry] = props.selectedEntries;

  if (props.selectedEntries.length !== 1 || entry.is_dir || !isArchiveFileName(entry.name)) {
    return null;
  }

  return entry;
});

const showCompressSubmenu = computed(() => props.selectedEntries.length > 0 && !archiveEntry.value);

const compressNameStem = computed(() => (
  props.selectedEntries.length === 1
    ? props.selectedEntries[0].name
    : getArchiveNameStem(t('archive.multiSelectionArchiveFileName'))
));

function getCompressName(format: CompressFormat): string {
  return `${compressNameStem.value}.${format}`;
}

async function compress(destinationPath: string, label: string, displayName: string) {
  await startArchiveJob(
    {
      kind: 'compress',
      sourcePaths: props.selectedEntries.map(entry => entry.path),
      destinationPath,
    },
    label,
    displayName,
  );
}

async function handleCompressQuick(format: CompressFormat) {
  if (!parentDirectory.value) {
    return;
  }

  const name = getCompressName(format);
  await compress(joinPath(parentDirectory.value, name), t('archive.compressQuick', { name }), name);
}

async function handleCompressWithDialog() {
  const savedPath = await saveDialog({
    title: t('archive.saveArchiveTitle'),
    defaultPath: parentDirectory.value
      ? joinPath(parentDirectory.value, getCompressName('zip'))
      : undefined,
    filters: COMPRESS_FORMATS.map(format => ({
      name: t('archive.archiveFilterName', { format }),
      extensions: [format],
    })),
  });

  if (savedPath) {
    await compress(
      ensureCompressExtension(savedPath),
      t('archive.compressWithDialog'),
      getCompressName('zip'),
    );
  }
}
</script>

<template>
  <ContextMenuSub v-if="archiveEntry">
    <ContextMenuSubTrigger class="file-browser-archive-submenu__trigger">
      <PackageOpenIcon :size="16" />
      <span>{{ t('archive.extract') }}</span>
    </ContextMenuSubTrigger>
    <ContextMenuSubContent class="file-browser-archive-submenu">
      <ContextMenuItem
        :disabled="!parentDirectory"
        @select="extractHere(archiveEntry, parentDirectory!)"
      >
        {{ t('archive.extractHere') }}
      </ContextMenuItem>
      <ContextMenuItem @select="extractToNamedFolder(archiveEntry)">
        {{ getNamedFolderLabel(archiveEntry) }}
      </ContextMenuItem>
      <ContextMenuItem @select="extractToPicker(archiveEntry)">
        {{ t('archive.extractToPicker') }}
      </ContextMenuItem>
    </ContextMenuSubContent>
  </ContextMenuSub>

  <ContextMenuSub v-if="showCompressSubmenu">
    <ContextMenuSubTrigger class="file-browser-archive-submenu__trigger">
      <FileArchiveIcon :size="16" />
      <span>{{ t('archive.compress') }}</span>
    </ContextMenuSubTrigger>
    <ContextMenuSubContent class="file-browser-archive-submenu">
      <ContextMenuItem @select="handleCompressWithDialog">
        {{ t('archive.compressWithDialog') }}
      </ContextMenuItem>
      <ContextMenuItem
        v-for="format in COMPRESS_FORMATS"
        :key="format"
        @select="handleCompressQuick(format)"
      >
        {{ t('archive.compressQuick', { name: getCompressName(format) }) }}
      </ContextMenuItem>
    </ContextMenuSubContent>
  </ContextMenuSub>
</template>

<style>
.file-browser-archive-submenu {
  min-width: 220px;
  padding: 8px;
}

.file-browser-archive-submenu__trigger {
  display: flex;
  align-items: center;
  gap: 8px;
}
</style>
