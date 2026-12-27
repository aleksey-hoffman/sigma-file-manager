// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { FILE_KIND_EXTENSIONS, FILE_KINDS, type FileKind } from '@/utils/file-kinds';
import {
  getSearchKindKeywords,
  normalizeSearchExtension,
  parseSearchQuery,
  resolveSearchKind,
  SEARCH_FILTER_KEYS,
  SEARCH_KINDS,
  type SearchFilterKey,
  type SearchFilterToken,
  type SearchKind,
  type SearchKindAliases,
} from '@/utils/search-filters';

const MAX_SUGGESTIONS = 10;
const MIN_KEY_LENGTH = 2;
const COMMON_EXTENSIONS = ['pdf', 'docx', 'xlsx', 'txt', 'jpg', 'png', 'mp4', 'mp3', 'zip', 'exe'];

const kindByExtension = new Map<string, FileKind>(
  [...FILE_KINDS].reverse().flatMap(kind => FILE_KIND_EXTENSIONS[kind].map(extension => [extension, kind] as const)),
);
const KNOWN_EXTENSIONS = [...new Set([
  ...COMMON_EXTENSIONS,
  ...FILE_KINDS.flatMap(kind => FILE_KIND_EXTENSIONS[kind]),
])];

export type SearchSuggestion
  = | {
    type: 'key';
    text: string;
    key: SearchFilterKey;
  }
  | {
    type: 'kind';
    text: string;
    kind: SearchKind;
  }
  | {
    type: 'ext';
    text: string;
    kind: FileKind | null;
  };

export interface SearchSuggestions {
  /** `key` while a filter name is typed, `value` after its colon. */
  mode: 'key' | 'value';
  /** Whether the typed text needs one of the suggestions to become a filter. */
  isUnfinished: boolean;
  start: number;
  end: number;
  items: SearchSuggestion[];
}

function getKindSuggestions(typed: string, aliases: SearchKindAliases): SearchSuggestion[] {
  if (typed && resolveSearchKind(typed, aliases)) return [];

  const kindsByLocalName = new Set(
    [...aliases]
      .filter(([name]) => name.split(' ').some(word => word.startsWith(typed)))
      .map(([, kind]) => kind),
  );

  return SEARCH_KINDS
    .filter(kind => kindsByLocalName.has(kind) || getSearchKindKeywords(kind).some(word => word.startsWith(typed)))
    .map(kind => ({
      type: 'kind',
      text: kind,
      kind,
    }));
}

function getExtensionSuggestions(typed: string): SearchSuggestion[] {
  const isEmpty = /^\*?\.*$/.test(typed);
  const prefix = normalizeSearchExtension(typed);
  let extensions: string[] = [];

  if (isEmpty) {
    extensions = COMMON_EXTENSIONS;
  }
  else if (prefix && !kindByExtension.has(prefix)) {
    extensions = KNOWN_EXTENSIONS.filter(extension => extension.startsWith(prefix));
  }

  return extensions.map(extension => ({
    type: 'ext',
    text: extension,
    kind: kindByExtension.get(extension) ?? null,
  }));
}

function getValueSuggestions(
  query: string,
  caret: number,
  filter: SearchFilterToken,
  aliases: SearchKindAliases,
): SearchSuggestions {
  const current = filter.values.find(value => caret >= value.start && caret <= value.end);
  const typed = current ? current.raw.toLowerCase() : '';
  const usedValues = new Set(filter.values.filter(value => value !== current).map(({ value }) => value));
  const suggestions = filter.key === 'kind' ? getKindSuggestions(typed, aliases) : getExtensionSuggestions(typed);

  return {
    mode: 'value',
    isUnfinished: !current || current.value === null,
    start: current?.start ?? caret,
    end: current?.end ?? caret,
    items: suggestions.filter(suggestion => !usedValues.has(suggestion.text)).slice(0, MAX_SUGGESTIONS),
  };
}

function getKeySuggestions(query: string, caret: number): SearchSuggestions | null {
  const beforeCaret = query.slice(0, caret);
  const isAtWordEnd = /^(?:\s|$)/.test(query.slice(caret));
  const isInsideQuotes = /(?:^|\s)"[^"]*$/.test(beforeCaret);
  const match = beforeCaret.match(/(?:^|\s)(-?)([a-z]+)$/i);

  if (!match || !isAtWordEnd || isInsideQuotes) return null;

  const [, minus, typedKey] = match;

  if (typedKey.length + minus.length < MIN_KEY_LENGTH) return null;

  return {
    mode: 'key',
    isUnfinished: false,
    start: caret - typedKey.length - minus.length,
    end: caret,
    items: SEARCH_FILTER_KEYS
      .filter(key => key.startsWith(typedKey.toLowerCase()))
      .map(key => ({
        type: 'key',
        text: `${minus}${key}:`,
        key,
      })),
  };
}

/** What can be typed at the caret: the name of a filter or one of its values. */
export function getSearchSuggestions(
  query: string,
  caret: number,
  aliases: SearchKindAliases = new Map(),
): SearchSuggestions | null {
  const { filters } = parseSearchQuery(query, aliases);
  const filter = filters.find((candidate) => {
    const isEmptyWithSpaces = candidate.values.length === 0 && !query.slice(candidate.end, caret).trim();
    return caret >= candidate.valuesStart && (caret <= candidate.end || isEmptyWithSpaces);
  });

  if (filter && !query.slice(filter.valuesStart, caret).startsWith('*')) {
    const suggestions = getValueSuggestions(query, caret, filter, aliases);
    return suggestions.items.length > 0 ? suggestions : null;
  }

  const suggestions = filter ? null : getKeySuggestions(query, caret);
  return suggestions && suggestions.items.length > 0 ? suggestions : null;
}

export function applySearchSuggestion(
  query: string,
  suggestions: SearchSuggestions,
  suggestion: SearchSuggestion,
): {
  query: string;
  caret: number;
} {
  const rest = query.slice(suggestions.end);
  const needsSpace = suggestion.type !== 'key' && rest === '';
  const inserted = `${suggestion.text}${needsSpace ? ' ' : ''}`;

  return {
    query: `${query.slice(0, suggestions.start)}${inserted}${rest}`,
    caret: suggestions.start + inserted.length,
  };
}
