<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  ArrowUpCircleIcon, DownloadIcon, ExternalLinkIcon, LoaderCircleIcon, CheckCircleIcon, AlertCircleIcon,
} from '@lucide/vue';
import { SettingsItem } from '@/modules/settings';
import { Switch } from '@/components/ui/switch';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { usePlatformStore } from '@/stores/runtime/platform';
import { useAppUpdater } from '@/modules/app-updater';
import externalLinks from '@/data/external-links';
import { openUrl } from '@tauri-apps/plugin-opener';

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
    :title="t('settings.updates.title')"
    :icon="ArrowUpCircleIcon"
  >
    <template #description>
      <div class="app-updates__version">
        <span class="app-updates__version-label">
          {{ t('settings.updates.currentVersion') }}:
        </span>
        <span
          v-if="currentVersion"
          class="app-updates__version-value"
        >
          {{ currentVersion }}
        </span>
        <Skeleton
          v-else
          class="app-updates__version-skeleton"
        />
      </div>

      <div
        v-if="updateInfo"
        class="app-updates__status app-updates__status--available"
      >
        <ArrowUpCircleIcon :size="16" />
        <span>
          {{ status }}
        </span>
      </div>

      <div
        v-else-if="hasChecked && !isChecking && !lastError"
        class="app-updates__status app-updates__status--up-to-date"
      >
        <CheckCircleIcon :size="16" />
        <span>
          {{ t('notifications.noUpdatesAvailable') }}
        </span>
      </div>

      <div
        v-if="lastError"
        class="app-updates__status app-updates__status--error"
      >
        <AlertCircleIcon :size="16" />
        <span>
          {{ lastError }}
        </span>
      </div>

      <div class="app-updates__actions">
        <Button
          variant="secondary"
          size="xs"
          :disabled="isBusy"
          @click="checkForUpdates()"
        >
          <LoaderCircleIcon
            v-if="isChecking"
            :size="16"
            class="app-updates__spinner"
          />
          <ArrowUpCircleIcon
            v-else
            :size="16"
          />
          {{ t('settings.updates.checkNow') }}
        </Button>

        <Button
          v-if="updateInfo && downloadProgress === null"
          variant="secondary"
          size="xs"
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

        <Button
          variant="ghost"
          size="xs"
          @click="openUrl(externalLinks.githubAllReleases)"
        >
          <ExternalLinkIcon :size="16" />
          {{ t('settings.updates.seeAllReleases') }}
        </Button>
      </div>
    </template>

    <div class="app-updates__settings">
      <div class="app-updates__toggle">
        <label
          for="auto-check-updates"
          class="app-updates__label"
        >
          {{ t('settings.general.checkForUpdatesAutomatically') }}
        </label>
        <Switch
          id="auto-check-updates"
          :model-value="settings.autoCheck"
          @update:model-value="userSettingsStore.set('appUpdates.autoCheck', $event)"
        />
      </div>
      <div class="app-updates__toggle">
        <label
          for="auto-download-updates"
          class="app-updates__label"
        >
          {{ t('settings.general.downloadUpdatesAutomatically') }}
        </label>
        <Switch
          id="auto-download-updates"
          :model-value="settings.autoCheck && settings.autoDownload"
          :disabled="!settings.autoCheck"
          @update:model-value="userSettingsStore.set('appUpdates.autoDownload', $event)"
        />
      </div>
    </div>
  </SettingsItem>
</template>

<style scoped>
.app-updates__settings {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.app-updates__toggle {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}

.app-updates__label {
  color: hsl(var(--foreground));
  font-size: 0.875rem;
}

.app-updates__version {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.app-updates__version-label {
  color: hsl(var(--muted-foreground));
  font-size: 0.875rem;
}

.app-updates__version-value {
  color: hsl(var(--foreground));
  font-family: monospace;
  font-size: 0.875rem;
}

.app-updates__version-skeleton {
  width: 7rem;
  height: 1rem;
}

.app-updates__status {
  display: flex;
  align-items: center;
  font-size: 0.875rem;
  gap: 0.5rem;
}

.app-updates__status--available {
  color: hsl(var(--primary));
}

.app-updates__status--up-to-date {
  color: hsl(142deg 71% 45%);
}

.app-updates__status--error {
  color: hsl(var(--destructive));
  overflow-wrap: anywhere;
}

.app-updates__actions {
  display: flex;
  flex-wrap: wrap;
  margin-top: 12px;
  gap: 0.5rem;
}

.app-updates__spinner {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  from {
    transform: rotate(0deg);
  }

  to {
    transform: rotate(360deg);
  }
}
</style>
