<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { PuzzleIcon } from '@lucide/vue';
import { SettingsItem } from '@/modules/settings';
import { Button } from '@/components/ui/button';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { allowShellExtension } from '@/composables/skipped-shell-extensions';

const { t } = useI18n();
const userSettingsStore = useUserSettingsStore();
const skippedExtensions = computed(() => userSettingsStore.userSettings.navigator.skippedShellExtensions);
</script>

<template>
  <SettingsItem
    :title="t('settings.general.shellExtensions.title')"
    :description="t('settings.general.shellExtensions.description')"
    :icon="PuzzleIcon"
  >
    <template #nested>
      <p
        v-if="skippedExtensions.length === 0"
        class="shell-extensions-settings__empty"
      >
        {{ t('settings.general.shellExtensions.empty') }}
      </p>
      <ul
        v-else
        class="shell-extensions-settings"
      >
        <li
          v-for="extension in skippedExtensions"
          :key="extension.id"
          class="shell-extensions-settings__row"
        >
          <span :title="extension.id">{{ extension.name }}</span>
          <Button
            size="sm"
            variant="secondary"
            @click="allowShellExtension(extension.id)"
          >
            {{ t('settings.general.shellExtensions.useAgain') }}
          </Button>
        </li>
      </ul>
    </template>
  </SettingsItem>
</template>

<style scoped>
.shell-extensions-settings {
  display: flex;
  width: 100%;
  flex-direction: column;
  padding: 0;
  margin: 0;
  gap: 0.75rem;
  list-style: none;
}

.shell-extensions-settings__row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 0.875rem;
  gap: 1rem;
}

.shell-extensions-settings__empty {
  margin: 0;
  color: hsl(var(--muted-foreground));
  font-size: 0.875rem;
}
</style>
