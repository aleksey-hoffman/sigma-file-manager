<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import type { Component } from 'vue';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import { Button } from '@/components/ui/button';
import { ContextMenuShortcut } from '@/components/ui/context-menu';
import { useTextDirection } from '@/composables/use-text-direction';

defineOptions({ inheritAttrs: false });

defineProps<{
  icon: Component;
  title: string;
  shortcut: string;
  isActive: boolean;
}>();

const { inlineEndSide } = useTextDirection();

// Otherwise a dialog opened from the keyboard returns the focus here on close, and the tooltip opens and stays.
function releasePointerFocus(event: MouseEvent) {
  if (event.detail > 0 && event.currentTarget instanceof HTMLElement) {
    event.currentTarget.blur();
  }
}
</script>

<template>
  <Tooltip>
    <TooltipTrigger as-child>
      <Button
        v-bind="$attrs"
        class="nav-sidebar-item"
        size="icon"
        :is-active="isActive"
        @click="releasePointerFocus"
      >
        <component
          :is="icon"
          :size="18"
          class="nav-sidebar-item-icon"
        />
      </Button>
    </TooltipTrigger>
    <TooltipContent
      :side="inlineEndSide"
      :side-offset="12"
    >
      <div class="nav-sidebar__tooltip-row">
        <span>{{ title }}</span>
        <ContextMenuShortcut v-if="shortcut">
          {{ shortcut }}
        </ContextMenuShortcut>
      </div>
    </TooltipContent>
  </Tooltip>
</template>
