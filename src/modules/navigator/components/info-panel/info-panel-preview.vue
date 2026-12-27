<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import {
  CropIcon,
  FolderIcon,
  FolderOpenIcon,
  FileIcon,
  FileImageIcon,
  FileTextIcon,
  Loader2Icon,
  ProportionsIcon,
} from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { formatBytes } from '@/modules/navigator/components/file-browser/utils';
import { useInfoPanelImagePreview } from '@/modules/navigator/components/info-panel/composables/use-info-panel-image-preview';
import { useInfoPanelPreviewGate } from '@/modules/navigator/components/info-panel/composables/use-info-panel-preview-gate';
import { useInfoPanelVideoPreview } from '@/modules/navigator/components/info-panel/composables/use-info-panel-video-preview';
import { useShellThumbnails } from '@/modules/navigator/components/file-browser/composables/use-shell-thumbnails';
import { useMediaFit } from '@/modules/navigator/composables/use-media-fit';
import UbuntuWslIcon from '@/components/icons/ubuntu-wsl-icon.vue';
import { ScrollArea } from '@/components/ui/scroll-area';
import { isWslPath } from '@/utils/normalize-path';
import type { DirEntry } from '@/types/dir-entry';
import { useShortcutsStore } from '@/stores/runtime/shortcuts';
import { decodeTextFileBytesWithEncoding } from '@/utils/decode-text-file-bytes';
import { isInsideArchive } from '@/utils/archive-paths';
import { getPathsOnDisk } from '@/utils/archive-temp-copies';

const { t } = useI18n();

interface ReadTextPreviewResult {
  bytes: number[];
  truncated: boolean;
}

const INFO_PANEL_TEXT_PREVIEW_MAX_BYTES = 48 * 1024;

const props = defineProps<{
  selectedEntry: DirEntry | null;
  isCurrentDir?: boolean;
}>();

const unpackedEntry = ref<DirEntry | null>(null);
const unpackedFrom = ref<string | null>(null);

/** A file in an archive is shown from its temporary copy once the user asked for it. */
const previewEntry = computed(() => (
  unpackedFrom.value !== null && props.selectedEntry?.path === unpackedFrom.value
    ? unpackedEntry.value
    : props.selectedEntry
));

const {
  previewRef,
  isImageFile,
  mediaSrc,
  imagePreviewSrc,
} = useInfoPanelImagePreview(previewEntry);

const {
  videoPreviewRef,
  isVideoFile,
  muteVideoPreviewByDefault,
} = useInfoPanelVideoPreview(previewEntry);

const {
  previewFileType: infoPanelPreviewKind,
  previewBlockReason,
  isPreviewReady,
  loadPreview,
} = useInfoPanelPreviewGate(previewEntry);

async function loadBlockedPreview() {
  const entry = props.selectedEntry;

  if (previewBlockReason.value !== 'insideArchive' || !entry) {
    loadPreview();
    return;
  }

  const pathsOnDisk = await getPathsOnDisk([entry.path]);

  if (!pathsOnDisk || props.selectedEntry?.path !== entry.path) {
    return;
  }

  unpackedEntry.value = {
    ...entry,
    path: pathsOnDisk[0],
  };
  unpackedFrom.value = entry.path;
  await nextTick();
  loadPreview();
}

const { getShellThumbnail } = useShellThumbnails();
const shellThumbnail = computed(() => previewEntry.value && !infoPanelPreviewKind.value && !isInsideArchive(previewEntry.value.path)
  ? getShellThumbnail(previewEntry.value)
  : undefined);

const { mediaFit, alternativeMediaFit, toggleMediaFit } = useMediaFit('navigator.infoPanel.mediaFit');
const mediaFitToggleLabel = computed(() => t(`settings.infoPanel.mediaFitOptions.${alternativeMediaFit.value}`));
const showMediaFitToggle = computed(() => {
  if (!previewEntry.value || previewEntry.value.is_dir || previewBlockReason.value) {
    return false;
  }

  return isImageFile.value ? Boolean(imagePreviewSrc.value) : isVideoFile.value || Boolean(shellThumbnail.value);
});

const shortcutsStore = useShortcutsStore();
const quickViewShortcutLabel = computed(() => shortcutsStore.getShortcutLabel('quickView'));

const blockedPreviewMessage = computed(() => {
  if (previewBlockReason.value === 'tooLarge') {
    return t('infoPanel.preview.tooLarge', {
      size: formatBytes(previewEntry.value?.size ?? 0),
    });
  }

  if (previewBlockReason.value === 'onlineOnly') {
    return t('infoPanel.preview.onlineOnly');
  }

  if (previewBlockReason.value === 'insideArchive') {
    return t('archive.browse.previewHint');
  }

  return t('infoPanel.preview.disabled');
});

const textPreviewContent = ref('');
const textPreviewLoading = ref(false);
const textPreviewFailed = ref(false);
let textPreviewRequestSequence = 0;

const showWslDirectoryIcon = computed(() => {
  if (!previewEntry.value?.is_dir) return false;

  return isWslPath(previewEntry.value.path);
});

watch(
  [() => previewEntry.value?.path, isPreviewReady],
  async () => {
    const entryAtStart = previewEntry.value;
    const pathAtStart = entryAtStart?.path;

    textPreviewContent.value = '';
    textPreviewFailed.value = false;
    textPreviewLoading.value = false;

    if (!pathAtStart || entryAtStart?.is_dir || !isPreviewReady.value) {
      return;
    }

    await nextTick();

    if (previewEntry.value?.path !== pathAtStart) {
      return;
    }

    if (infoPanelPreviewKind.value === 'text') {
      textPreviewLoading.value = true;
      const requestSequence = ++textPreviewRequestSequence;

      try {
        const preview = await invoke<ReadTextPreviewResult>('read_text_preview', {
          path: pathAtStart,
          maxBytes: INFO_PANEL_TEXT_PREVIEW_MAX_BYTES,
        });

        if (requestSequence !== textPreviewRequestSequence || previewEntry.value?.path !== pathAtStart) {
          return;
        }

        const bytes = new Uint8Array(preview.bytes);
        const { text } = decodeTextFileBytesWithEncoding(bytes);
        textPreviewContent.value = preview.truncated ? `${text}\n...` : text;
      }
      catch {
        if (requestSequence !== textPreviewRequestSequence || previewEntry.value?.path !== pathAtStart) {
          return;
        }

        textPreviewFailed.value = true;
      }
      finally {
        if (requestSequence === textPreviewRequestSequence && previewEntry.value?.path === pathAtStart) {
          textPreviewLoading.value = false;
        }
      }
    }
  },
  { immediate: true },
);
</script>

<template>
  <div
    class="info-panel-preview"
    :class="{ 'info-panel-preview--media-contain': mediaFit === 'contain' }"
  >
    <div
      v-if="!selectedEntry"
      class="info-panel-preview__placeholder"
    >
      <FileIcon :size="48" />
    </div>
    <div
      v-else-if="selectedEntry.is_dir"
      class="info-panel-preview__placeholder"
    >
      <UbuntuWslIcon
        v-if="showWslDirectoryIcon"
        :size="48"
        class="info-panel-preview__icon--folder"
      />
      <component
        v-else
        :is="isCurrentDir ? FolderOpenIcon : FolderIcon"
        :size="48"
        class="info-panel-preview__icon--folder"
      />
    </div>
    <div
      v-else-if="previewBlockReason"
      class="info-panel-preview__blocked animate-fade-in"
    >
      <p class="info-panel-preview__blocked-message">
        {{ blockedPreviewMessage }}
      </p>
      <Button
        size="sm"
        variant="secondary"
        @click="loadBlockedPreview"
      >
        {{ t('infoPanel.preview.load') }}
      </Button>
      <p
        v-if="quickViewShortcutLabel"
        class="info-panel-preview__blocked-hint"
      >
        <i18n-t
          keypath="infoPanel.preview.quickViewHint"
          tag="span"
        >
          <template #shortcut>
            <kbd class="info-panel-preview__shortcut">{{ quickViewShortcutLabel }}</kbd>
          </template>
        </i18n-t>
      </p>
    </div>
    <div
      v-else-if="isImageFile"
      ref="previewRef"
      class="info-panel-preview__media-container"
    >
      <img
        v-if="imagePreviewSrc"
        :src="imagePreviewSrc"
        :alt="selectedEntry.name"
        class="info-panel-preview__image animate-fade-in"
      >
      <FileImageIcon
        v-else
        :size="48"
        class="info-panel-preview__image-placeholder animate-fade-in"
      />
    </div>
    <div
      v-else-if="isVideoFile"
      class="info-panel-preview__media-container"
    >
      <video
        ref="videoPreviewRef"
        :src="mediaSrc"
        class="info-panel-preview__video animate-fade-in"
        controls
        preload="metadata"
        :muted="muteVideoPreviewByDefault"
      />
    </div>
    <div
      v-else-if="infoPanelPreviewKind === 'audio'"
      class="info-panel-preview__media-container info-panel-preview__media-container--audio"
    >
      <audio
        :src="mediaSrc"
        class="info-panel-preview__audio animate-fade-in"
        controls
        preload="metadata"
      />
    </div>
    <div
      v-else-if="infoPanelPreviewKind === 'pdf'"
      class="info-panel-preview__media-container"
    >
      <iframe
        v-if="isPreviewReady"
        :src="mediaSrc"
        :title="t('infoPanel.preview.pdfFrameTitle')"
        class="info-panel-preview__pdf animate-fade-in"
      />
      <FileTextIcon
        v-else
        :size="48"
        class="info-panel-preview__image-placeholder"
      />
    </div>
    <div
      v-else-if="infoPanelPreviewKind === 'text'"
      class="info-panel-preview__text-shell animate-fade-in"
    >
      <div
        v-if="textPreviewLoading"
        class="info-panel-preview__text-status"
      >
        <Loader2Icon
          :size="32"
          class="info-panel-preview__spinner"
        />
      </div>
      <div
        v-else-if="textPreviewFailed"
        class="info-panel-preview__text-status"
      >
        <FileIcon :size="48" />
      </div>
      <ScrollArea
        v-else
        class="info-panel-preview__text-scroll"
      >
        <div class="info-panel-preview__text-body">
          {{ textPreviewContent }}
        </div>
      </ScrollArea>
    </div>
    <div
      v-else-if="shellThumbnail"
      class="info-panel-preview__media-container"
    >
      <img
        :src="shellThumbnail"
        :alt="selectedEntry.name"
        class="info-panel-preview__image animate-fade-in"
      >
    </div>
    <div
      v-else
      class="info-panel-preview__placeholder animate-fade-in"
    >
      <FileIcon :size="48" />
    </div>
    <Tooltip v-if="showMediaFitToggle">
      <TooltipTrigger as-child>
        <Button
          size="sm"
          variant="secondary"
          class="info-panel-preview__media-fit-toggle"
          :aria-label="mediaFitToggleLabel"
          @mousedown.prevent
          @click="toggleMediaFit"
        >
          <component
            :is="mediaFit === 'contain' ? CropIcon : ProportionsIcon"
            :size="14"
          />
        </Button>
      </TooltipTrigger>
      <TooltipContent>
        {{ mediaFitToggleLabel }}
      </TooltipContent>
    </Tooltip>
  </div>
</template>

<style scoped>
.info-panel-preview {
  position: relative;
  display: flex;
  overflow: hidden;
  width: 100%;
  height: 100%;
  min-height: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
  background-color: hsl(var(--background-3));
}

.info-panel-preview__placeholder {
  display: flex;
  align-items: center;
  justify-content: center;
  color: hsl(var(--muted-foreground) / 30%);
}

.info-panel-preview__blocked {
  display: flex;
  max-width: 100%;
  box-sizing: border-box;
  flex-direction: column;
  align-items: center;
  padding: 12px 16px;
  gap: 8px;
  text-align: center;
}

.info-panel-preview__image-placeholder {
  color: hsl(var(--muted-foreground) / 30%);
}

.info-panel-preview__blocked-message,
.info-panel-preview__blocked-hint {
  margin: 0;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  line-height: 1.4;
}

.info-panel-preview__blocked-hint {
  color: hsl(var(--muted-foreground) / 70%);
  font-size: 11px;
}

.info-panel-preview__shortcut {
  padding: 0 4px;
  border-radius: calc(var(--radius-sm) - 1px);
  background-color: hsl(var(--muted) / 70%);
  font-family: inherit;
  font-size: 10px;
  font-weight: 600;
}

.info-panel-preview__icon--folder {
  color: hsl(var(--primary) / 50%);
}

.info-panel-preview__media-container {
  display: flex;
  overflow: hidden;
  width: 100%;
  height: 100%;
  align-items: center;
  justify-content: center;
}

.info-panel-preview__image,
.info-panel-preview__video {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.info-panel-preview--media-contain .info-panel-preview__image,
.info-panel-preview--media-contain .info-panel-preview__video {
  object-fit: contain;
}

.info-panel-preview__media-fit-toggle {
  position: absolute;
  z-index: 1;
  top: 6px;
  width: 28px;
  height: 28px;
  padding: 0;
  inset-inline-end: 6px;
  opacity: 0;
  transition: opacity var(--hover-transition-duration-out) var(--hover-transition-easing-out);
}

.info-panel-preview:hover .info-panel-preview__media-fit-toggle,
.info-panel-preview__media-fit-toggle:focus-visible {
  opacity: 1;
  transition: opacity var(--hover-transition-duration-in);
}

.info-panel-preview__video {
  border-radius: var(--radius-sm);
}

.info-panel-preview__media-container--audio {
  padding: 8px 12px;
}

.info-panel-preview__audio {
  width: 100%;
}

.info-panel-preview__pdf {
  width: 100%;
  height: 100%;
  border: 0;
  border-radius: var(--radius-sm);
  background-color: hsl(var(--background));
}

.info-panel-preview__text-shell {
  display: flex;
  overflow: hidden;
  width: 100%;
  height: 100%;
  flex-direction: column;
}

.info-panel-preview__text-scroll {
  width: 100%;
  min-height: 0;
  flex: 1 1 0;
}

.info-panel-preview__text-scroll :deep(.sigma-ui-scroll-area__viewport) {
  max-height: 100%;
  overflow-anchor: none;
}

.info-panel-preview__text-status {
  display: flex;
  flex: 1 1 auto;
  align-items: center;
  justify-content: center;
  color: hsl(var(--muted-foreground) / 35%);
}

.info-panel-preview__text-body {
  box-sizing: border-box;
  padding: 8px 10px;
  color: hsl(var(--muted-foreground));
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, 'Liberation Mono', 'Courier New', monospace;
  font-size: 11px;
  line-height: 1.45;
  overflow-wrap: anywhere;
  white-space: pre-wrap;
}

.info-panel-preview__spinner {
  animation: info-panel-preview-spin 1s linear infinite;
  color: hsl(var(--muted-foreground) / 45%);
}

@keyframes info-panel-preview-spin {
  from {
    transform: rotate(0deg);
  }

  to {
    transform: rotate(360deg);
  }
}
</style>
