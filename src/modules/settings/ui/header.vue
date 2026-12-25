<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { version as getOsVersion } from '@tauri-apps/plugin-os';
import { openUrl } from '@tauri-apps/plugin-opener';
import { CopyIcon, ExternalLinkIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import logoImage from '@/assets/icons/logo-1024x1024.png';
import externalLinks from '@/data/external-links';
import { useAppUpdater } from '@/modules/app-updater';
import { formatAppVersionInfo } from '@/modules/settings/utils/app-version-info';
import { usePlatformStore } from '@/stores/runtime/platform';
import { copyTextWithToast } from '@/utils/copy-text-with-toast';
import { getPlatformInfo } from '@/utils/platform-info';

const { t } = useI18n();
const platformStore = usePlatformStore();
const { currentVersion } = useAppUpdater();

const projectLinks = [
  {
    labelKey: 'settings.actions.projectPage',
    url: externalLinks.githubRepoLink,
  },
  {
    labelKey: 'settings.actions.requestsIssues',
    url: externalLinks.githubIssuesLink,
  },
  {
    labelKey: 'settings.actions.license',
    url: externalLinks.githubLicenseLink,
  },
];

async function copyVersionInfo() {
  const { os, arch } = getPlatformInfo();
  const versionInfo = formatAppVersionInfo({
    appVersion: currentVersion.value,
    os,
    osVersion: getOsVersion(),
    arch,
    updatesManagedExternally: platformStore.appUpdatesManagedExternally,
    isPortable: platformStore.isPortable,
  });

  await copyTextWithToast(versionInfo, t('notifications.copied'));
}
</script>

<template>
  <div class="settings-header">
    <img :src="logoImage">
    <div class="settings-header__content">
      <div class="settings-header__title-row">
        <h2 class="settings-header__title">
          {{ t('app.name') }}
        </h2>
        <Tooltip v-if="currentVersion">
          <TooltipTrigger as-child>
            <Button
              variant="ghost"
              size="sm"
              class="settings-header__version"
              @click="copyVersionInfo"
            >
              <bdi>{{ `v${currentVersion}` }}</bdi>
              <CopyIcon :size="14" />
            </Button>
          </TooltipTrigger>
          <TooltipContent>
            {{ t('settings.actions.copyVersionInfo') }}
          </TooltipContent>
        </Tooltip>
      </div>
      <p class="settings-header__description">
        {{ t('app.description') }}
        <br>{{ t('app.copyright') }}
      </p>
      <div class="settings-header__links">
        <Button
          v-for="projectLink in projectLinks"
          :key="projectLink.url"
          variant="secondary"
          size="sm"
          @click="openUrl(projectLink.url)"
        >
          <ExternalLinkIcon :size="16" />
          {{ t(projectLink.labelKey) }}
        </Button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.settings-header {
  display: flex;
  align-items: flex-start;
  padding-bottom: 1rem;
  border-bottom: 1px solid hsl(var(--border));
  gap: 2rem;
}

.settings-header img {
  width: 64px;
  height: 64px;
}

.settings-header__content {
  min-width: 0;
  flex: 1;
}

.settings-header__title-row {
  display: flex;
  min-height: 28px;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.25rem 0.5rem;
}

.settings-header__title {
  margin: 0;
  color: hsl(var(--foreground));
  font-size: 1.125rem;
  font-weight: 600;
}

.settings-header__version {
  color: hsl(var(--muted-foreground));
  gap: 0.375rem;
}

.settings-header__description {
  margin: 0;
  color: hsl(var(--muted-foreground));
  font-size: 0.875rem;
}

.settings-header__links {
  display: flex;
  flex-wrap: wrap;
  margin-top: 12px;
  gap: 0.5rem;
}

@media (width <= 768px) {
  .settings-header {
    gap: 1rem;
  }

  .settings-header img {
    width: 36px;
    height: 36px;
  }

  .settings-header__description {
    font-size: 0.75rem;
  }
}
</style>
