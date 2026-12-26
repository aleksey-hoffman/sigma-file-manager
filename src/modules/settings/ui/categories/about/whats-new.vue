<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { BookOpenIcon, SparklesIcon } from '@lucide/vue';
import { SettingsItem } from '@/modules/settings';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useChangelog } from '@/modules/changelog';
import AboutAction from './about-action.vue';
import AboutSwitch from './about-switch.vue';

const { t } = useI18n();
const userSettingsStore = useUserSettingsStore();
const { open } = useChangelog();
</script>

<template>
  <SettingsItem
    compact
    :title="t('changelog.title')"
    :description="t('changelog.settingsDescription')"
    :icon="SparklesIcon"
  >
    <AboutAction
      :icon="BookOpenIcon"
      @click="open"
    >
      {{ t('changelog.viewChangelog') }}
    </AboutAction>

    <template #nested>
      <AboutSwitch
        id="show-changelog-on-update"
        :label="t('changelog.showOnUpdate')"
        :model-value="userSettingsStore.userSettings.changelog.showOnUpdate"
        @update:model-value="userSettingsStore.set('changelog.showOnUpdate', $event)"
      />
    </template>
  </SettingsItem>
</template>
