<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  ArrowUpCircleIcon, DownloadIcon, ExternalLinkIcon, RefreshCwIcon, CheckCircleIcon, AlertCircleIcon,
} from '@lucide/vue';
import { SettingsItem } from '@/modules/settings';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { usePlatformStore } from '@/stores/runtime/platform';
import { useAppUpdater } from '@/modules/app-updater';
import AboutAction from './about-action.vue';
import AboutSwitch from './about-switch.vue';

const { t } = useI18n();
const userSettingsStore = useUserSettingsStore();
const platformStore = usePlatformStore();
const {
  isBusy,
  isChecking,
  downloadProgress,
  updateInfo,
  lastError,
  hasChecked,
  currentVersion,
  checkForUpdates,
  acquireUpdate,
} = useAppUpdater();

const settings = computed(() => userSettingsStore.userSettings.appUpdates);

const status = computed(() => {
  const version = `v${updateInfo.value?.latestVersion}`;

  if (downloadProgress.value !== null) {
    return `${t('notifications.downloadingUpdate')}: ${version} · ${downloadProgress.value}%`;
  }

  const label = updateInfo.value?.downloadedFileName
    ? t('notifications.updateDownloaded')
    : t('notifications.updateAvailable');
  return `${label}: ${version}`;
});
</script>

<template>
  <SettingsItem
    v-if="!platformStore.appUpdatesManagedExternally"
    compact
    :title="t('settings.updates.title')"
    :icon="ArrowUpCircleIcon"
  >
    <template #title-suffix>
      <span
        v-if="updateInfo"
        class="app-updates__status"
        role="status"
      >
        {{ status }}
      </span>
      <span
        v-else-if="hasChecked && !isChecking && !lastError"
        class="app-updates__status app-updates__status--current"
        role="status"
      >
        <CheckCircleIcon :size="14" />
        {{ t('settings.updates.upToDate') }}
      </span>
    </template>

    <template #description>
      <div class="app-updates__version">
        {{ t('settings.updates.currentVersion') }}:
        <bdi v-if="currentVersion">{{ currentVersion }}</bdi>
        <Skeleton
          v-else
          class="app-updates__skeleton"
        />
      </div>
      <div
        v-if="lastError"
        class="app-updates__error"
        role="alert"
      >
        <AlertCircleIcon :size="16" />
        <span>{{ lastError }}</span>
      </div>
    </template>

    <AboutAction
      :icon="RefreshCwIcon"
      :disabled="isBusy"
      :loading="isChecking"
      @click="checkForUpdates()"
    >
      {{ t('settings.updates.checkForUpdates') }}
    </AboutAction>
    <Button
      v-if="updateInfo && downloadProgress === null"
      size="sm"
      :disabled="isBusy"
      @click="acquireUpdate(updateInfo)"
    >
      <ExternalLinkIcon
        v-if="updateInfo.downloadedFileName"
        :size="16"
      />
      <DownloadIcon
        v-else
        :size="16"
      />
      {{ `${updateInfo.downloadedFileName ? t('common.open') : t('common.download')} v${updateInfo.latestVersion}` }}
    </Button>

    <template #nested>
      <AboutSwitch
        id="auto-check-updates"
        :label="t('settings.general.checkForUpdatesAutomatically')"
        :model-value="settings.autoCheck"
        @update:model-value="userSettingsStore.set('appUpdates.autoCheck', $event)"
      />
      <AboutSwitch
        id="auto-download-updates"
        :label="t('settings.general.downloadUpdatesAutomatically')"
        :model-value="settings.autoCheck && settings.autoDownload"
        :disabled="!settings.autoCheck"
        @update:model-value="userSettingsStore.set('appUpdates.autoDownload', $event)"
      />
    </template>
  </SettingsItem>
</template>

<style scoped>
.app-updates__status {
  display: inline-flex;
  align-items: center;
  padding: 0.125rem 0.5rem;
  border-radius: var(--radius-full);
  background-color: hsl(var(--primary) / 18%);
  font-size: 0.75rem;
  font-weight: 600;
  gap: 0.25rem;
  line-height: 1.4;
}

.app-updates__status--current {
  background-color: hsl(var(--success) / 14%);
  color: light-dark(hsl(164deg 90% 23%), hsl(160deg 62% 65%));
}

.app-updates__version {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  color: hsl(var(--muted-foreground));
  font-size: 0.875rem;
  gap: 0 0.375rem;
}

.app-updates__skeleton {
  width: 3rem;
  height: 1rem;
}

.app-updates__error {
  display: flex;
  align-items: center;
  color: hsl(var(--destructive));
  font-size: 0.875rem;
  gap: 0.5rem;
  overflow-wrap: anywhere;
}

.app-updates__error svg {
  flex-shrink: 0;
}
</style>
