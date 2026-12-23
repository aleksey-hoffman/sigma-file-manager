<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import {
  Tooltip,
  TooltipTrigger,
  TooltipContent,
} from '@/components/ui/tooltip';
import { ContextMenuShortcut } from '@/components/ui/context-menu';
import {
  FlipHorizontalIcon,
  PanelLeftRightDashedIcon,
  PanelRightOpenIcon,
} from '@lucide/vue';
import { useShortcutsStore } from '@/stores/runtime/shortcuts';
import type { SplitViewMode } from '@/types/user-settings';

const props = defineProps<{
  isSplitView: boolean;
  splitViewMode: SplitViewMode;
  showInfoPanel: boolean;
  isGlobalSearchOpen: boolean;
}>();

const emit = defineEmits<{
  'toggle-split-view': [];
  'toggle-info-panel': [];
}>();

const { t } = useI18n();
const shortcutsStore = useShortcutsStore();
</script>

<template>
  <Teleport to=".window-toolbar-secondary-teleport-target">
    <div class="navigator-toolbar-actions animate-fade-in">
      <Tooltip>
        <TooltipTrigger as-child>
          <Button
            variant="ghost"
            size="icon"
            :class="{ 'navigator-toolbar-actions__button--active': props.isSplitView }"
            :disabled="props.isGlobalSearchOpen"
            :aria-label="t('navigator.splitView.title')"
            @click="emit('toggle-split-view')"
          >
            <PanelLeftRightDashedIcon
              v-if="splitViewMode === 'linked'"
              :size="16"
              class="navigator-toolbar-actions__icon"
            />
            <FlipHorizontalIcon
              v-else
              :size="16"
              class="navigator-toolbar-actions__icon"
            />
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          <div class="navigator-toolbar-actions__tooltip-row">
            {{ t('navigator.splitView.title') }}
            <ContextMenuShortcut>{{ shortcutsStore.getShortcutLabel('toggleSplitView') }}</ContextMenuShortcut>
          </div>
        </TooltipContent>
      </Tooltip>
      <Tooltip>
        <TooltipTrigger as-child>
          <Button
            variant="ghost"
            size="icon"
            :class="{ 'navigator-toolbar-actions__button--active': props.showInfoPanel }"
            :aria-label="t('settings.infoPanel.title')"
            @click="emit('toggle-info-panel')"
          >
            <PanelRightOpenIcon
              :size="16"
              class="navigator-toolbar-actions__icon"
            />
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          <div class="navigator-toolbar-actions__tooltip-row">
            {{ t('settings.infoPanel.title') }}
            <ContextMenuShortcut>{{ shortcutsStore.getShortcutLabel('toggleInfoPanel') }}</ContextMenuShortcut>
          </div>
        </TooltipContent>
      </Tooltip>
    </div>
  </Teleport>
</template>

<style>
.navigator-toolbar-actions {
  display: flex;
  align-items: center;
  align-self: stretch;
  gap: 4px;
}

.navigator-toolbar-actions .sigma-ui-button {
  width: 28px;
  height: 28px;
}

.navigator-toolbar-actions__icon {
  stroke: hsl(var(--foreground) / 50%);
}

.navigator-toolbar-actions__button--active {
  background-color: hsl(var(--secondary));
}

.navigator-toolbar-actions__tooltip-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.navigator-toolbar-actions__button--active .navigator-toolbar-actions__icon {
  stroke: hsl(var(--primary));
}
</style>
