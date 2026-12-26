<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import type { Component } from 'vue';
import { Button } from '@/components/ui/button';

defineProps<{
  icon: Component;
  loading?: boolean;
}>();
</script>

<template>
  <Button
    class="about-action"
    variant="secondary"
    size="sm"
    :is-loading="loading"
  >
    <Component
      v-if="!loading"
      :is="icon"
      :size="16"
    />
    <slot />
  </Button>
</template>

<style scoped>
.about-action {
  min-width: 10.5rem;
  max-width: 100%;
  height: auto;
  min-height: 2rem;
  border: 1px solid hsl(var(--primary) / 32%);
  background-color: hsl(var(--primary) / 20%);
  color: hsl(var(--foreground));
  padding-block: 0.25rem;
  white-space: normal;
}

.about-action:hover {
  background-color: hsl(var(--primary) / 35%);
}

.about-action :deep(svg) {
  flex-shrink: 0;
}

@container (max-width: 500px) {
  .about-action {
    flex: auto;
  }
}
</style>
