<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { motion } from '@/utils/motion';
import { ScrollAreaScrollbar, type ScrollAreaScrollbarProps, ScrollAreaThumb } from 'reka-ui';

const props = withDefaults(defineProps<ScrollAreaScrollbarProps>(), {
  orientation: 'vertical',
});
</script>

<template>
  <Transition
    name="scroll-bar-fade"
    :css="!!motion.standard"
  >
    <ScrollAreaScrollbar
      v-bind="props"
      class="sigma-ui-scroll-area-scrollbar"
    >
      <ScrollAreaThumb class="sigma-ui-scroll-area-scrollbar__thumb" />
    </ScrollAreaScrollbar>
  </Transition>
</template>

<style>
.sigma-ui-scroll-area-scrollbar {
  display: flex;
  padding: 6px;
  touch-action: none;
  transition-duration: var(--motion-quick);
  transition-property: color, background-color, border-color;
  transition-timing-function: var(--motion-ease);
  user-select: none;
}

.sigma-ui-scroll-area-scrollbar[data-orientation="vertical"] {
  width: 1.25rem;
  height: 100%;
  border-left: 1px solid transparent;
}

.sigma-ui-scroll-area-scrollbar[data-orientation="horizontal"] {
  height: 1.25rem;
  flex-direction: column;
  border-top: 1px solid transparent;
}

.sigma-ui-scroll-area-scrollbar__thumb {
  position: relative;
  flex: 1;
  border-radius: var(--radius-full);
  background-color: hsl(var(--border));
  transition: background-color var(--motion-quick) var(--motion-ease);
}

.scroll-bar-fade-enter-active,
.scroll-bar-fade-leave-active {
  transition: opacity var(--motion-quick) var(--motion-ease);
}

.scroll-bar-fade-enter-from,
.scroll-bar-fade-leave-to {
  opacity: 0;
}
</style>
