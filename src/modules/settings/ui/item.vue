<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import type { Component } from 'vue';
import { getStaggerSlideUpBinding } from '@/utils/stagger-animation';
import { getNextSettingsItemStaggerIndex } from '@/utils/settings-item-stagger';

type Props = {
  title: string;
  description?: string;
  icon?: Component;
  compact?: boolean;
};

const props = defineProps<Props>();

const staggerBinding = getStaggerSlideUpBinding(getNextSettingsItemStaggerIndex());
</script>

<template>
  <div
    class="settings-view-item"
    :class="{ 'settings-view-item--compact': props.compact }"
    v-bind="staggerBinding"
  >
    <div class="settings-view-item__main">
      <div class="settings-view-item__header">
        <Component
          v-if="props.icon"
          :is="props.icon"
          class="settings-view-item__icon"
          :size="24"
        />
        <div>
          <div class="settings-view-item__title-row">
            <h3 class="settings-view-item__title">
              {{ props.title }}
            </h3>
            <slot name="title-suffix" />
          </div>
          <p
            v-if="props.description"
            class="settings-view-item__description"
          >
            {{ props.description }}
            <slot name="description" />
          </p>
          <slot
            v-if="$slots.description"
            class="settings-view-item__description"
            name="description"
          />
        </div>
      </div>
      <div class="settings-view-item__content">
        <slot />
      </div>
    </div>
    <div
      v-if="$slots.nested"
      class="settings-view-item__nested"
    >
      <slot name="nested" />
    </div>
  </div>
</template>

<style scoped>
.settings-view-item {
  overflow: hidden;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius);
  background-color: hsl(var(--card));
  container-type: inline-size;
}

.settings-view-item__main {
  display: flex;
  flex-flow: row nowrap;
  align-items: center;
  justify-content: space-between;
  padding: 1rem;
  gap: 2rem;
}

@container (max-width: 500px) {
  .settings-view-item__main {
    flex-direction: column;
    align-items: stretch;
  }
}

.settings-view-item__header {
  display: flex;
  align-items: center;
  gap: 1.25rem;
}

.settings-view-item__icon {
  flex-shrink: 0;
  color: hsl(var(--icon));
}

.settings-view-item__title-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.settings-view-item__title {
  margin: 0;
  color: hsl(var(--foreground));
  font-size: 1rem;
  font-weight: 600;
}

.settings-view-item__description {
  margin: 0;
  color: hsl(var(--muted-foreground));
  font-size: 0.875rem;
  line-height: 1.4;
}

.settings-view-item__content {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.settings-view-item__nested {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  padding: 0.875rem 1rem;
  border-top: 1px solid hsl(var(--border));
  background-color: hsl(var(--background));
  gap: 1rem 2rem;
}

.settings-view-item--compact .settings-view-item__main {
  flex-flow: row wrap;
  align-items: center;
  gap: 0.625rem 1rem;
  padding-block: 0.75rem;
}

.settings-view-item--compact .settings-view-item__header {
  flex: 1 1 15rem;
}

.settings-view-item--compact .settings-view-item__content {
  max-width: 100%;
  flex: auto;
  flex-flow: row wrap;
  justify-content: flex-end;
  gap: 0.5rem;
}

.settings-view-item--compact .settings-view-item__nested {
  gap: 0.75rem;
  padding-block: 0.75rem;
}
</style>
