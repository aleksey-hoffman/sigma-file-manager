<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { Switch } from '@/components/ui/switch';

defineProps<{
  id: string;
  label: string;
  disabled?: boolean;
}>();

const model = defineModel<boolean>({ required: true });
</script>

<template>
  <div class="about-switch">
    <label :for="id">{{ label }}</label>
    <Switch
      :id="id"
      v-model="model"
      :disabled="disabled"
    />
  </div>
</template>

<style scoped>
.about-switch {
  display: flex;
  width: 100%;
  align-items: center;
  justify-content: space-between;
  font-size: 0.875rem;
  gap: 1rem;
}

.about-switch label {
  overflow-wrap: anywhere;
}

.about-switch:has(:disabled) label {
  color: hsl(var(--muted-foreground));
}
</style>
