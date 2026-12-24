<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { HistoryIcon } from '@lucide/vue';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectItemText,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { SettingsItem } from '@/modules/settings';
import { useShortcutsStore } from '@/stores/runtime/shortcuts';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import type { StartupTabs } from '@/types/user-settings';

const STARTUP_TABS_OPTIONS: StartupTabs[] = ['previousTabs', 'defaultTab'];

const userSettingsStore = useUserSettingsStore();
const shortcutsStore = useShortcutsStore();
const { t } = useI18n();

const startupTabs = computed({
  get: () => userSettingsStore.userSettings.startupTabs,
  set: value => userSettingsStore.set('startupTabs', value),
});

const description = computed(() => t(`settings.tabs.startupTabs.descriptions.${startupTabs.value}`, {
  shortcut: shortcutsStore.getShortcutLabel('restoreLastClosedTab'),
}));
</script>

<template>
  <SettingsItem
    :title="t('settings.tabs.startupTabs.title')"
    :description="description"
    :icon="HistoryIcon"
  >
    <Select v-model="startupTabs">
      <SelectTrigger class="startup-tabs-select-trigger">
        <SelectValue>
          {{ t(`settings.tabs.startupTabs.options.${startupTabs}`) }}
        </SelectValue>
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="option in STARTUP_TABS_OPTIONS"
          :key="option"
          :value="option"
        >
          <SelectItemText>
            {{ t(`settings.tabs.startupTabs.options.${option}`) }}
          </SelectItemText>
        </SelectItem>
      </SelectContent>
    </Select>
  </SettingsItem>
</template>

<style scoped>
.startup-tabs-select-trigger {
  min-width: 220px;
}
</style>
