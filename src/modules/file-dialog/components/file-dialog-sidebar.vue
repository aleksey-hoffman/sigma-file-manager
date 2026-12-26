<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, ref, watch, type Component } from 'vue';
import { useI18n } from 'vue-i18n';
import { FileIcon } from '@lucide/vue';
import { ScrollArea } from '@/components/ui/scroll-area';
import { useDrives } from '@/modules/home/composables/use-drives';
import {
  getDirectoryIconComponent,
  getIconComponent,
  useUserDirectories,
} from '@/modules/home/composables/use-user-directories';
import { isFavoriteFile } from '@/modules/nav-sidebar/utils/is-favorite-file';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import { createDriveEntryMetadata, getDriveIconComponent } from '@/utils/drive-icon';
import { arePathsEquivalent } from '@/utils/file-operation-paths';
import { getPathDisplayName, getPathDisplayValue } from '@/utils/normalize-path';
import { isRecycleBinVirtualPath } from '@/utils/virtual-path-constants';
import { isDirectory } from '../api';

interface Place {
  path: string;
  name: string;
  icon: Component;
  isFile?: boolean;
  usedPercent?: number;
}

const props = defineProps<{
  appName: string;
  recentFolders: string[];
  currentPath: string;
}>();

const emit = defineEmits<{
  open: [path: string, isFile: boolean];
}>();

const { t } = useI18n();
const { drives } = useDrives();
const { userDirectories } = useUserDirectories();
const userStatsStore = useUserStatsStore();
const missingFolders = ref<string[]>([]);

watch(() => props.recentFolders, (folders) => {
  missingFolders.value = [];

  for (const folder of folders) {
    void hideIfMissing(folder);
  }
}, { immediate: true });

/** Each folder on its own: one on an unreachable drive must not hold back the others. */
async function hideIfMissing(folder: string) {
  if (!await isDirectory(folder)) {
    missingFolders.value.push(folder);
  }
}

const recentPlaces = computed<Place[]>(() => props.recentFolders
  .filter(folder => !missingFolders.value.includes(folder))
  .map(folder => ({
    path: folder,
    name: getPathDisplayName(folder, t),
    icon: getDirectoryIconComponent(folder, userDirectories.value),
  })));

const quickAccessPlaces = computed<Place[]>(() => {
  const directoryPlaces = userDirectories.value.map(directory => ({
    path: directory.path,
    name: directory.customTitle || (directory.titleKey ? t(directory.titleKey) : getPathDisplayName(directory.path, t)),
    icon: getIconComponent(directory.iconName),
  }));
  const favoritePlaces = userStatsStore.favorites
    .filter(favorite => !isRecycleBinVirtualPath(favorite.path)
      && !directoryPlaces.some(place => arePathsEquivalent(place.path, favorite.path)))
    .map((favorite) => {
      const isFile = isFavoriteFile(favorite);

      return {
        path: favorite.path,
        name: getPathDisplayName(favorite.path, t),
        icon: isFile ? FileIcon : getDirectoryIconComponent(favorite.path, userDirectories.value),
        isFile,
      };
    });

  return [...directoryPlaces, ...favoritePlaces];
});

const drivePlaces = computed<Place[]>(() => drives.value
  .filter(drive => drive.is_mounted)
  .map(drive => ({
    path: drive.path,
    name: drive.name,
    icon: getDriveIconComponent(createDriveEntryMetadata(drive)),
    usedPercent: drive.total_space > 0 ? drive.percent_used : undefined,
  })));

const sections = computed(() => [
  {
    id: 'recent',
    title: props.appName ? t('fileDialog.recentInApp', { app: props.appName }) : t('addressBar.recent'),
    places: recentPlaces.value,
  },
  {
    id: 'quick-access',
    title: t('quickAccess.title'),
    places: quickAccessPlaces.value,
  },
  {
    id: 'drives',
    title: t('drives.title'),
    places: drivePlaces.value,
  },
].filter(section => section.places.length > 0));

function isCurrentPlace(place: Place): boolean {
  return !!props.currentPath && arePathsEquivalent(place.path, props.currentPath);
}
</script>

<template>
  <ScrollArea class="file-dialog-sidebar">
    <nav class="file-dialog-sidebar__content">
      <section
        v-for="section in sections"
        :key="section.id"
        class="file-dialog-sidebar__section"
      >
        <h2 class="file-dialog-sidebar__title">
          {{ section.title }}
        </h2>
        <button
          v-for="place in section.places"
          :key="place.path"
          type="button"
          class="file-dialog-sidebar__place"
          :class="{ 'file-dialog-sidebar__place--current': isCurrentPlace(place) }"
          :aria-current="isCurrentPlace(place) || undefined"
          :aria-label="place.name"
          :title="getPathDisplayValue(place.path)"
          @click="emit('open', place.path, place.isFile ?? false)"
        >
          <component
            :is="place.icon"
            :size="16"
            class="file-dialog-sidebar__icon"
          />
          <span class="file-dialog-sidebar__name">{{ place.name }}</span>
          <span
            v-if="place.usedPercent !== undefined"
            class="file-dialog-sidebar__meter"
          >
            <span
              class="file-dialog-sidebar__meter-fill"
              :style="{ width: `${place.usedPercent}%` }"
            />
          </span>
        </button>
      </section>
    </nav>
  </ScrollArea>
</template>

<style scoped>
.file-dialog-sidebar {
  width: 204px;
  flex-shrink: 0;

  --file-dialog-sidebar-accent: color-mix(in oklch, hsl(var(--primary)), white 35%);
}

.file-dialog-sidebar__content {
  padding: 4px 8px 12px 10px;
}

.file-dialog-sidebar__section + .file-dialog-sidebar__section {
  margin-top: 14px;
}

.file-dialog-sidebar__title {
  overflow: hidden;
  margin: 4px 8px;
  color: hsl(var(--muted-foreground));
  font-size: 11.5px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-dialog-sidebar__place {
  display: flex;
  width: 100%;
  height: 30px;
  align-items: center;
  border-radius: var(--radius-sm);
  font-size: 13px;
  gap: 9px;
  padding-inline: 8px;
  text-align: start;
}

.file-dialog-sidebar__place:hover {
  background-color: hsl(var(--foreground) / 6%);
}

.file-dialog-sidebar__place:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: -2px;
}

.file-dialog-sidebar__place--current {
  background-color: hsl(var(--primary) / 20%);
}

.file-dialog-sidebar__icon {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
}

.file-dialog-sidebar__place--current .file-dialog-sidebar__icon {
  color: var(--file-dialog-sidebar-accent);
}

.file-dialog-sidebar__name {
  overflow: hidden;
  min-width: 0;
  flex: 1;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-dialog-sidebar__meter {
  overflow: hidden;
  width: 34px;
  height: 4px;
  flex-shrink: 0;
  border-radius: 2px;
  background-color: hsl(var(--foreground) / 12%);
}

.file-dialog-sidebar__meter-fill {
  display: block;
  height: 100%;
  background-color: var(--file-dialog-sidebar-accent);
}

@media (width < 760px) {
  .file-dialog-sidebar {
    width: 48px;
  }

  .file-dialog-sidebar__content {
    padding-inline: 8px;
  }

  .file-dialog-sidebar__section + .file-dialog-sidebar__section {
    padding-top: 6px;
    border-top: 1px solid hsl(var(--border));
    margin-top: 6px;
  }

  .file-dialog-sidebar__title,
  .file-dialog-sidebar__name,
  .file-dialog-sidebar__meter {
    display: none;
  }
}
</style>
