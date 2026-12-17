<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import {
  DialogClose,
  DialogContent,
  type DialogContentEmits,
  type DialogContentProps,
  DialogOverlay,
  DialogPortal,
  useForwardPropsEmits,
} from 'reka-ui';
import { XIcon } from '@lucide/vue';
import { useI18n } from 'vue-i18n';

const props = defineProps<DialogContentProps>();
const emits = defineEmits<DialogContentEmits>();

const forwarded = useForwardPropsEmits(props, emits);
const { t } = useI18n();
</script>

<template>
  <DialogPortal>
    <DialogOverlay class="sigma-ui-dialog-overlay" />
    <DialogContent
      v-bind="forwarded"
      class="sigma-ui-dialog-content"
      :class="[$attrs.class]"
      :style="$attrs.style"
    >
      <slot />

      <DialogClose class="sigma-ui-dialog-close">
        <XIcon class="sigma-ui-dialog-close__icon" />
        <span class="sigma-ui-dialog-close__label">{{ t('common.close') }}</span>
      </DialogClose>
    </DialogContent>
  </DialogPortal>
</template>

<style>
.sigma-ui-dialog-overlay {
  position: fixed;
  z-index: 50;
  animation: sigma-ui-fade-in var(--motion-standard) var(--motion-ease);
  backdrop-filter: blur(var(--sigma-dialog-overlay-backdrop-blur, 8px));
  background-color: rgb(0 0 0 / 60%);
  inset: 0;
}

.sigma-ui-dialog-overlay[data-state="open"] {
  animation: sigma-ui-fade-in var(--motion-standard) var(--motion-ease);
}

.sigma-ui-dialog-overlay[data-state="closed"] {
  animation: sigma-ui-fade-out var(--motion-quick) ease-in forwards;
  pointer-events: none;
}

.sigma-ui-dialog-content {
  position: fixed;
  z-index: 50;
  top: 50%;
  left: 50%;
  display: grid;
  width: 100%;
  max-width: 32rem;
  padding: 1.5rem;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-lg);
  backdrop-filter: blur(var(--backdrop-filter-blur));
  background-color: hsl(var(--popover));
  box-shadow: var(--shadow-lg);
  gap: 1rem;
  transform: translate(-50%, -50%);
}

.sigma-ui-dialog-content[data-state="open"] {
  animation: sigma-ui-dialog-show var(--motion-standard) var(--motion-ease);
}

.sigma-ui-dialog-content[data-state="closed"] {
  animation: sigma-ui-dialog-hide var(--motion-quick) ease-in forwards;
  pointer-events: none;
}

.sigma-ui-dialog-close {
  position: absolute;
  top: 1rem;
  border-radius: var(--radius-sm);
  inset-inline-end: 1rem;
  opacity: 0.7;
  transition-duration: var(--motion-quick);
  transition-property: opacity;
  transition-timing-function: var(--motion-ease);
}

.sigma-ui-dialog-close:hover {
  opacity: 1;
}

.sigma-ui-dialog-close:focus {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: var(--ring-outline-offset);
}

.sigma-ui-dialog-close[data-state="open"] {
  background-color: hsl(var(--secondary));
  color: hsl(var(--muted-foreground));
}

.sigma-ui-dialog-close:disabled {
  pointer-events: none;
}

.sigma-ui-dialog-close__icon {
  width: 1rem;
  height: 1rem;
}

.sigma-ui-dialog-close__label {
  position: absolute;
  overflow: hidden;
  width: 1px;
  height: 1px;
  padding: 0;
  border-width: 0;
  margin: -1px;
  clip-path: inset(50%);
  white-space: nowrap;
}

@keyframes sigma-ui-dialog-show {
  from {
    opacity: 0;
    transform: translate(-50%, calc(-50% + 4px));
  }

  to {
    opacity: 1;
    transform: translate(-50%, -50%);
  }
}

@keyframes sigma-ui-dialog-hide {
  from {
    opacity: 1;
    transform: translate(-50%, -50%);
  }

  to {
    opacity: 0;
    transform: translate(-50%, calc(-50% + 4px));
  }
}
</style>
