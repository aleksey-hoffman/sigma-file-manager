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
</script>

<template>
  <Tooltip>
    <TooltipTrigger as-child>
      <Button
        v-bind="$attrs"
        class="nav-sidebar-item"
        size="icon"
        :is-active="isActive"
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
