// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed, markRaw, ref, watch } from 'vue';
import { PackageCheckIcon, SparklesIcon } from '@lucide/vue';
import { Channel, invoke } from '@tauri-apps/api/core';
import { getVersion } from '@tauri-apps/api/app';
import { openUrl } from '@tauri-apps/plugin-opener';
import { useI18n } from 'vue-i18n';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { usePlatformStore } from '@/stores/runtime/platform';
import { toast, ToastStatic, ToastProgress } from '@/components/ui/toaster';

const CHECK_INTERVAL_MS = 6 * 60 * 60 * 1000;
const CHECK_COOLDOWN_MS = 10 * 60 * 1000;
const TOAST_ID = 'app-update';

export interface UpdateInfo {
  latestVersion: string;
  releaseUrl: string;
  installerFileName: string;
  downloadedFileName: string | null;
}

const currentVersion = ref('');
const updateInfo = ref<UpdateInfo | null>(null);
const lastError = ref<string | null>(null);
const hasChecked = ref(false);
const isChecking = ref(false);
const isOpening = ref(false);
const downloadProgress = ref<number | null>(null);
const isBusy = computed(() => isChecking.value || isOpening.value || downloadProgress.value !== null);

let initialized = false;
let checkTimer: ReturnType<typeof setTimeout> | undefined;
let lastNotifiedUpdate: UpdateInfo | null = null;

function errorMessage(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

export function useAppUpdater() {
  const { t } = useI18n();
  const userSettingsStore = useUserSettingsStore();
  const platformStore = usePlatformStore();
  const settings = computed(() => userSettingsStore.userSettings.appUpdates);
  const autoCheck = computed(() => !platformStore.appUpdatesManagedExternally && settings.value.autoCheck);
  const autoDownload = computed(() => autoCheck.value && settings.value.autoDownload);

  function showUpdate(info: UpdateInfo, message?: string) {
    const savedName = info.downloadedFileName;
    const description = [`${t('settings.updates.currentVersion')}: v${currentVersion.value}`];

    if (savedName) {
      description.push(t('notifications.installerSavedAs', { name: savedName }));

      if (platformStore.isPortable) {
        description.push(t('notifications.portableUpdateSavedNextToApp'));
      }
    }

    toast.custom(markRaw(ToastStatic), {
      id: TOAST_ID,
      duration: savedName ? Infinity : 15000,
      componentProps: {
        data: {
          icon: savedName ? PackageCheckIcon : SparklesIcon,
          title: `${t(savedName ? 'notifications.updateDownloaded' : 'notifications.updateAvailable')}: v${info.latestVersion}`,
          description: message ?? description.join('\n'),
          actionText: t(savedName ? 'common.open' : 'common.download'),
          onAction: () => acquireUpdate(info),
          secondaryActionText: t('notifications.viewRelease'),
          onSecondaryAction: () => openUrl(info.releaseUrl).catch(error => toast.error(errorMessage(error))),
        },
      },
    });
    lastNotifiedUpdate = info;
  }

  function showProgress(info: UpdateInfo, progress: number) {
    toast.custom(markRaw(ToastProgress), {
      id: TOAST_ID,
      duration: Infinity,
      componentProps: {
        data: {
          id: TOAST_ID,
          title: `${t('notifications.downloadingUpdate')}: v${info.latestVersion}`,
          description: info.installerFileName,
          progress,
          timer: 0,
          cleanup: () => {},
        },
      },
    });
  }

  async function downloadInstaller(info: UpdateInfo, background: boolean) {
    if (isBusy.value || platformStore.appUpdatesManagedExternally) return;

    lastError.value = null;
    downloadProgress.value = 0;

    if (background) {
      toast.dismiss(TOAST_ID);
    }
    else {
      showProgress(info, 0);
    }

    try {
      const onProgress = new Channel<number>((progress) => {
        if (downloadProgress.value === null) return;

        downloadProgress.value = progress;

        if (!background) showProgress(info, progress);
      });

      const downloaded = await invoke<UpdateInfo>('download_release_installer', {
        version: info.latestVersion,
        onProgress,
      });

      updateInfo.value = downloaded;

      if (!background || autoDownload.value) showUpdate(downloaded);
    }
    catch (error) {
      lastError.value = `${t('notifications.downloadInstallerFailed')}: ${errorMessage(error)}`;

      if (!background) showUpdate(info, lastError.value);
    }
    finally {
      downloadProgress.value = null;
    }
  }

  async function acquireUpdate(info: UpdateInfo) {
    if (isBusy.value || platformStore.appUpdatesManagedExternally || info.latestVersion !== updateInfo.value?.latestVersion) return;

    if (!info.downloadedFileName) {
      await downloadInstaller(info, false);
      return;
    }

    isOpening.value = true;
    lastError.value = null;

    try {
      const opened = await invoke<boolean>('open_release_installer', { version: info.latestVersion });

      if (!opened) {
        updateInfo.value = {
          ...info,
          downloadedFileName: null,
        };
        lastError.value = t('notifications.updateFileChanged');
        showUpdate(updateInfo.value, lastError.value);
      }
    }
    catch (error) {
      lastError.value = errorMessage(error);
      showUpdate(info, lastError.value);
    }
    finally {
      isOpening.value = false;
    }
  }

  async function checkForUpdates(background = false) {
    if (autoCheck.value) scheduleCheck(CHECK_INTERVAL_MS);
    if (isBusy.value || platformStore.appUpdatesManagedExternally) return;

    isChecking.value = true;
    lastError.value = null;
    let info: UpdateInfo | null;

    try {
      info = await invoke<UpdateInfo | null>('check_for_updates');
      updateInfo.value = info;
      hasChecked.value = true;
      await userSettingsStore.set('appUpdates.lastCheckTimestamp', Date.now());
    }
    catch (error) {
      lastError.value = errorMessage(error);
      return;
    }
    finally {
      isChecking.value = false;
    }

    if (!info) {
      if (lastNotifiedUpdate) toast.dismiss(TOAST_ID);
      lastNotifiedUpdate = null;
      return;
    }

    if (background && !autoCheck.value) return;

    if (!info.downloadedFileName && autoDownload.value) {
      await downloadInstaller(info, true);
      return;
    }

    if (!background
      || lastNotifiedUpdate?.latestVersion !== info.latestVersion
      || lastNotifiedUpdate.downloadedFileName !== info.downloadedFileName) {
      showUpdate(info);
    }
  }

  function scheduleCheck(delay: number) {
    clearTimeout(checkTimer);
    checkTimer = setTimeout(() => {
      if (autoCheck.value) void checkForUpdates(true);
    }, delay);
  }

  async function initAutoCheck() {
    if (initialized) return;
    initialized = true;
    currentVersion.value = await getVersion().catch(() => '—');

    if (platformStore.appUpdatesManagedExternally) return;

    watch(autoCheck, (enabled) => {
      clearTimeout(checkTimer);

      if (!enabled) {
        toast.dismiss(TOAST_ID);
        return;
      }

      void checkForUpdates(true);
    });

    watch(() => settings.value.autoDownload, (enabled) => {
      const info = updateInfo.value;

      if (enabled && autoCheck.value && info && !info.downloadedFileName) {
        void downloadInstaller(info, true);
      }
    });

    if (!autoCheck.value) return;

    const elapsed = Date.now() - settings.value.lastCheckTimestamp;

    if (elapsed >= 0 && elapsed < CHECK_COOLDOWN_MS) {
      scheduleCheck(CHECK_COOLDOWN_MS - elapsed);
      return;
    }

    await checkForUpdates(true);
  }

  return {
    isBusy,
    isChecking,
    downloadProgress,
    updateInfo,
    lastError,
    hasChecked,
    currentVersion,
    checkForUpdates,
    acquireUpdate,
    initAutoCheck,
  };
}
