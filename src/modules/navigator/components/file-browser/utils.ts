// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { convertFileSrc } from '@tauri-apps/api/core';
import {
  FolderIcon,
  FileIcon,
  FileTextIcon,
  FileImageIcon,
  FileVideoIcon,
  FileAudioIcon,
  FileCodeIcon,
  FileArchiveIcon,
} from '@lucide/vue';
import type { Component } from 'vue';
import { FILE_EXTENSIONS } from '@/constants';
import type { DirEntry } from '@/types/dir-entry';
import { i18n } from '@/localization';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { isolateLeftToRight } from '@/utils/bidi';
import {
  isFileBrowserImageEntry,
  isFileBrowserVideoEntry,
} from './file-browser-entry-groups';
import {
  formatAbsoluteDateDisplay,
  formatRelativeDateDisplay,
} from '@/utils/relative-date-display';

export function isImageFile(entry: DirEntry): boolean {
  return isFileBrowserImageEntry(entry);
}

export function isVideoFile(entry: DirEntry): boolean {
  return isFileBrowserVideoEntry(entry);
}

export function getImageSrc(entry: DirEntry): string {
  return convertFileSrc(entry.path);
}

const DEFAULT_FILE_ICON_BY_EXTENSION = new Map<string, Component>();

for (const [extensions, icon] of [
  [FILE_EXTENSIONS.IMAGE, FileImageIcon],
  [FILE_EXTENSIONS.VIDEO, FileVideoIcon],
  [FILE_EXTENSIONS.AUDIO, FileAudioIcon],
  [FILE_EXTENSIONS.CODE, FileCodeIcon],
  [FILE_EXTENSIONS.ARCHIVE, FileArchiveIcon],
  [FILE_EXTENSIONS.TEXT, FileTextIcon],
] as const) {
  for (const extension of extensions) {
    if (!DEFAULT_FILE_ICON_BY_EXTENSION.has(extension)) {
      DEFAULT_FILE_ICON_BY_EXTENSION.set(extension, icon);
    }
  }
}

export function getDefaultFileIconComponent(options: {
  isDirectory: boolean;
  extension?: string | null;
}): Component {
  if (options.isDirectory) return FolderIcon;

  const extension = options.extension?.toLowerCase();
  if (!extension) return FileIcon;

  return DEFAULT_FILE_ICON_BY_EXTENSION.get(extension) ?? FileIcon;
}

export function getFileIcon(entry: DirEntry): Component {
  return getDefaultFileIconComponent({
    isDirectory: entry.is_dir,
    extension: entry.ext,
  });
}

export function formatBytes(bytes: number): string {
  if (bytes === 0) return isolateLeftToRight('0 B');
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  const unitIndex = Math.floor(Math.log(bytes) / Math.log(1024));
  const value = bytes / Math.pow(1024, unitIndex);
  return isolateLeftToRight(`${value.toFixed(unitIndex > 0 ? 1 : 0)} ${units[unitIndex]}`);
}

export function formatDate(timestamp: number): string {
  const userSettingsStore = useUserSettingsStore();
  const locale = i18n.global.locale.value as string;

  return formatAbsoluteDateDisplay(
    timestamp,
    userSettingsStore.userSettings.dateTime,
    locale,
  );
}

export function formatFileBrowserListModifiedDate(timestamp: number, referenceNowMs: number): string {
  const userSettingsStore = useUserSettingsStore();
  return formatRelativeDateDisplay({
    timestamp,
    referenceNowMs,
    dateTimeOptions: userSettingsStore.userSettings.dateTime,
    appLocale: i18n.global.locale.value as string,
    translate: i18n.global.t,
  });
}

export interface RelativeTimeTranslations {
  justNow: string;
  minutesAgo: (count: number) => string;
  hoursAgo: (count: number) => string;
  daysAgo: (count: number) => string;
}

export function formatRelativeTime(timestamp: number, translations: RelativeTimeTranslations): string {
  const now = Date.now();
  const diff = now - timestamp;
  const seconds = Math.floor(diff / 1000);
  const minutes = Math.floor(seconds / 60);
  const hours = Math.floor(minutes / 60);
  const days = Math.floor(hours / 24);

  if (seconds < 60) return translations.justNow;
  if (minutes < 60) return translations.minutesAgo(minutes);
  if (hours < 24) return translations.hoursAgo(hours);
  if (days < 7) return translations.daysAgo(days);

  const userSettingsStore = useUserSettingsStore();
  const locale = i18n.global.locale.value as string;

  return formatAbsoluteDateDisplay(
    timestamp,
    userSettingsStore.userSettings.dateTime,
    locale,
    false,
  );
}
