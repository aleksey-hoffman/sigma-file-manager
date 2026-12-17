<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import {
  PopoverContent,
  type PopoverContentEmits,
  type PopoverContentProps,
  PopoverPortal,
  useForwardPropsEmits,
} from 'reka-ui';
import { useUserSettingsStore } from '@/stores/storage/user-settings';

defineOptions({
  inheritAttrs: false,
});

const props = withDefaults(
  defineProps<PopoverContentProps & { preventCloseFocusReturn?: boolean }>(),
  {
    align: 'center',
    sideOffset: 4,
    preventCloseFocusReturn: undefined,
  },
);
const emits = defineEmits<PopoverContentEmits>();

const userSettingsStore = useUserSettingsStore();
const preventCloseFocusReturn = computed(() =>
  props.preventCloseFocusReturn ?? userSettingsStore.userSettings.preventDropdownCloseFocusReturn ?? false,
);

const forwarded = useForwardPropsEmits(props, emits);

function handleCloseAutoFocus(event: Event) {
  if (preventCloseFocusReturn.value) {
    event.preventDefault();
  }
}
</script>

<template>
  <PopoverPortal>
    <PopoverContent
      v-bind="{
        ...forwarded,
        ...$attrs,
        ...(preventCloseFocusReturn ? { onCloseAutoFocus: handleCloseAutoFocus } : {}),
      }"
      class="sigma-ui-popover-content"
      :class="$attrs.class"
    >
      <slot />
    </PopoverContent>
  </PopoverPortal>
</template>

<style>
.sigma-ui-popover-content {
  z-index: 50;
  width: 18rem;
  padding: 1rem;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius);
  backdrop-filter: blur(var(--backdrop-filter-blur));
  background-color: hsl(var(--popover));
  box-shadow: 0 18px 45px -12px rgb(0 0 0 / 35%), 0 8px 20px -10px rgb(0 0 0 / 28%);
  color: hsl(var(--popover-foreground));
  outline: none;
  transform-origin: var(--reka-popover-content-transform-origin);
}

.sigma-ui-popover-content[data-state="open"] {
  animation: sigma-ui-fade-in-scale var(--motion-standard) var(--motion-ease);
}

.sigma-ui-popover-content[data-state="closed"] {
  animation: sigma-ui-fade-out-scale var(--motion-quick) ease-in forwards;
}
</style>
