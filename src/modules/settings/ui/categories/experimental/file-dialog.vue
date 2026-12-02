<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { AppWindowIcon } from '@lucide/vue';
import { useI18n } from 'vue-i18n';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import { toast } from '@/components/ui/toaster';
import { SettingsItem } from '@/modules/settings';
import SettingsAvailabilityBadge from '@/modules/settings/ui/availability-badge.vue';
import { useLaunchAtStartup } from '@/modules/settings/composables/use-launch-at-startup';
import {
  getFileDialogIntegrationStatus,
  prelaunchFileDialogWindow,
  setFileDialogIntegration,
} from '@/modules/file-dialog/api';
import type { FileDialogIntegrationStatus } from '@/modules/file-dialog/types';

const { t } = useI18n();
const {
  launchAtStartup,
  launchAtStartupHidden,
  setLaunchAtStartup,
  setLaunchAtStartupHidden,
} = useLaunchAtStartup();

const status = ref<FileDialogIntegrationStatus | null>(null);
const isApplying = ref(false);
const isEnablingLaunchAtStartup = ref(false);

const unavailableReason = computed(() => {
  switch (status.value?.unavailableReason) {
    case 'microsoftStore':
      return t('settings.experimental.defaultFileManager.unavailableInMicrosoftStore');
    case 'portable':
      return t('settings.unavailableInPortableVersion');
    case 'architecture':
      return t('settings.experimental.fileDialog.unavailableOnArm');
    case 'isolated':
    case 'unsupportedPlatform':
      return t('settings.experimental.fileDialog.unavailable');
    default:
      return null;
  }
});

const showsLaunchAtStartupNote = computed(() => !!status.value?.enabled && !launchAtStartup.value);

/** A window on screen at every login is not what a warm start for dialogs is for, so it starts hidden. */
async function launchHiddenOnSystemLogin() {
  isEnablingLaunchAtStartup.value = true;

  try {
    await setLaunchAtStartup(true);

    if (launchAtStartup.value && !launchAtStartupHidden.value) {
      await setLaunchAtStartupHidden(true);
    }
  }
  finally {
    isEnablingLaunchAtStartup.value = false;
  }
}

function showError(error: unknown) {
  toast.error(error instanceof Error ? error.message : String(error));
}

async function refresh() {
  try {
    status.value = await getFileDialogIntegrationStatus();
  }
  catch (error) {
    console.error('Failed to read the file dialog integration state:', error);
    showError(error);
  }
}

async function onEnabledChange(enabled: boolean) {
  isApplying.value = true;

  try {
    status.value = await setFileDialogIntegration(enabled);

    if (status.value.enabled) {
      void prelaunchFileDialogWindow();
    }
  }
  catch (error) {
    console.error('Failed to update the file dialog integration:', error);
    showError(error);
    await refresh();
  }
  finally {
    isApplying.value = false;
  }
}

onMounted(refresh);
</script>

<template>
  <SettingsItem
    :title="t('settings.experimental.fileDialog.title')"
    :description="t('settings.experimental.fileDialog.description')"
    :icon="AppWindowIcon"
  >
    <template #title-suffix>
      <SettingsAvailabilityBadge v-if="unavailableReason">
        {{ unavailableReason }}
      </SettingsAvailabilityBadge>
    </template>
    <Switch
      id="file-dialog-integration"
      :disabled="!status || !!unavailableReason || isApplying"
      :model-value="status?.enabled ?? false"
      @update:model-value="onEnabledChange"
    />
    <template
      v-if="status?.conflictingDialogPath || showsLaunchAtStartupNote"
      #nested
    >
      <p
        v-if="status?.conflictingDialogPath"
        class="file-dialog-settings__conflict"
      >
        {{ t('settings.experimental.fileDialog.conflict', { path: status.conflictingDialogPath }) }}
      </p>
      <div
        v-if="showsLaunchAtStartupNote"
        class="file-dialog-settings__startup-note"
      >
        <p class="file-dialog-settings__startup-note-text">
          {{ t('settings.experimental.fileDialog.launchAtStartupHint') }}
        </p>
        <Button
          size="sm"
          :disabled="isEnablingLaunchAtStartup"
          @click="launchHiddenOnSystemLogin"
        >
          {{ t('settings.experimental.fileDialog.launchAtStartupAction') }}
        </Button>
      </div>
    </template>
  </SettingsItem>
</template>

<style scoped>
.file-dialog-settings__conflict {
  color: hsl(var(--destructive));
  font-size: 0.8125rem;
}

.file-dialog-settings__startup-note {
  display: flex;
  flex: 1 1 100%;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem 1rem;
}

.file-dialog-settings__startup-note-text {
  min-width: 0;
  flex: 1 1 20rem;
  color: hsl(var(--muted-foreground));
  font-size: 0.8125rem;
}
</style>
