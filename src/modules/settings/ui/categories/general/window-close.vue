<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { PanelTopCloseIcon } from '@lucide/vue';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectItemText,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { SettingsItem } from '@/modules/settings';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import type { WindowCloseBehavior } from '@/types/user-settings';

const WINDOW_CLOSE_BEHAVIORS: WindowCloseBehavior[] = ['keepRunning', 'quitApp'];

const userSettingsStore = useUserSettingsStore();
const { t } = useI18n();

const windowCloseBehavior = computed({
  get: () => userSettingsStore.userSettings.windowCloseBehavior,
  set: value => userSettingsStore.set('windowCloseBehavior', value),
});
</script>

<template>
  <SettingsItem
    :title="t('settings.general.windowClose.title')"
    :description="t(`settings.general.windowClose.descriptions.${windowCloseBehavior}`)"
    :icon="PanelTopCloseIcon"
  >
    <Select v-model="windowCloseBehavior">
      <SelectTrigger class="window-close-select-trigger">
        <SelectValue>
          {{ t(`settings.general.windowClose.options.${windowCloseBehavior}`) }}
        </SelectValue>
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="option in WINDOW_CLOSE_BEHAVIORS"
          :key="option"
          :value="option"
        >
          <SelectItemText>
            {{ t(`settings.general.windowClose.options.${option}`) }}
          </SelectItemText>
        </SelectItem>
      </SelectContent>
    </Select>
  </SettingsItem>
</template>

<style scoped>
.window-close-select-trigger {
  min-width: 220px;
}
</style>
