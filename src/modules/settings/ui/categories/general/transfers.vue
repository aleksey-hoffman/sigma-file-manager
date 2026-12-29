<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { ArrowRightLeftIcon } from '@lucide/vue';
import { SettingsItem } from '@/modules/settings';
import { SpeedLimitControl } from '@/modules/status-center';
import { Switch } from '@/components/ui/switch';
import { useUserSettingsStore } from '@/stores/storage/user-settings';

const { t } = useI18n();
const userSettingsStore = useUserSettingsStore();
</script>

<template>
  <SettingsItem
    :title="t('transferQueue.settings.title')"
    :icon="ArrowRightLeftIcon"
  >
    <template #nested>
      <div class="transfer-settings">
        <div class="transfer-settings__row">
          <div class="transfer-settings__copy">
            <span
              id="transfer-queue-setting"
              class="transfer-settings__label"
            >
              {{ t('transferQueue.settings.takeTurns') }}
            </span>
            <p class="transfer-settings__description">
              {{ t('transferQueue.settings.takeTurnsDescription') }}
            </p>
          </div>
          <Switch
            :model-value="userSettingsStore.userSettings.transfers.isQueueEnabled"
            aria-labelledby="transfer-queue-setting"
            @update:model-value="userSettingsStore.set('transfers.isQueueEnabled', $event)"
          />
        </div>

        <SpeedLimitControl>
          <span class="transfer-settings__label">{{ t('transferQueue.speedLimit') }}</span>
          <span class="transfer-settings__description">
            {{ t('transferQueue.settings.speedLimitDescription') }}
          </span>
        </SpeedLimitControl>
      </div>
    </template>
  </SettingsItem>
</template>

<style scoped>
.transfer-settings {
  display: flex;
  width: 100%;
  flex-direction: column;
  gap: 1rem;
}

.transfer-settings__row {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 1rem 2rem;
}

.transfer-settings__copy {
  display: flex;
  min-width: min(100%, 16rem);
  flex: 1 1 12rem;
  flex-direction: column;
}

.transfer-settings__label {
  display: block;
  color: hsl(var(--foreground));
  font-size: 0.875rem;
}

.transfer-settings__description {
  display: block;
  margin: 0;
  color: hsl(var(--muted-foreground));
  font-size: 0.875rem;
  line-height: 1.4;
}
</style>
