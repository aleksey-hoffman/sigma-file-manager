// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { FILE_EXTENSIONS } from '@/constants';
import type { DirEntry } from '@/types/dir-entry';
import type { NavigatorGrouping } from '@/types/user-settings';
import type { GroupedEntries } from './types';

export type { NavigatorGrouping };

export const FILE_BROWSER_SECTION_HEADER_PADDING_TOP = 8;
export const FILE_BROWSER_UNGROUPED_GRID_PADDING_TOP = 16;

export type FileBrowserSectionIcon = 'pin' | 'folder' | 'image' | 'video' | 'file' | 'none';

export type FileBrowserSectionCardHeight = 'dir' | 'file' | 'split';

export type FileBrowserKindSectionId = 'dirs' | 'images' | 'videos' | 'others';

export type FileBrowserModifiedSectionId = 'today' | 'yesterday' | 'thisWeek' | 'thisMonth' | 'older';

export type FileBrowserSectionId = 'pinned' | 'all' | FileBrowserKindSectionId | FileBrowserModifiedSectionId;

export type FileBrowserEntryRank = (entry: DirEntry) => number;

export interface FileBrowserEntrySectionOptions {
  now?: number;
  getEntryRank?: FileBrowserEntryRank;
  isPinned?: (path: string) => boolean;
}

export interface FileBrowserEntrySection {
  id: FileBrowserSectionId;
  showHeader: boolean;
  labelKey: string | null;
  icon: FileBrowserSectionIcon;
  entries: DirEntry[];
  cardHeight: FileBrowserSectionCardHeight;
  headerPaddingTop: number;
  gridLeadingPaddingTop: number;
}

const MODIFIED_SECTION_ORDER: readonly FileBrowserModifiedSectionId[] = [
  'today',
  'yesterday',
  'thisWeek',
  'thisMonth',
  'older',
];

const MODIFIED_SECTION_LABEL_KEYS: Record<FileBrowserModifiedSectionId, string> = {
  today: 'navigator.grouping.today',
  yesterday: 'navigator.grouping.yesterday',
  thisWeek: 'navigator.grouping.thisWeek',
  thisMonth: 'navigator.grouping.thisMonth',
  older: 'navigator.grouping.older',
};

const imageExtensions = new Set(FILE_EXTENSIONS.IMAGE);
const videoExtensions = new Set(FILE_EXTENSIONS.VIDEO);

export function isFileBrowserImageEntry(entry: DirEntry): boolean {
  return getFileBrowserGridEntryVariant(entry) === 'image';
}

export function isFileBrowserVideoEntry(entry: DirEntry): boolean {
  return getFileBrowserGridEntryVariant(entry) === 'video';
}

export function getFileBrowserGridEntryVariant(entry: DirEntry): 'dir' | 'image' | 'video' | 'other' {
  if (entry.is_dir) return 'dir';

  const extension = entry.ext?.toLowerCase();
  if (!extension) return 'other';
  if (imageExtensions.has(extension)) return 'image';
  if (videoExtensions.has(extension)) return 'video';
  return 'other';
}

export function groupFileBrowserEntries(entries: readonly DirEntry[]): GroupedEntries {
  const dirs: DirEntry[] = [];
  const images: DirEntry[] = [];
  const videos: DirEntry[] = [];
  const others: DirEntry[] = [];

  for (const entry of entries) {
    const variant = getFileBrowserGridEntryVariant(entry);

    switch (variant) {
      case 'dir':
        dirs.push(entry);
        break;
      case 'image':
        images.push(entry);
        break;
      case 'video':
        videos.push(entry);
        break;
      case 'other':
        others.push(entry);
        break;

      default: {
        const unhandledVariant: never = variant;
        return unhandledVariant;
      }
    }
  }

  return {
    dirs,
    images,
    videos,
    others,
  };
}

function createModifiedSectionClassifier(now: number) {
  const date = new Date(now);
  const year = date.getFullYear();
  const month = date.getMonth();
  const day = date.getDate();
  const daysSinceMonday = (date.getDay() + 6) % 7;

  // Local days can be shorter or longer than 24 hours.
  const today = new Date(year, month, day).getTime();
  const yesterday = new Date(year, month, day - 1).getTime();
  const monday = new Date(year, month, day - daysSinceMonday).getTime();
  const monthStart = new Date(year, month, 1).getTime();

  return (time: number): FileBrowserModifiedSectionId => {
    if (!Number.isFinite(time) || time <= 0) return 'older';
    if (time >= today) return 'today';
    if (time >= yesterday) return 'yesterday';
    if (time >= monday) return 'thisWeek';
    if (time >= monthStart) return 'thisMonth';
    return 'older';
  };
}

function putDirectoriesFirst(entries: readonly DirEntry[]): DirEntry[] {
  const directories: DirEntry[] = [];
  const files: DirEntry[] = [];

  for (const entry of entries) {
    if (entry.is_dir) {
      directories.push(entry);
    }
    else {
      files.push(entry);
    }
  }

  return [...directories, ...files];
}

function createGroupedSection(
  id: FileBrowserSectionId,
  labelKey: string,
  icon: FileBrowserSectionIcon,
  entries: DirEntry[],
  cardHeight: FileBrowserSectionCardHeight,
): FileBrowserEntrySection {
  return {
    id,
    showHeader: true,
    labelKey,
    icon,
    entries,
    cardHeight,
    headerPaddingTop: FILE_BROWSER_SECTION_HEADER_PADDING_TOP,
    gridLeadingPaddingTop: 0,
  };
}

function createKindSections(entries: readonly DirEntry[]): FileBrowserEntrySection[] {
  const groupedEntries = groupFileBrowserEntries(entries);
  const sections: FileBrowserEntrySection[] = [
    createGroupedSection('dirs', 'common.folders', 'folder', groupedEntries.dirs, 'dir'),
    createGroupedSection('images', 'common.images', 'image', groupedEntries.images, 'file'),
    createGroupedSection('videos', 'common.videos', 'video', groupedEntries.videos, 'file'),
    createGroupedSection('others', 'fileBrowser.otherFiles', 'file', groupedEntries.others, 'file'),
  ];

  return sections.filter(section => section.entries.length > 0);
}

function createModifiedSections(entries: readonly DirEntry[], now: number): FileBrowserEntrySection[] {
  const classify = createModifiedSectionClassifier(now);
  const entriesBySection = new Map<FileBrowserModifiedSectionId, DirEntry[]>();

  for (const entry of entries) {
    const sectionId = classify(Number(entry.modified_time));
    const sectionEntries = entriesBySection.get(sectionId) ?? [];
    sectionEntries.push(entry);
    entriesBySection.set(sectionId, sectionEntries);
  }

  return MODIFIED_SECTION_ORDER.flatMap((sectionId) => {
    const sectionEntries = entriesBySection.get(sectionId);

    if (!sectionEntries || sectionEntries.length === 0) {
      return [];
    }

    return [createGroupedSection(
      sectionId,
      MODIFIED_SECTION_LABEL_KEYS[sectionId],
      'none',
      putDirectoriesFirst(sectionEntries),
      'split',
    )];
  });
}

function createUngroupedSection(entries: readonly DirEntry[]): FileBrowserEntrySection[] {
  if (entries.length === 0) {
    return [];
  }

  return [{
    id: 'all',
    showHeader: false,
    labelKey: null,
    icon: 'none',
    entries: [...entries],
    cardHeight: 'file',
    headerPaddingTop: 0,
    gridLeadingPaddingTop: FILE_BROWSER_UNGROUPED_GRID_PADDING_TOP,
  }];
}

function createSections(
  entries: readonly DirEntry[],
  grouping: NavigatorGrouping,
  now: number,
): FileBrowserEntrySection[] {
  switch (grouping) {
    case 'none':
      return createUngroupedSection(entries);
    case 'kind':
      return createKindSections(entries);
    case 'modified':
      return createModifiedSections(entries, now);

    default: {
      const unhandledGrouping: never = grouping;
      return unhandledGrouping;
    }
  }
}

function orderSectionsByEntryRank(
  sections: FileBrowserEntrySection[],
  getEntryRank: FileBrowserEntryRank,
): FileBrowserEntrySection[] {
  const rankByEntry = new Map<DirEntry, number>();

  for (const section of sections) {
    for (const entry of section.entries) {
      rankByEntry.set(entry, getEntryRank(entry));
    }
  }

  function getRank(entry: DirEntry): number {
    return rankByEntry.get(entry) ?? 0;
  }

  return sections
    .map((section) => {
      const rankedEntries = [...section.entries].sort((entryA, entryB) => getRank(entryA) - getRank(entryB));
      return {
        section: {
          ...section,
          entries: rankedEntries,
        },
        bestRank: getRank(rankedEntries[0]),
      };
    })
    .sort((sectionA, sectionB) => sectionA.bestRank - sectionB.bestRank)
    .map(({ section }) => section);
}

export function getFileBrowserEntrySections(
  entries: readonly DirEntry[],
  grouping: NavigatorGrouping,
  options: FileBrowserEntrySectionOptions = {},
): FileBrowserEntrySection[] {
  const pinned: DirEntry[] = [];
  let remaining = entries;

  if (options.isPinned) {
    const { isPinned } = options;
    remaining = entries.filter((entry) => {
      if (!isPinned(entry.path)) return true;

      pinned.push(entry);
      return false;
    });
  }

  const sections = createSections(remaining, grouping, options.now ?? Date.now());
  const ordered = options.getEntryRank ? orderSectionsByEntryRank(sections, options.getEntryRank) : sections;

  if (pinned.length === 0) return ordered;

  // Mixed cards use a uniform height so their sort order survives grid layout.
  if (grouping === 'none' && ordered.length > 0) {
    ordered[0] = createGroupedSection('all', 'navigator.grouping.otherItems', 'none', ordered[0].entries, 'file');
  }

  ordered.unshift(createGroupedSection('pinned', 'navigator.grouping.pinned', 'pin', pinned, 'file'));
  return ordered;
}

export function getFileBrowserEntryOrder(
  entries: readonly DirEntry[],
  grouping: NavigatorGrouping,
  options: FileBrowserEntrySectionOptions = {},
): DirEntry[] {
  return getFileBrowserEntrySections(entries, grouping, options).flatMap(section => section.entries);
}
