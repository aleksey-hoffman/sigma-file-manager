<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script lang="ts" setup>
import { computed, type Component } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  CircleAlertIcon,
  CircleCheckIcon,
  InfoIcon,
  TriangleAlertIcon,
  XIcon,
} from '@lucide/vue';
import ExtensionIcon from '@/modules/extensions/components/extension-icon.vue';
import type { ToastType } from './types';

const props = defineProps<{
  title: string;
  subtitle?: string;
  type?: ToastType;
  icon?: Component;
  itemCount?: number;
  extensionId?: string;
  extensionIconPath?: string;
  isClosable?: boolean;
}>();

const emit = defineEmits<{
  close: [];
}>();

const { t } = useI18n();

const TYPE_ICONS: Record<ToastType, Component> = {
  info: InfoIcon,
  success: CircleCheckIcon,
  warning: TriangleAlertIcon,
  error: CircleAlertIcon,
};

const type = computed(() => props.type ?? 'info');
const displayedIcon = computed(() => props.icon ?? TYPE_ICONS[type.value]);
const titleText = computed(() => props.title.split('|').map(part => part.trim()).filter(Boolean).join(' · '));
</script>

<template>
  <div
    class="sigma-ui-toast-card"
    :class="`sigma-ui-toast-card--${type}`"
  >
    <div class="sigma-ui-toast-card__icon">
      <ExtensionIcon
        v-if="props.extensionId"
        :extension-id="props.extensionId"
        :icon-path="props.extensionIconPath"
        :size="20"
      />
      <component
        :is="displayedIcon"
        v-else
        :size="18"
      />
    </div>
    <div class="sigma-ui-toast-card__main">
      <div class="sigma-ui-toast-card__row">
        <div class="sigma-ui-toast-card__content">
          <div
            v-if="props.subtitle"
            class="sigma-ui-toast-card__source"
          >
            {{ titleText }}
          </div>
          <div class="sigma-ui-toast-card__heading">
            <span class="sigma-ui-toast-card__title">{{ props.subtitle || titleText }}</span>
            <span
              v-if="props.itemCount"
              class="sigma-ui-toast-card__count"
            >
              {{ t('common.itemCount', props.itemCount) }}
            </span>
          </div>
          <slot />
        </div>
        <div
          v-if="$slots.actions"
          class="sigma-ui-toast-card__actions"
        >
          <slot name="actions" />
        </div>
      </div>
      <slot name="details" />
    </div>
    <button
      v-if="props.isClosable"
      type="button"
      class="sigma-ui-toast-card__close"
      :aria-label="t('notifications.hideNotification')"
      @click="emit('close')"
    >
      <XIcon :size="14" />
    </button>
  </div>
</template>

<style>
.sigma-ui-toast-card {
  --toast-accent: var(--foreground);

  display: flex;
  width: 100%;
  box-sizing: border-box;
  align-items: flex-start;
  padding: 0.75rem;
  border: 1px solid hsl(var(--foreground) / 10%);
  border-radius: var(--radius-xl);
  backdrop-filter: blur(24px);
  background-color: hsl(var(--background) / 80%);
  box-shadow: var(--shadow-md);
  gap: 0.75rem;
  transition: backdrop-filter var(--motion-quick) var(--motion-ease), background-color var(--motion-quick) var(--motion-ease);
}

.sigma-ui-toast-card--success {
  --toast-accent: var(--success);
}

.sigma-ui-toast-card--warning {
  --toast-accent: var(--warning);
}

.sigma-ui-toast-card--error {
  --toast-accent: var(--dangerous);
}

.sigma-ui-toast-card__icon {
  display: flex;
  width: 2rem;
  height: 2rem;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius);
  background-color: hsl(var(--toast-accent) / 14%);
  color: hsl(var(--toast-accent));
}

.sigma-ui-toast-card--info .sigma-ui-toast-card__icon {
  background-color: hsl(var(--foreground) / 7%);
}

.sigma-ui-toast-card__main {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 0.375rem;
}

.sigma-ui-toast-card__row {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  gap: 0.5rem 0.75rem;
}

.sigma-ui-toast-card__content {
  display: flex;
  min-width: 0;
  min-height: 2rem;
  flex: 1 1 11rem;
  flex-direction: column;
  justify-content: center;
  gap: 0.125rem;
}

.sigma-ui-toast-card__source {
  overflow: hidden;
  color: hsl(var(--muted-foreground));
  font-size: 0.75rem;
  line-height: 1rem;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.sigma-ui-toast-card__heading {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 0.5rem;
}

.sigma-ui-toast-card__title {
  min-width: 0;
  font-size: 0.875rem;
  font-weight: 600;
  line-height: 1.25rem;
  overflow-wrap: anywhere;
}

.sigma-ui-toast-card__count {
  flex-shrink: 0;
  padding: 0 0.375rem;
  border-radius: var(--radius-sm);
  background-color: hsl(var(--foreground) / 7%);
  color: hsl(var(--muted-foreground));
  font-size: 0.75rem;
  line-height: 1.25rem;
}

.sigma-ui-toast-card__actions {
  display: flex;
  min-height: 2rem;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 0.25rem;
  margin-inline-start: auto;
}

.sigma-ui-toast-card__actions .sigma-ui-button {
  border-radius: var(--radius-md);
  background-color: hsl(var(--foreground) / 9%);
  color: hsl(var(--foreground));
  font-size: 0.8125rem;
  gap: 0.375rem;
  padding-inline: 0.625rem;
}

.sigma-ui-toast-card__actions .sigma-ui-button:hover {
  background-color: hsl(var(--foreground) / 16%);
}

.sigma-ui-toast-card__actions .sigma-ui-button--ghost {
  background-color: transparent;
  color: hsl(var(--muted-foreground));
}

.sigma-ui-toast-card__actions .sigma-ui-button--ghost:hover {
  background-color: hsl(var(--foreground) / 9%);
  color: hsl(var(--foreground));
}

.sigma-ui-toast-card__close {
  display: flex;
  width: 1.5rem;
  height: 1.5rem;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-md);
  color: hsl(var(--muted-foreground));
  margin-block: 0.25rem;
  margin-inline: -0.25rem;
  transition: background-color var(--motion-quick) var(--motion-ease), color var(--motion-quick) var(--motion-ease);
}

.sigma-ui-toast-card__close:hover {
  background-color: hsl(var(--foreground) / 9%);
  color: hsl(var(--foreground));
}

.sigma-ui-toast-card__close:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
}
</style>
