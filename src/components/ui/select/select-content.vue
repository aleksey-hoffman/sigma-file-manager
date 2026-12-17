<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import {
  SelectContent,
  type SelectContentEmits,
  type SelectContentProps,
  SelectPortal,
  SelectViewport,

  useForwardPropsEmits,
} from 'reka-ui';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { SelectScrollDownButton, SelectScrollUpButton } from '.';

defineOptions({
  inheritAttrs: false,
});

const props = withDefaults(
  defineProps<SelectContentProps & { preventCloseFocusReturn?: boolean }>(),
  {
    position: 'popper',
    preventCloseFocusReturn: undefined,
  },
);
const emits = defineEmits<SelectContentEmits>();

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
  <SelectPortal>
    <SelectContent
      v-bind="{
        ...forwarded,
        ...$attrs,
        ...(preventCloseFocusReturn ? { onCloseAutoFocus: handleCloseAutoFocus } : {}),
      }"
      class="sigma-ui-select-content"
      :class="[$attrs.class]"
    >
      <SelectScrollUpButton />
      <SelectViewport
        class="sigma-ui-select-content__viewport"
        :class="{ 'sigma-ui-select-content__viewport--popper': position === 'popper' }"
      >
        <slot />
      </SelectViewport>
      <SelectScrollDownButton />
    </SelectContent>
  </SelectPortal>
</template>

<style>
.sigma-ui-select-content {
  position: relative;
  z-index: 50;
  overflow: hidden;
  min-width: 8rem;
  max-height: 24rem;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-md);
  backdrop-filter: blur(var(--backdrop-filter-blur));
  background-color: hsl(var(--popover));
  box-shadow: 0 2px 10px rgb(0 0 0 / 10%);
  color: hsl(var(--popover-foreground));
  transform-origin: var(--reka-popover-content-transform-origin);
}

.sigma-ui-select-content[data-state="open"] {
  animation: sigma-ui-fade-in-scale var(--motion-standard) var(--motion-ease);
}

.sigma-ui-select-content[data-state="closed"] {
  animation: sigma-ui-fade-out-scale var(--motion-quick) ease-in forwards;
}

.sigma-ui-select-content__viewport {
  padding: 0.25rem;
}

.sigma-ui-select-content__viewport--popper {
  width: 100%;
  min-width: var(--reka-select-trigger-width);
  height: var(--reka-select-trigger-height);
}
</style>
