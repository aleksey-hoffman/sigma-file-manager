<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, nextTick, watch } from 'vue';
import type { ComboboxContentEmits, ComboboxContentProps } from 'reka-ui';
import {
  ComboboxContent,
  ComboboxPortal,
  ComboboxViewport,
  ScrollAreaCorner,
  ScrollAreaRoot,
  ScrollAreaViewport,
  injectComboboxRootContext,
  useForwardPropsEmits,
} from 'reka-ui';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import ScrollBar from '@/components/ui/scroll-area/scroll-bar.vue';

const props = withDefaults(
  defineProps<ComboboxContentProps & { preventCloseFocusReturn?: boolean }>(),
  {
    position: 'popper',
    align: 'center',
    sideOffset: 4,
    preventCloseFocusReturn: undefined,
  },
);
const emits = defineEmits<ComboboxContentEmits>();

const userSettingsStore = useUserSettingsStore();
const comboboxRootContext = injectComboboxRootContext();
const preventCloseFocusReturn = computed(() =>
  props.preventCloseFocusReturn ?? userSettingsStore.userSettings.preventDropdownCloseFocusReturn ?? false,
);

const forwarded = useForwardPropsEmits(props, emits);

watch(
  () => comboboxRootContext.open.value,
  (isOpen, wasOpen) => {
    if (wasOpen && !isOpen && preventCloseFocusReturn.value) {
      nextTick(() => {
        const triggerElement = comboboxRootContext.triggerElement.value;

        if (triggerElement && document.activeElement === triggerElement) {
          triggerElement.blur();
        }
      });
    }
  },
);
</script>

<template>
  <ComboboxPortal>
    <ComboboxContent
      v-bind="{ ...forwarded, ...$attrs }"
      :class="['sigma-ui-combobox-list', $attrs.class]"
    >
      <ScrollAreaRoot
        class="sigma-ui-combobox-list__scroll-area"
        type="always"
      >
        <ScrollAreaViewport class="sigma-ui-combobox-list__viewport">
          <ComboboxViewport>
            <slot />
          </ComboboxViewport>
        </ScrollAreaViewport>
        <ScrollBar orientation="vertical" />
        <ScrollAreaCorner />
      </ScrollAreaRoot>
    </ComboboxContent>
  </ComboboxPortal>
</template>

<style>
.sigma-ui-combobox-list {
  position: relative;
  z-index: 50;
  width: 200px;
  max-height: 200px;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-md);
  backdrop-filter: blur(var(--backdrop-filter-blur));
  background-color: hsl(var(--popover));
  color: hsl(var(--popover-foreground));
  transform-origin: var(--reka-popover-content-transform-origin);
}

.sigma-ui-combobox-list__scroll-area {
  position: relative;
  overflow: hidden;
  max-height: inherit;
  border-radius: var(--radius-md);
}

.sigma-ui-combobox-list__viewport {
  width: 100%;
  height: 100%;
  max-height: inherit;
  overscroll-behavior: contain;
}

.sigma-ui-combobox-list__viewport > div {
  width: 100%;
  max-width: 100%;
}

.sigma-ui-combobox-list[data-state="open"] {
  animation: sigma-ui-fade-in-scale var(--motion-standard) var(--motion-ease);
}

.sigma-ui-combobox-list[data-state="closed"] {
  animation: sigma-ui-fade-out-scale var(--motion-quick) ease-in forwards;
}
</style>
