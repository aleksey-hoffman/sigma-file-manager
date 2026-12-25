// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  ref, onMounted, computed, watch, effectScope, readonly,
} from 'vue';
import {
  audioDir,
  desktopDir,
  documentDir,
  downloadDir,
  homeDir,
  pictureDir,
  videoDir,
} from '@tauri-apps/api/path';
import type { Component } from 'vue';
import normalizePath, {
  canonicalizePath,
  isUnixFilesystemRoot,
  isWindowsDriveRootPath,
} from '@/utils/normalize-path';
import {
  HardDriveIcon,
  HomeIcon,
  MonitorIcon,
  DownloadIcon,
  FileTextIcon,
  ImageIcon,
  VideoIcon,
  MusicIcon,
  FolderIcon,
  FolderOpenIcon,
  FileIcon,
  ArchiveIcon,
  BookIcon,
  BookmarkIcon,
  BoxIcon,
  BriefcaseIcon,
  CameraIcon,
  CloudIcon,
  CodeIcon,
  CoffeeIcon,
  CompassIcon,
  CpuIcon,
  DatabaseIcon,
  FilmIcon,
  GamepadIcon,
  GiftIcon,
  GlobeIcon,
  HeartIcon,
  InboxIcon,
  LayersIcon,
  LibraryIcon,
  MailIcon,
  MapIcon,
  MicIcon,
  PackageIcon,
  PaletteIcon,
  PenToolIcon,
  PhoneIcon,
  PieChartIcon,
  PrinterIcon,
  RadioIcon,
  RocketIcon,
  SaveIcon,
  ScissorsIcon,
  ServerIcon,
  SettingsIcon,
  ShieldIcon,
  ShoppingBagIcon,
  StarIcon,
  SunIcon,
  TerminalIcon,
  TruckIcon,
  TvIcon,
  UmbrellaIcon,
  UserIcon,
  WalletIcon,
  WifiIcon,
  ZapIcon,
} from '@lucide/vue';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import type { UserDirectoryCustomization, UserDirectoriesCustomizations } from '@/types/user-settings';
import uniqueId from '@/utils/unique-id';
import { getLucideIcon } from '@/utils/lucide-icons';

export interface UserDirectory {
  id: string;
  titleKey?: string;
  customTitle?: string;
  iconName: string;
  customIconName?: string;
  path: string;
}

interface UserDirectoryDefinition {
  name: string;
  titleKey: string;
  iconName: string;
  pathFn: () => Promise<string>;
}

export const userDirectoryIconNames = [
  'HomeIcon',
  'MonitorIcon',
  'DownloadIcon',
  'FileTextIcon',
  'ImageIcon',
  'VideoIcon',
  'MusicIcon',
  'FolderIcon',
  'FolderOpenIcon',
  'FileIcon',
  'ArchiveIcon',
  'BookIcon',
  'BookmarkIcon',
  'BoxIcon',
  'BriefcaseIcon',
  'CameraIcon',
  'CloudIcon',
  'CodeIcon',
  'CoffeeIcon',
  'CompassIcon',
  'CpuIcon',
  'DatabaseIcon',
  'FilmIcon',
  'GamepadIcon',
  'GiftIcon',
  'GlobeIcon',
  'HeartIcon',
  'InboxIcon',
  'LayersIcon',
  'LibraryIcon',
  'MailIcon',
  'MapIcon',
  'MicIcon',
  'PackageIcon',
  'PaletteIcon',
  'PenToolIcon',
  'PhoneIcon',
  'PieChartIcon',
  'PrinterIcon',
  'RadioIcon',
  'RocketIcon',
  'SaveIcon',
  'ScissorsIcon',
  'ServerIcon',
  'SettingsIcon',
  'ShieldIcon',
  'ShoppingBagIcon',
  'StarIcon',
  'SunIcon',
  'TerminalIcon',
  'TruckIcon',
  'TvIcon',
  'UmbrellaIcon',
  'UserIcon',
  'WalletIcon',
  'WifiIcon',
  'ZapIcon',
] as const;

export type UserDirectoryIconName = typeof userDirectoryIconNames[number];

const userDirectoryIcons: Record<UserDirectoryIconName, Component> = {
  HomeIcon,
  MonitorIcon,
  DownloadIcon,
  FileTextIcon,
  ImageIcon,
  VideoIcon,
  MusicIcon,
  FolderIcon,
  FolderOpenIcon,
  FileIcon,
  ArchiveIcon,
  BookIcon,
  BookmarkIcon,
  BoxIcon,
  BriefcaseIcon,
  CameraIcon,
  CloudIcon,
  CodeIcon,
  CoffeeIcon,
  CompassIcon,
  CpuIcon,
  DatabaseIcon,
  FilmIcon,
  GamepadIcon,
  GiftIcon,
  GlobeIcon,
  HeartIcon,
  InboxIcon,
  LayersIcon,
  LibraryIcon,
  MailIcon,
  MapIcon,
  MicIcon,
  PackageIcon,
  PaletteIcon,
  PenToolIcon,
  PhoneIcon,
  PieChartIcon,
  PrinterIcon,
  RadioIcon,
  RocketIcon,
  SaveIcon,
  ScissorsIcon,
  ServerIcon,
  SettingsIcon,
  ShieldIcon,
  ShoppingBagIcon,
  StarIcon,
  SunIcon,
  TerminalIcon,
  TruckIcon,
  TvIcon,
  UmbrellaIcon,
  UserIcon,
  WalletIcon,
  WifiIcon,
  ZapIcon,
};

export function getIconComponent(iconName: string): Component {
  return userDirectoryIcons[iconName as UserDirectoryIconName]
    ?? getLucideIcon(iconName)
    ?? FolderIcon;
}

export function getDirectoryIconComponent(path: string, directories: readonly UserDirectory[]): Component {
  if (isWindowsDriveRootPath(path) || isUnixFilesystemRoot(path)) {
    return HardDriveIcon;
  }

  const directoryPath = canonicalizePath(path);
  const userDirectory = directories.find(directory => canonicalizePath(directory.path) === directoryPath);
  return userDirectory ? getIconComponent(userDirectory.iconName) : FolderIcon;
}

function isBuiltInDirectoryId(directoryId: string): boolean {
  return directoryDefinitions.some(definition => definition.name === directoryId);
}

const directoryDefinitions: UserDirectoryDefinition[] = [
  {
    name: 'home',
    titleKey: 'userDirs.home',
    iconName: 'HomeIcon',
    pathFn: homeDir,
  },
  {
    name: 'desktop',
    titleKey: 'userDirs.desktop',
    iconName: 'MonitorIcon',
    pathFn: desktopDir,
  },
  {
    name: 'downloads',
    titleKey: 'userDirs.downloads',
    iconName: 'DownloadIcon',
    pathFn: downloadDir,
  },
  {
    name: 'documents',
    titleKey: 'userDirs.documents',
    iconName: 'FileTextIcon',
    pathFn: documentDir,
  },
  {
    name: 'pictures',
    titleKey: 'userDirs.pictures',
    iconName: 'ImageIcon',
    pathFn: pictureDir,
  },
  {
    name: 'videos',
    titleKey: 'userDirs.videos',
    iconName: 'VideoIcon',
    pathFn: videoDir,
  },
  {
    name: 'music',
    titleKey: 'userDirs.music',
    iconName: 'MusicIcon',
    pathFn: audioDir,
  },
];

const userDirectories = ref<UserDirectory[]>([]);
const isLoading = ref(false);
const error = ref<string | null>(null);
const defaultPaths = ref<Record<string, string>>({});
let defaultPathsInitialized = false;
let isWatchingCustomizations = false;
const customizationsWatchScope = effectScope(true);

async function initDefaultPaths() {
  if (defaultPathsInitialized) {
    return;
  }

  for (const definition of directoryDefinitions) {
    try {
      defaultPaths.value[definition.name] = normalizePath(await definition.pathFn());
    }
    catch {
      continue;
    }
  }

  defaultPathsInitialized = true;
}

function buildUserDirectories(customizations: UserDirectoriesCustomizations): UserDirectory[] {
  const directories: UserDirectory[] = [];

  for (const definition of directoryDefinitions) {
    const defaultPath = defaultPaths.value[definition.name];

    if (!defaultPath) {
      continue;
    }

    const customization = customizations[definition.name];

    if (customization?.deleted) {
      continue;
    }

    const customPath = customization?.path ? normalizePath(customization.path) : undefined;

    directories.push({
      id: definition.name,
      titleKey: definition.titleKey,
      customTitle: customization?.title,
      iconName: customization?.icon || definition.iconName,
      customIconName: customization?.icon,
      path: customPath || defaultPath,
    });
  }

  for (const [directoryId, customization] of Object.entries(customizations)) {
    if (isBuiltInDirectoryId(directoryId) || customization.deleted) {
      continue;
    }

    const customPath = customization.path ? normalizePath(customization.path) : undefined;

    if (!customPath) {
      continue;
    }

    directories.push({
      id: directoryId,
      customTitle: customization.title,
      iconName: customization.icon || 'FolderIcon',
      customIconName: customization.icon,
      path: customPath,
    });
  }

  return directories;
}

function watchCustomizations() {
  if (isWatchingCustomizations) {
    return;
  }

  isWatchingCustomizations = true;
  const userSettingsStore = useUserSettingsStore();

  customizationsWatchScope.run(() => {
    watch(
      () => userSettingsStore.userSettings.userDirectories,
      (newCustomizations) => {
        if (defaultPathsInitialized) {
          userDirectories.value = buildUserDirectories(newCustomizations || {});
        }
      },
      { deep: true },
    );
  });
}

export async function fetchUserDirectories() {
  isLoading.value = true;
  error.value = null;

  try {
    watchCustomizations();
    await initDefaultPaths();
    const customizations = useUserSettingsStore().userSettings.userDirectories || {};
    userDirectories.value = buildUserDirectories(customizations);
  }
  catch (fetchError: unknown) {
    const errorMessage = fetchError instanceof Error ? fetchError.message : String(fetchError);
    error.value = errorMessage;
    console.error('Failed to fetch user directories:', fetchError);
  }
  finally {
    isLoading.value = false;
  }
}

export const sharedUserDirectories = readonly(userDirectories);

export function useUserDirectories() {
  const userSettingsStore = useUserSettingsStore();
  const isEmpty = computed(() => userDirectories.value.length === 0 && !isLoading.value);

  async function updateUserDirectory(directoryId: string, customization: UserDirectoryCustomization) {
    const currentCustomizations = { ...userSettingsStore.userSettings.userDirectories };
    const normalizedCustomization: UserDirectoryCustomization = {
      title: customization.title,
      path: customization.path ? normalizePath(customization.path) : undefined,
      icon: customization.icon,
      deleted: false,
    };

    if (isBuiltInDirectoryId(directoryId)) {
      const defaultPath = defaultPaths.value[directoryId];
      const hasTitle = !!normalizedCustomization.title;
      const hasIcon = !!normalizedCustomization.icon;
      const hasCustomPath = !!normalizedCustomization.path && normalizedCustomization.path !== defaultPath;

      if (hasTitle || hasIcon || hasCustomPath) {
        currentCustomizations[directoryId] = {
          title: normalizedCustomization.title,
          path: hasCustomPath ? normalizedCustomization.path : undefined,
          icon: normalizedCustomization.icon,
          deleted: false,
        };
      }
      else {
        delete currentCustomizations[directoryId];
      }

      await userSettingsStore.set('userDirectories', currentCustomizations);
      return;
    }

    currentCustomizations[directoryId] = {
      title: normalizedCustomization.title,
      path: normalizedCustomization.path,
      icon: normalizedCustomization.icon,
      deleted: false,
    };

    await userSettingsStore.set('userDirectories', currentCustomizations);
  }

  async function deleteUserDirectory(directoryId: string) {
    const currentCustomizations = { ...userSettingsStore.userSettings.userDirectories };

    if (isBuiltInDirectoryId(directoryId)) {
      currentCustomizations[directoryId] = {
        deleted: true,
      };
    }
    else {
      delete currentCustomizations[directoryId];
    }

    await userSettingsStore.set('userDirectories', currentCustomizations);
  }

  async function createUserDirectory(customization: UserDirectoryCustomization) {
    const directoryPath = customization.path ? normalizePath(customization.path) : '';

    if (!directoryPath) {
      return '';
    }

    const directoryId = uniqueId();
    const currentCustomizations = { ...userSettingsStore.userSettings.userDirectories };

    currentCustomizations[`custom:${directoryId}`] = {
      title: customization.title || undefined,
      path: directoryPath,
      icon: customization.icon || undefined,
      deleted: false,
    };

    await userSettingsStore.set('userDirectories', currentCustomizations);
    return directoryId;
  }

  onMounted(() => {
    if (!defaultPathsInitialized) {
      fetchUserDirectories();
    }
  });

  return {
    userDirectories,
    isLoading,
    error,
    isEmpty,
    refresh: fetchUserDirectories,
    createUserDirectory,
    deleteUserDirectory,
    updateUserDirectory,
  };
}
