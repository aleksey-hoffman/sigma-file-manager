<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script lang="ts" setup>
import { computed } from 'vue';
import { Toaster, type ToasterProps } from 'vue-sonner';
import 'vue-sonner/style.css';
import { useTextDirection } from '@/composables/use-text-direction';

// Above dialogs and menus (50), below the infusion overlay (100) so that it tints notifications too
const TOASTER_Z_INDEX = 60;

const props = defineProps<ToasterProps>();
const { isRtl, textDirection } = useTextDirection();
const position = computed(() => props.position ?? (isRtl.value ? 'bottom-left' : 'bottom-right'));
</script>

<template>
  <!-- Modal layers listen on the document and would close on a toast click as an outside click. -->
  <div @pointerdown.stop>
    <Toaster
      v-bind="props"
      :position="position"
      :dir="textDirection"
      :expand="true"
      :gap="8"
      :style="{ '--width': '400px', 'z-index': TOASTER_Z_INDEX }"
      :toast-options="{
        ...props.toastOptions,
        unstyled: true,
        classes: {
          toast: 'sigma-ui-toast-shell',
        },
      }"
    />
  </div>
</template>

<style>
[data-sonner-toaster] {
  display: flex;
  flex-direction: column;
  gap: var(--gap);
  pointer-events: auto;
}

[data-sonner-toaster][data-y-position='bottom'] {
  flex-direction: column-reverse;
}

[data-sonner-toast] {
  position: relative;
  height: auto;
  inset: unset;
  opacity: 1;
  transform: none;
  transition: none;
}

[data-sonner-toast][data-removed='true'] {
  opacity: 0;
}

[data-sonner-toast][data-mounted='false'] .sigma-ui-toast-card {
  backdrop-filter: blur(0);
  background-color: hsl(var(--background) / 0%);
}

[data-sonner-toast][data-mounted='false'] .sigma-ui-toast-static,
[data-sonner-toast][data-mounted='false'] .sigma-ui-toast-progress {
  backdrop-filter: blur(0);
  background-color: hsl(var(--background) / 0%);
}

[data-sonner-toast][data-expanded='false'][data-front='false'] {
  overflow: hidden;
}

[data-sonner-toast][data-expanded='false'][data-front='false'] > * {
  opacity: 0;
}

.sigma-ui-toast-shell {
  display: flex;
  width: 100%;
  align-items: stretch;
  padding: 0;
  border: none;
  border-radius: var(--radius);
  background: transparent;
  color: hsl(var(--foreground));
  cursor: default;
  gap: 0.5rem;
}

[data-sonner-toast] > * {
  flex: 1;
}
</style>
