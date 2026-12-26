<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  MaximizeIcon,
  MinimizeIcon,
  MinusIcon,
  PanelBottomIcon,
  PlusIcon,
} from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { formatBytes } from '@/modules/navigator/components/file-browser/utils';
import type { ImageViewController } from '@/modules/quick-view/composables/use-image-view';
import type { Size } from '@/modules/quick-view/utils/image-view-geometry';
import { isolateLeftToRight } from '@/utils/bidi';

const props = defineProps<{
  fileName: string;
  fileSize: number | null;
  imageSize: Size | null;
  fileIndex: number;
  fileCount: number;
  imageController: ImageViewController | null;
  isFullscreen: boolean;
  isStripVisible: boolean;
}>();

const emit = defineEmits<{
  toggleFullscreen: [];
  toggleStrip: [];
}>();

const { t } = useI18n();

function withShortcut(label: string, shortcutKey: string): string {
  return `${label} (${isolateLeftToRight(shortcutKey)})`;
}

const details = computed(() => {
  const parts: string[] = [];

  if (props.imageSize) {
    parts.push(isolateLeftToRight(`${props.imageSize.width} x ${props.imageSize.height}`));
  }

  if (props.fileSize !== null) {
    parts.push(formatBytes(props.fileSize));
  }

  if (props.fileCount > 1 && props.fileIndex >= 0) {
    parts.push(isolateLeftToRight(`${props.fileIndex + 1} / ${props.fileCount}`));
  }

  return parts;
});

const zoomLabel = computed(() => {
  const zoomPercent = props.imageController?.zoomPercent.value;

  return zoomPercent ? isolateLeftToRight(`${zoomPercent}%`) : '';
});
</script>

<template>
  <div class="quick-view-bar">
    <Tooltip>
      <TooltipTrigger as-child>
        <div class="quick-view-bar__info">
          <span class="quick-view-bar__name">{{ fileName }}</span>
          <span
            v-for="detail in details"
            :key="detail"
            class="quick-view-bar__detail"
          >{{ detail }}</span>
        </div>
      </TooltipTrigger>
      <TooltipContent
        side="top"
        align="start"
        class="quick-view-bar__info-tooltip"
      >
        <div>{{ fileName }}</div>
        <div class="quick-view-bar__hint">
          {{ t('quickView.closeHint') }}
        </div>
      </TooltipContent>
    </Tooltip>

    <div class="quick-view-bar__group">
      <template v-if="imageController && zoomLabel">
        <Tooltip>
          <TooltipTrigger as-child>
            <Button
              size="sm"
              variant="ghost"
              :aria-label="t('quickView.zoomOut')"
              @click="imageController.zoomOut()"
            >
              <MinusIcon :size="16" />
            </Button>
          </TooltipTrigger>
          <TooltipContent side="top">
            {{ withShortcut(t('quickView.zoomOut'), '-') }}
          </TooltipContent>
        </Tooltip>
        <Tooltip>
          <TooltipTrigger as-child>
            <Button
              size="sm"
              variant="ghost"
              class="quick-view-bar__zoom"
              @click="imageController.toggleFit()"
            >
              {{ zoomLabel }}
            </Button>
          </TooltipTrigger>
          <TooltipContent side="top">
            {{ t('quickView.toggleActualSize') }}
          </TooltipContent>
        </Tooltip>
        <Tooltip>
          <TooltipTrigger as-child>
            <Button
              size="sm"
              variant="ghost"
              :aria-label="t('quickView.zoomIn')"
              @click="imageController.zoomIn()"
            >
              <PlusIcon :size="16" />
            </Button>
          </TooltipTrigger>
          <TooltipContent side="top">
            {{ withShortcut(t('quickView.zoomIn'), '+') }}
          </TooltipContent>
        </Tooltip>
        <Tooltip>
          <TooltipTrigger as-child>
            <Button
              size="sm"
              :variant="imageController.isFitted.value ? 'secondary' : 'ghost'"
              :aria-pressed="imageController.isFitted.value"
              @click="imageController.fit()"
            >
              {{ t('quickView.fit') }}
            </Button>
          </TooltipTrigger>
          <TooltipContent side="top">
            {{ withShortcut(t('quickView.fitToWindow'), '0') }}
          </TooltipContent>
        </Tooltip>
      </template>
    </div>

    <div class="quick-view-bar__group quick-view-bar__group--end">
      <Tooltip>
        <TooltipTrigger as-child>
          <Button
            size="sm"
            variant="ghost"
            :aria-label="t('shortcuts.toggleFullScreen')"
            @click="emit('toggleFullscreen')"
          >
            <component
              :is="isFullscreen ? MinimizeIcon : MaximizeIcon"
              :size="16"
            />
          </Button>
        </TooltipTrigger>
        <TooltipContent side="top">
          {{ withShortcut(t('shortcuts.toggleFullScreen'), 'F') }}
        </TooltipContent>
      </Tooltip>
      <Tooltip v-if="fileCount > 1">
        <TooltipTrigger as-child>
          <Button
            size="sm"
            :variant="isStripVisible ? 'secondary' : 'ghost'"
            :aria-label="t('quickView.thumbnailStripLabel')"
            :aria-pressed="isStripVisible"
            @click="emit('toggleStrip')"
          >
            <PanelBottomIcon :size="16" />
          </Button>
        </TooltipTrigger>
        <TooltipContent
          side="top"
          align="end"
        >
          {{ withShortcut(t('quickView.thumbnailStripLabel'), 'T') }}
        </TooltipContent>
      </Tooltip>
    </div>
  </div>
</template>

<style scoped>
.quick-view-bar {
  display: grid;
  height: 44px;
  flex: 0 0 auto;
  align-items: center;
  padding: 0 12px;
  gap: 12px;
  grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
}

.quick-view-bar__info {
  display: flex;
  overflow: hidden;
  min-width: 0;
  align-items: center;
  font-size: 13px;
  gap: 10px;
  white-space: nowrap;
}

.quick-view-bar__name {
  overflow: hidden;
  min-width: 0;
  text-overflow: ellipsis;
}

.quick-view-bar__detail {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
}

.quick-view-bar__group {
  display: flex;
  align-items: center;
  gap: 2px;
}

.quick-view-bar__group--end {
  justify-content: flex-end;
}

.quick-view-bar__zoom {
  min-width: 56px;
  font-variant-numeric: tabular-nums;
}

.quick-view-bar__info-tooltip {
  max-width: min(480px, 90vw);
  overflow-wrap: anywhere;
}

.quick-view-bar__hint {
  color: hsl(var(--muted-foreground));
}

@media (width <= 720px) {
  .quick-view-bar__detail {
    display: none;
  }
}
</style>
