<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { ActivityIcon } from '@lucide/vue';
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
import { motion, normalizeAnimationMode } from '@/utils/motion';

const userSettingsStore = useUserSettingsStore();
const { t } = useI18n();
const options = ['none', 'short', 'long'] as const;
const selectedMode = computed({
  get: () => userSettingsStore.userSettings.animations,
  set: (value) => {
    void userSettingsStore.set('animations', normalizeAnimationMode(value));
  },
});
</script>

<template>
  <SettingsItem
    :title="t('settings.animations.title')"
    :description="selectedMode !== 'none' && !motion.standard ? t('settings.animations.reducedMotion') : undefined"
    :icon="ActivityIcon"
  >
    <Select v-model="selectedMode">
      <SelectTrigger
        class="animations-select"
        :aria-label="t('settings.animations.title')"
      >
        <SelectValue />
      </SelectTrigger>
      <SelectContent>
        <SelectItem
          v-for="mode in options"
          :key="mode"
          :value="mode"
        >
          <SelectItemText>
            {{ t(`settings.animations.${mode}`) }}
          </SelectItemText>
        </SelectItem>
      </SelectContent>
    </Select>
  </SettingsItem>
</template>

<style scoped>
.animations-select {
  min-width: 200px;
}
</style>
