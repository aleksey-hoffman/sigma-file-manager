<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import {
  SelectItem,
  SelectItemIndicator,
  type SelectItemProps,
  SelectItemText,
  useForwardProps,

} from 'reka-ui';
import { CheckIcon } from '@lucide/vue';

const props = defineProps<SelectItemProps>();

const forwardedProps = useForwardProps(props);
</script>

<template>
  <SelectItem
    v-bind="forwardedProps"
    class="sigma-ui-select-item"
  >
    <SelectItemText>
      <slot />
    </SelectItemText>

    <span class="sigma-ui-select-item__indicator-wrapper">
      <SelectItemIndicator>
        <CheckIcon class="sigma-ui-select-item__check-icon" />
      </SelectItemIndicator>
    </span>
  </SelectItem>
</template>

<style>
.sigma-ui-select-item {
  position: relative;
  display: flex;
  width: 100%;
  align-items: center;
  border-radius: var(--radius-sm);
  color: hsl(var(--foreground));
  cursor: default;
  font-size: 0.875rem;
  outline: none;
  padding-block: 0.375rem;
  padding-inline: 0.5rem 2rem;
  user-select: none;
}

.sigma-ui-select-item:focus {
  background-color: hsl(var(--secondary-foreground) / 5%);
  color: hsl(var(--secondary-foreground));
}

.sigma-ui-select-item[data-disabled] {
  opacity: 0.5;
  pointer-events: none;
}

.sigma-ui-select-item__indicator-wrapper {
  position: absolute;
  display: flex;
  width: 0.875rem;
  height: 0.875rem;
  align-items: center;
  justify-content: center;
  inset-inline-end: 0.5rem;
}

.sigma-ui-select-item__check-icon {
  width: 1rem;
  height: 1rem;
}
</style>
