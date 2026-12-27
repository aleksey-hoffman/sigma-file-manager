// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { computed } from 'vue';
import {
  AppWindowIcon,
  FileArchiveIcon,
  FileAudioIcon,
  FileCodeIcon,
  FileIcon,
  FileImageIcon,
  FileTextIcon,
  FileTypeIcon,
  FileVideoIcon,
  FolderIcon,
} from '@lucide/vue';
import type { Component } from 'vue';
import { i18n } from '@/localization';
import { resolveSearchKind, SEARCH_KINDS, type SearchKind, type SearchKindAliases } from '@/utils/search-filters';

const kindIcons: Record<SearchKind, Component> = {
  image: FileImageIcon,
  video: FileVideoIcon,
  audio: FileAudioIcon,
  document: FileTextIcon,
  archive: FileArchiveIcon,
  code: FileCodeIcon,
  app: AppWindowIcon,
  font: FileTypeIcon,
  folder: FolderIcon,
  file: FileIcon,
};

const kindLabelKeys: Record<SearchKind, string> = {
  image: 'common.images',
  video: 'common.videos',
  audio: 'searchFilters.kinds.audio',
  document: 'dashboard.typeFilter.documents',
  archive: 'dashboard.typeFilter.archives',
  code: 'searchFilters.kinds.code',
  app: 'searchFilters.kinds.app',
  font: 'searchFilters.kinds.font',
  folder: 'common.folders',
  file: 'common.files',
};

export function getSearchKindIcon(kind: SearchKind): Component {
  return kindIcons[kind];
}

export function getSearchKindLabel(kind: SearchKind): string {
  return i18n.global.t(kindLabelKeys[kind]);
}

const kindAliases = computed<SearchKindAliases>(() => new Map(
  SEARCH_KINDS
    .map(kind => [getSearchKindLabel(kind).toLowerCase(), kind] as const)
    .filter(([label]) => resolveSearchKind(label) === null),
));

/** The names of the kinds in the language of the app, for those who type `kind:bilder`. */
export function getSearchKindAliases(): SearchKindAliases {
  return kindAliases.value;
}
