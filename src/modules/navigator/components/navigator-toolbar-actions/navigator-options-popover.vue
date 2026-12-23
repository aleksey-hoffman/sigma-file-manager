<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { ScrollArea } from '@/components/ui/scroll-area';
import {
  Tooltip,
  TooltipTrigger,
  TooltipContent,
} from '@/components/ui/tooltip';

defineProps<{
  title: string;
}>();

defineOptions({
  inheritAttrs: false,
});
</script>

<template>
  <Popover>
    <Tooltip>
      <TooltipTrigger as-child>
        <PopoverTrigger as-child>
          <Button
            v-bind="$attrs"
            variant="ghost"
            size="icon"
            class="navigator-options-popover__trigger"
            :aria-label="title"
          >
            <slot name="icon" />
          </Button>
        </PopoverTrigger>
      </TooltipTrigger>
      <PopoverContent
        side="bottom"
        align="end"
        class="navigator-options-popover"
        :aria-label="title"
      >
        <ScrollArea
          type="auto"
          class="navigator-options-popover__scroll"
        >
          <div class="navigator-options-popover__content">
            <div class="navigator-options-popover__title">
              {{ title }}
            </div>
            <slot />
          </div>
        </ScrollArea>
      </PopoverContent>
      <TooltipContent>
        {{ title }}
      </TooltipContent>
    </Tooltip>
  </Popover>
</template>

<style>
.navigator-options-popover__trigger.sigma-ui-button[data-state="open"] {
  background-color: hsl(var(--secondary));
}

.navigator-options-popover.sigma-ui-popover-content {
  --navigator-options-popover-max-height: min(
    80vh,
    var(--reka-popover-content-available-height, calc(100vh - var(--window-toolbar-height) - 12px))
  );

  overflow: hidden;
  width: 320px;
  max-height: var(--navigator-options-popover-max-height);
  padding: 0;
}

.navigator-options-popover__scroll,
.navigator-options-popover__scroll [data-reka-scroll-area-viewport] {
  height: auto;
  max-height: var(--navigator-options-popover-max-height);
}

.navigator-options-popover__content {
  display: flex;
  flex-direction: column;
  padding: 12px;
  gap: 12px;
}

.navigator-options-popover__title {
  color: hsl(var(--foreground));
  font-size: 0.875rem;
  font-weight: 600;
  line-height: 1.25rem;
}

.navigator-options-popover__group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.navigator-options-popover__row {
  display: flex;
  min-height: 28px;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.navigator-options-popover__label {
  display: flex;
  min-width: 0;
  align-items: center;
  color: hsl(var(--foreground));
  font-size: 13px;
  gap: 8px;
  line-height: 1.25rem;
}

.navigator-options-popover__label-icon {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
}

.navigator-options-popover__control {
  width: 10rem;
  flex-shrink: 0;
}

.navigator-options-popover__select.sigma-ui-select-trigger {
  min-width: 0;
  height: 28px;
  border: none;
  border-radius: var(--radius-sm);
  background-color: hsl(var(--secondary) / 60%);
  font-size: 12px;
}

.navigator-options-popover__select.sigma-ui-select-trigger:hover {
  background-color: hsl(var(--secondary));
}

.navigator-options-popover__segments.sigma-ui-tabs-list {
  display: flex;
  width: 100%;
  height: 36px;
  padding: 3px;
  background-color: hsl(var(--foreground) / 5%);
  gap: 3px;
}

.navigator-options-popover__segments .sigma-ui-tabs-trigger {
  min-width: 0;
  flex: 1 1 0;
  font-size: 13px;
}

.navigator-options-popover__segments .sigma-ui-tabs-trigger[data-state="active"] {
  background-color: hsl(var(--foreground) / 12%);
  box-shadow: none;
}

.navigator-options-popover__switch.sigma-ui-switch {
  width: 1.75rem;
  height: 1rem;
}

.navigator-options-popover__switch .sigma-ui-switch__thumb {
  width: 0.75rem;
  height: 0.75rem;
}

.navigator-options-popover__switch .sigma-ui-switch__thumb[data-state="checked"] {
  transform: translateX(0.75rem);
}
</style>
