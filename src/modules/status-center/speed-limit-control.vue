<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, useId } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  NumberField,
  NumberFieldContent,
  NumberFieldDecrement,
  NumberFieldIncrement,
  NumberFieldInput,
} from '@/components/ui/number-field';
import { Switch } from '@/components/ui/switch';
import { useUserSettingsStore } from '@/stores/storage/user-settings';

const { t } = useI18n();
const userSettingsStore = useUserSettingsStore();
const labelId = useId();

const transfers = computed(() => userSettingsStore.userSettings.transfers);

function setSpeedLimit(value: number) {
  if (Number.isFinite(value) && value > 0) {
    void userSettingsStore.set('transfers.speedLimit', value);
  }
}
</script>

<template>
  <div
    class="speed-limit-control"
    role="group"
    :aria-labelledby="labelId"
  >
    <span
      :id="labelId"
      class="speed-limit-control__label"
    >
      <slot>{{ t('transferQueue.speedLimit') }}</slot>
    </span>
    <div class="speed-limit-control__inputs">
      <template v-if="transfers.isSpeedLimited">
        <NumberField
          class="speed-limit-control__field"
          :model-value="transfers.speedLimit"
          :min="0.1"
          :max="100000"
          :step="1"
          :step-snapping="false"
          @update:model-value="setSpeedLimit"
        >
          <NumberFieldContent>
            <NumberFieldDecrement />
            <NumberFieldInput :aria-labelledby="labelId" />
            <NumberFieldIncrement />
          </NumberFieldContent>
        </NumberField>
        <span class="speed-limit-control__unit">{{ t('transferQueue.megabytesPerSecond') }}</span>
      </template>
      <Switch
        :model-value="transfers.isSpeedLimited"
        :aria-labelledby="labelId"
        @update:model-value="userSettingsStore.set('transfers.isSpeedLimited', $event)"
      />
    </div>
  </div>
</template>

<style scoped>
.speed-limit-control {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem 2rem;
}

.speed-limit-control__label {
  min-width: 0;
}

.speed-limit-control__inputs {
  display: flex;
  min-height: var(--control-height);
  flex-shrink: 0;
  align-items: center;
  gap: 0.5rem;
}

.speed-limit-control__field {
  width: 7rem;
}

.speed-limit-control__unit {
  color: hsl(var(--muted-foreground));
  font-size: 0.875rem;
  white-space: nowrap;
}
</style>
