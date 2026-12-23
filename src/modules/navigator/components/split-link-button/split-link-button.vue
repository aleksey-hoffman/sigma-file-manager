<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { Link2Icon, Unlink2Icon } from '@lucide/vue';
import {
  Tooltip,
  TooltipTrigger,
  TooltipContent,
} from '@/components/ui/tooltip';

const props = defineProps<{
  isLinked: boolean;
}>();

const emit = defineEmits<{
  toggle: [];
}>();

const { t } = useI18n();

const actionLabel = computed(() => (
  props.isLinked ? t('navigator.splitView.unlinkPanes') : t('navigator.splitView.linkPanes')
));
const actionDescription = computed(() => (
  props.isLinked ? t('navigator.splitView.splitTooltip') : t('navigator.splitView.linkedTooltip')
));
</script>

<template>
  <div class="split-link-button">
    <Tooltip>
      <TooltipTrigger as-child>
        <button
          type="button"
          class="split-link-button__control"
          :class="{ 'split-link-button__control--linked': isLinked }"
          :aria-label="actionLabel"
          @click="emit('toggle')"
        >
          <Link2Icon
            v-if="isLinked"
            :size="14"
          />
          <Unlink2Icon
            v-else
            :size="14"
          />
        </button>
      </TooltipTrigger>
      <TooltipContent side="bottom">
        <div>{{ actionLabel }}</div>
        <div class="split-link-button__description">
          {{ actionDescription }}
        </div>
      </TooltipContent>
    </Tooltip>
  </div>
</template>

<style scoped>
/* Has to stack above the resize handle, otherwise pressing the button starts a resize. */
.split-link-button {
  position: relative;
  z-index: 20;
  display: flex;
  width: 0;
  height: 20px;
  flex-shrink: 0;
  align-items: center;
  align-self: center;
  justify-content: center;
  transform: translateY(22px);
}

.split-link-button__control {
  display: flex;
  width: 20px;
  height: 20px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-sm);
  background-color: hsl(var(--background-3));
  color: hsl(var(--muted-foreground));
  cursor: pointer;
  transition: background-color var(--motion-quick) var(--motion-ease), color var(--motion-quick) var(--motion-ease);
}

/* The splitter skips the stacking check when the pressed element is an SVG. */
.split-link-button__control svg {
  pointer-events: none;
}

.split-link-button__control:hover {
  background-color: hsl(var(--secondary));
  color: hsl(var(--foreground));
}

.split-link-button__control:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: var(--ring-outline-offset);
}

.split-link-button__control--linked,
.split-link-button__control--linked:hover {
  border-color: hsl(var(--primary));
  color: hsl(var(--foreground));
}

.split-link-button__description {
  color: hsl(var(--muted-foreground));
}
</style>
