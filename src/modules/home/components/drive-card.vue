<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, ref } from 'vue';
import { useRouter } from 'vue-router';
import { useI18n } from 'vue-i18n';
import {
  HardDriveIcon, Loader2Icon, NetworkIcon, UsbIcon, UnplugIcon,
} from '@lucide/vue';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { openNavigatorPath, openNavigatorPathInNewTab } from '@/utils/open-navigator-directory';
import { usePlatformStore } from '@/stores/runtime/platform';
import { isolateLeftToRight } from '@/utils/bidi';
import toReadableBytes from '@/utils/to-readable-bytes';
import { getPathDisplayValue } from '@/utils/normalize-path';
import type { DriveInfo } from '@/types/drive-info';
import { canDisconnectDriveMetadata } from '@/utils/drive-disconnect-policy';
import { disconnectDrive } from '@/utils/disconnect-drive';
import { refreshDrives } from '@/modules/home/composables/use-drives';
import { mountDevice } from '@/modules/home/utils/mount';
import { createDriveEntryMetadata } from '@/utils/drive-icon';
import { CircularProgress, LinearBar, EdgeIndicator } from './indicators';
import UbuntuWslIcon from '@/components/icons/ubuntu-wsl-icon.vue';

const props = defineProps<{
  drive: DriveInfo;
}>();

const router = useRouter();
const { t } = useI18n();
const userSettingsStore = useUserSettingsStore();
const platformStore = usePlatformStore();

const isMounting = ref(false);
const isUnmounting = ref(false);

const LOW_SPACE_THRESHOLD = 15;

const showIndicator = computed(() => userSettingsStore.userSettings.driveCard.showSpaceIndicator);
const indicatorStyle = computed(() => userSettingsStore.userSettings.driveCard.spaceIndicatorStyle);
const hasSpaceData = computed(() => props.drive.total_space > 0);

const isLowSpace = computed(() => hasSpaceData.value && props.drive.percent_used >= (100 - LOW_SPACE_THRESHOLD));

const formattedSpaceInfo = computed(() => {
  if (!props.drive.is_mounted) {
    return t('drives.notMounted');
  }

  if (!hasSpaceData.value) {
    return isolateLeftToRight(getPathDisplayValue(props.drive.mount_point));
  }

  const available = isolateLeftToRight(toReadableBytes(props.drive.available_space, 1));
  const total = isolateLeftToRight(toReadableBytes(props.drive.total_space, 1));
  return t('drives.freeOf', {
    available,
    total,
  });
});

const isCircular = computed(() => indicatorStyle.value === 'circular');
const isLinearVertical = computed(() => indicatorStyle.value === 'linearVertical');
const isLinearHorizontal = computed(() => indicatorStyle.value === 'linearHorizontal');
const isLinearHorizontalCentered = computed(() => indicatorStyle.value === 'linearHorizontalCentered');

const isWslDrive = computed(() => props.drive.drive_type === 'WSL');
const unmountLabel = computed(() => (
  props.drive.drive_type === 'Network' ? t('drives.disconnect') : t('drives.unmount')
));

const canUnmount = computed(() => canDisconnectDriveMetadata(
  createDriveEntryMetadata(props.drive),
  platformStore.currentPlatform,
));

const driveIcon = computed(() => {
  if (props.drive.drive_type === 'Network') {
    return NetworkIcon;
  }

  return props.drive.is_removable ? UsbIcon : HardDriveIcon;
});

function handleMouseDown(event: MouseEvent) {
  if (event.button !== 1) {
    return;
  }

  event.preventDefault();
  event.stopPropagation();
  void openDrive({ newTab: true });
}

async function openDrive(options?: { newTab?: boolean }) {
  if (!props.drive.is_mounted) {
    await mountAndNavigate(options);
    return;
  }

  navigateToDrive(props.drive.path, options);
}

async function mountAndNavigate(options?: { newTab?: boolean }) {
  isMounting.value = true;

  try {
    const mountPoint = await mountDevice(props.drive.device_path);

    if (mountPoint) {
      navigateToDrive(mountPoint, options);
    }
  }
  catch (mountError) {
    console.error('Failed to mount drive:', mountError);
  }
  finally {
    isMounting.value = false;
  }
}

function navigateToDrive(drivePath: string, options?: { newTab?: boolean }) {
  if (options?.newTab) {
    openNavigatorPathInNewTab(router, drivePath);
    return;
  }

  openNavigatorPath(router, drivePath);
}

async function handleUnmount(clickEvent: MouseEvent) {
  clickEvent.stopPropagation();

  if (isUnmounting.value) {
    return;
  }

  isUnmounting.value = true;

  try {
    await disconnectDrive({
      devicePath: props.drive.device_path,
      mountPoint: props.drive.mount_point,
      driveType: props.drive.drive_type,
    });
    await refreshDrives();
  }
  catch (refreshError) {
    console.error('Failed to refresh drives after disconnect:', refreshError);
  }
  finally {
    isUnmounting.value = false;
  }
}
</script>

<template>
  <button
    type="button"
    class="drive-card"
    :class="{
      'drive-card--circular': isCircular && showIndicator && hasSpaceData && drive.is_mounted,
      'drive-card--unmounted': !drive.is_mounted,
    }"
    @click="openDrive()"
    @mousedown="handleMouseDown"
  >
    <EdgeIndicator
      v-if="drive.is_mounted && hasSpaceData && showIndicator && isLinearVertical"
      direction="vertical"
      :percent-used="drive.percent_used"
      :is-low-space="isLowSpace"
    />

    <EdgeIndicator
      v-if="drive.is_mounted && hasSpaceData && showIndicator && isLinearHorizontal"
      direction="horizontal"
      :percent-used="drive.percent_used"
      :is-low-space="isLowSpace"
    />

    <div class="drive-card__preview">
      <CircularProgress
        v-if="drive.is_mounted && hasSpaceData && showIndicator && isCircular"
        :percent-used="drive.percent_used"
        :is-low-space="isLowSpace"
      />

      <template v-else>
        <UbuntuWslIcon
          v-if="isWslDrive"
          :size="20"
          class="drive-card__icon"
        />
        <component
          v-else
          :is="driveIcon"
          :size="20"
          class="drive-card__icon"
        />
        <span
          v-if="drive.is_mounted && hasSpaceData"
          class="drive-card__percent"
        >
          {{ drive.percent_used }}%
        </span>
      </template>
    </div>

    <div class="drive-card__content">
      <div class="drive-card__name">
        {{ drive.name }}
      </div>

      <LinearBar
        v-if="drive.is_mounted && hasSpaceData && showIndicator && isLinearHorizontalCentered"
        :percent-used="drive.percent_used"
        :is-low-space="isLowSpace"
      />

      <div class="drive-card__space-info">
        <template v-if="isMounting">
          {{ t('drives.mounting') }}...
        </template>
        <template v-else>
          {{ formattedSpaceInfo }}
        </template>
      </div>
    </div>

    <button
      v-if="canUnmount"
      type="button"
      class="drive-card__eject"
      :title="unmountLabel"
      :aria-label="unmountLabel"
      :disabled="isUnmounting"
      @click="handleUnmount"
      @mousedown.stop
    >
      <Loader2Icon
        v-if="isUnmounting"
        :size="14"
        class="drive-card__eject-spinner"
      />
      <UnplugIcon
        v-else
        :size="14"
      />
    </button>
  </button>
</template>

<style>
.drive-card {
  position: relative;
  display: grid;
  overflow: hidden;
  width: 100%;
  height: 100%;
  align-items: center;
  padding: 0;
  border: none;
  border-radius: var(--radius);
  background-color: hsl(var(--card));
  color: hsl(var(--card-foreground));
  cursor: pointer;
  gap: 0;
  grid-template-columns: 56px 1fr auto;
  padding-inline-end: 8px;
  text-align: start;
  transition: background-color var(--hover-transition-duration-out) var(--hover-transition-easing-out);
}

.drive-card:hover {
  background-color: hsl(var(--muted));
  transition: background-color var(--hover-transition-duration-in);
}

.drive-card:focus-visible {
  outline: 2px solid hsl(var(--ring) / 20%);
  outline-offset: var(--ring-outline-offset);
}

.drive-card--circular {
  grid-template-columns: 60px 1fr;
}

.drive-card--unmounted {
  opacity: 0.6;
  transition: background-color var(--hover-transition-duration-out) var(--hover-transition-easing-out), opacity var(--hover-transition-duration-out) var(--hover-transition-easing-out);
}

.drive-card--unmounted:hover {
  opacity: 1;
  transition: background-color var(--hover-transition-duration-in), opacity var(--hover-transition-duration-in);
}

.drive-card__preview {
  position: relative;
  display: flex;
  width: 56px;
  height: 56px;
  flex-direction: column;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  gap: 2px;
}

.drive-card--circular .drive-card__preview {
  width: 60px;
  height: 60px;
}

.drive-card__icon {
  color: hsl(var(--muted-foreground));
}

.drive-card__percent {
  color: hsl(var(--muted-foreground));
  font-size: 11px;
  font-weight: 500;
}

.drive-card__content {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  padding: 8px 0;
  gap: 4px;
}

.drive-card__name {
  overflow: hidden;
  color: hsl(var(--foreground));
  font-size: 13px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.drive-card__space-info {
  color: hsl(var(--muted-foreground));
  font-size: 12px;
}

.drive-card__eject {
  display: flex;
  width: 28px;
  height: 28px;
  align-items: center;
  justify-content: center;
  padding: 0;
  border: none;
  border-radius: var(--radius);
  background: transparent;
  color: hsl(var(--muted-foreground));
  cursor: pointer;
  opacity: 0;
  transition:
    opacity var(--hover-transition-duration-out) var(--hover-transition-easing-out),
    color var(--hover-transition-duration-out) var(--hover-transition-easing-out),
    background-color var(--hover-transition-duration-out) var(--hover-transition-easing-out);
}

.drive-card:hover .drive-card__eject,
.drive-card__eject:focus-visible,
.drive-card__eject:disabled {
  opacity: 1;
  transition: opacity var(--hover-transition-duration-in);
}

.drive-card__eject:disabled {
  cursor: wait;
}

.drive-card__eject-spinner {
  animation: sigma-ui-spin 0.8s linear infinite;
}

.drive-card__eject:hover {
  background-color: hsl(var(--accent));
  color: hsl(var(--accent-foreground));
}
</style>
