// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { FILE_KIND_EXTENSIONS, FILE_KINDS, type FileKind } from '@/utils/file-kinds';

export const SEARCH_FILTER_KEYS = ['kind', 'ext'] as const;

export type SearchFilterKey = typeof SEARCH_FILTER_KEYS[number];

export const SEARCH_KINDS = [...FILE_KINDS, 'folder', 'file'] as const;

export type SearchKind = FileKind | 'folder' | 'file';

/** Other words for a kind, such as its name in the language of the app. */
export type SearchKindAliases = ReadonlyMap<string, SearchKind>;

export interface SearchFilterValue {
  raw: string;
  start: number;
  end: number;
  /** An extension without the dot or a kind; `null` when the text is neither. */
  value: string | null;
}

export interface SearchFilterToken {
  key: SearchFilterKey;
  isNegated: boolean;
  start: number;
  end: number;
  valuesStart: number;
  values: SearchFilterValue[];
}

export interface ParsedSearchQuery {
  /** What is left for the name search. Quotes stay in it. */
  text: string;
  filters: SearchFilterToken[];
}

/** Accepts files with one of the extensions, and every file or folder when these are set. */
export interface SearchFilterRule {
  extensions: string[];
  files: boolean;
  directories: boolean;
  negated: boolean;
}

export interface SearchFilterEntry {
  name: string;
  is_file: boolean;
  is_dir: boolean;
}

const KIND_ALIASES: Record<SearchKind, readonly string[]> = {
  image: ['images', 'img', 'photo', 'photos', 'picture', 'pictures', 'pic', 'pics'],
  video: ['videos', 'movie', 'movies', 'film', 'films'],
  audio: ['music', 'song', 'songs', 'sound', 'sounds'],
  document: ['documents', 'doc', 'docs'],
  archive: ['archives', 'compressed'],
  code: ['source', 'script', 'scripts'],
  app: ['apps', 'application', 'applications', 'executable', 'executables', 'program', 'programs'],
  font: ['fonts'],
  folder: ['folders', 'directory', 'directories', 'dir', 'dirs'],
  file: ['files'],
};

const KIND_BY_KEYWORD = new Map<string, SearchKind>(
  SEARCH_KINDS.flatMap(kind => [kind, ...KIND_ALIASES[kind]].map(keyword => [keyword, kind] as const)),
);

const NO_ALIASES: SearchKindAliases = new Map();
const FILTER_START_PATTERN = /^(-?)(kind|ext|extension):/i;
const WILDCARD_EXTENSION_PATTERN = /^-?\*(?:\.[\p{L}\p{N}_-]+)+$/u;
const UNUSABLE_EXTENSION_PATTERN = /[\\/:*?"<>|\s]/;

export function getSearchKindKeywords(kind: SearchKind): readonly string[] {
  return [kind, ...KIND_ALIASES[kind]];
}

export function normalizeSearchExtension(raw: string): string | null {
  const extension = raw.trim().toLowerCase().replace(/^\*?\.*/, '').replace(/\.+$/, '');
  return extension && !UNUSABLE_EXTENSION_PATTERN.test(extension) ? extension : null;
}

export function resolveSearchKind(raw: string, aliases: SearchKindAliases = NO_ALIASES): SearchKind | null {
  const keyword = raw.trim().toLowerCase();
  return KIND_BY_KEYWORD.get(keyword) ?? aliases.get(keyword) ?? null;
}

function skipSpaces(query: string, position: number): number {
  let end = position;
  while (end < query.length && /\s/.test(query[end])) end += 1;
  return end;
}

function readFilterValues(
  query: string,
  valuesStart: number,
  resolve: (raw: string) => string | null,
): SearchFilterValue[] {
  const values: SearchFilterValue[] = [];
  let position = valuesStart;

  while (true) {
    const start = skipSpaces(query, position);

    // In `ext: kind:image` the first filter is still empty.
    if (start > position && FILTER_START_PATTERN.test(query.slice(start))) break;

    const [text] = query.slice(start).match(/^(?:"[^"]*"?|[^\s,;]+)/) ?? [''];
    const raw = text.replace(/^"([^"]*)"?$/, '$1');
    const end = start + text.length;

    if (text) {
      values.push({
        raw,
        start,
        end,
        value: resolve(raw),
      });
    }

    if (!/[,;]/.test(query[end] ?? '')) break;
    position = end + 1;
  }

  return values;
}

function readFilter(query: string, start: number, aliases: SearchKindAliases): SearchFilterToken | null {
  const rest = query.slice(start);
  const [word] = rest.match(/^\S+/) ?? [''];

  if (WILDCARD_EXTENSION_PATTERN.test(word)) {
    const isNegated = word.startsWith('-');
    const valuesStart = start + Number(isNegated);
    const end = start + word.length;
    const raw = query.slice(valuesStart, end);

    return {
      key: 'ext',
      isNegated,
      start,
      end,
      valuesStart,
      values: [{
        raw,
        start: valuesStart,
        end,
        value: normalizeSearchExtension(raw),
      }],
    };
  }

  const match = rest.match(FILTER_START_PATTERN);

  if (!match) return null;

  const key: SearchFilterKey = match[2].toLowerCase() === 'kind' ? 'kind' : 'ext';
  const valuesStart = start + match[0].length;
  const values = readFilterValues(
    query,
    valuesStart,
    key === 'kind' ? raw => resolveSearchKind(raw, aliases) : normalizeSearchExtension,
  );
  let end = values.at(-1)?.end ?? valuesStart;

  while (/[,;]/.test(query[end] ?? '')) end += 1;

  return {
    key,
    isNegated: match[1] === '-',
    start,
    end,
    valuesStart,
    values,
  };
}

function getWordEnd(query: string, start: number): number {
  if (query[start] === '"') {
    const closingQuote = query.indexOf('"', start + 1);
    return closingQuote === -1 ? query.length : closingQuote + 1;
  }

  const space = query.slice(start).search(/\s/);
  return space === -1 ? query.length : start + space;
}

/**
 * Reads the filters that start a word: `ext:pdf`, `kind:image,video`, `-ext:tmp` and `*.pdf`.
 * Everything else, including text in quotes and names such as `C:\` or `foo:bar`, is the text.
 */
export function parseSearchQuery(query: string, aliases: SearchKindAliases = NO_ALIASES): ParsedSearchQuery {
  const filters: SearchFilterToken[] = [];
  let position = skipSpaces(query, 0);

  while (position < query.length) {
    const filter = query[position] === '"' ? null : readFilter(query, position, aliases);

    if (filter) {
      filters.push(filter);
      position = skipSpaces(query, filter.end);
    }
    else {
      position = skipSpaces(query, getWordEnd(query, position));
    }
  }

  return {
    text: removeRanges(query, filters),
    filters,
  };
}

function removeRanges(query: string, ranges: ReadonlyArray<{
  start: number;
  end: number;
}>): string {
  const parts: string[] = [];
  let position = 0;

  for (const { start, end } of ranges) {
    parts.push(query.slice(position, start));
    position = end;
  }

  parts.push(query.slice(position));
  return parts.map(part => part.trim()).filter(Boolean).join(' ');
}

/** The text without the quotes that keep a word such as `"kind:of"` from being a filter. */
export function unquoteSearchText(text: string): string {
  return text.replace(/(^|\s)"([^"]+)"(?=\s|$)/g, '$1$2').replace(/(^|\s)"([^"]+)$/, '$1$2');
}

function getUsableValues(filters: readonly SearchFilterToken[], key: SearchFilterKey, isNegated: boolean): string[] {
  const values = filters
    .filter(filter => filter.key === key && filter.isNegated === isNegated)
    .flatMap(filter => filter.values)
    .flatMap(({ value }) => value ?? []);

  return [...new Set(values)];
}

/**
 * Values of one property are alternatives, `ext:jpg ext:png` is `ext:jpg,png`. The rules are
 * combined: an entry has to pass all of them. Values that make no sense are left out.
 */
export function getSearchFilterRules(filters: readonly SearchFilterToken[]): SearchFilterRule[] {
  const rules: SearchFilterRule[] = [];

  for (const negated of [false, true]) {
    const extensions = getUsableValues(filters, 'ext', negated);
    const kinds = getUsableValues(filters, 'kind', negated) as SearchKind[];

    if (extensions.length > 0) {
      rules.push({
        extensions,
        files: false,
        directories: false,
        negated,
      });
    }

    if (kinds.length > 0) {
      rules.push({
        extensions: [...new Set(kinds.flatMap(kind => (
          kind === 'folder' || kind === 'file' ? [] : FILE_KIND_EXTENSIONS[kind]
        )))],
        files: kinds.includes('file'),
        directories: kinds.includes('folder'),
        negated,
      });
    }
  }

  return rules;
}

function createRuleMatcher(rule: SearchFilterRule): (entry: SearchFilterEntry) => boolean {
  const extensions = new Set(rule.extensions);
  const maxExtensionParts = Math.max(0, ...rule.extensions.map(extension => extension.split('.').length));

  function hasExtension(name: string): boolean {
    let dot = name.length;

    for (let part = 0; part < maxExtensionParts && dot > 0; part += 1) {
      dot = name.lastIndexOf('.', dot - 1);
      if (dot === -1) return false;
      if (extensions.has(name.slice(dot + 1))) return true;
    }

    return false;
  }

  return (entry) => {
    const name = entry.name.toLowerCase();
    const isMatch = entry.is_dir
      ? rule.directories || (name.endsWith('.app') && hasExtension(name))
      : entry.is_file && (rule.files || hasExtension(name));

    return isMatch !== rule.negated;
  };
}

/** The same decision as `EntryFilter` in the global search of the backend. */
export function createSearchFilterMatcher(rules: readonly SearchFilterRule[]): (entry: SearchFilterEntry) => boolean {
  const matchers = rules.map(createRuleMatcher);
  return entry => matchers.every(matches => matches(entry));
}

/** The turned off type of entry without which the filters cannot find anything. */
export function getHiddenSearchFilterType(
  rules: readonly SearchFilterRule[],
  shown: {
    files: boolean;
    directories: boolean;
  },
): 'files' | 'directories' | null {
  const wanted = rules.filter(rule => !rule.negated);
  const canFindFiles = wanted.every(rule => rule.files || rule.extensions.length > 0);
  const canFindDirectories = wanted.every(rule => rule.directories);

  if (wanted.length === 0 || (canFindFiles && shown.files) || (canFindDirectories && shown.directories)) return null;
  if (canFindDirectories) return 'directories';
  return canFindFiles ? 'files' : null;
}

export type SearchFilterState = 'ready' | 'unfinished' | 'unknown';

function isBeginningOfKind(raw: string, aliases: SearchKindAliases): boolean {
  const typed = raw.trim().toLowerCase();
  return [...KIND_BY_KEYWORD.keys(), ...aliases.keys()].some(keyword => keyword.startsWith(typed));
}

function getValueState(
  filter: SearchFilterToken,
  value: SearchFilterValue,
  aliases: SearchKindAliases,
): SearchFilterState {
  if (value.value !== null) return 'ready';

  const isUnfinished = filter.key === 'kind'
    ? isBeginningOfKind(value.raw, aliases)
    : /^\*?\.*$/.test(value.raw);

  return isUnfinished ? 'unfinished' : 'unknown';
}

export interface SearchFilterIssue {
  filter: SearchFilterToken;
  state: Exclude<SearchFilterState, 'ready'>;
  raw: string;
}

/** The first thing in the filters that cannot be used as it is typed. */
export function getSearchFilterIssue(
  filters: readonly SearchFilterToken[],
  aliases: SearchKindAliases = NO_ALIASES,
): SearchFilterIssue | null {
  for (const filter of filters) {
    if (filter.values.length === 0) {
      return {
        filter,
        state: 'unfinished',
        raw: '',
      };
    }

    for (const value of filter.values) {
      const state = getValueState(filter, value, aliases);

      if (state !== 'ready') {
        return {
          filter,
          state,
          raw: value.raw,
        };
      }
    }
  }

  return null;
}

function replaceRange(query: string, start: number, end: number, replacement: string): string {
  return [query.slice(0, start).trim(), replacement, query.slice(end).trim()].filter(Boolean).join(' ');
}

function formatFilter(filter: SearchFilterToken, values: readonly string[]): string {
  return `${filter.isNegated ? '-' : ''}${filter.key}:${values.join(',')}`;
}

function getValueText(value: SearchFilterValue): string {
  return /[\s,;]/.test(value.raw) ? `"${value.raw}"` : value.raw;
}

/** Removes a kind or an extension from every filter that has it. */
export function removeSearchFilterValue(
  query: string,
  target: {
    key: SearchFilterKey;
    value: string;
    isNegated: boolean;
  },
  aliases: SearchKindAliases = NO_ALIASES,
): string {
  let result = query;

  for (const filter of parseSearchQuery(query, aliases).filters.reverse()) {
    if (filter.key !== target.key || filter.isNegated !== target.isNegated) continue;

    const remaining = filter.values.filter(({ value }) => value !== target.value);

    if (remaining.length < filter.values.length) {
      result = replaceRange(
        result,
        filter.start,
        filter.end,
        remaining.length > 0 ? formatFilter(filter, remaining.map(getValueText)) : '',
      );
    }
  }

  return result;
}

/** Whether the query asks for a kind, leaves it out, or does not mention it. */
export function getSearchKindState(
  filters: readonly SearchFilterToken[],
  kind: SearchKind,
): 'included' | 'excluded' | 'none' {
  if (getUsableValues(filters, 'kind', false).includes(kind)) return 'included';
  return getUsableValues(filters, 'kind', true).includes(kind) ? 'excluded' : 'none';
}

export function toggleSearchKind(query: string, kind: SearchKind, aliases: SearchKindAliases = NO_ALIASES): string {
  const { filters } = parseSearchQuery(query, aliases);
  const state = getSearchKindState(filters, kind);

  if (state !== 'none') {
    return removeSearchFilterValue(query, {
      key: 'kind',
      value: kind,
      isNegated: state === 'excluded',
    }, aliases);
  }

  const kindFilter = filters.filter(filter => filter.key === 'kind' && !filter.isNegated).at(-1);

  if (!kindFilter) {
    return replaceRange(query, query.length, query.length, `kind:${kind}`);
  }

  const usableValues = kindFilter.values.filter(({ value }) => value !== null).map(getValueText);
  return replaceRange(query, kindFilter.start, kindFilter.end, formatFilter(kindFilter, [...usableValues, kind]));
}

/** Puts a filter in quotes, so its text is searched for in names. */
export function quoteSearchFilter(query: string, filter: SearchFilterToken): string {
  const text = query.slice(filter.start, filter.end).replaceAll('"', '');
  return replaceRange(query, filter.start, filter.end, `"${text}"`);
}

export interface SearchQueryPart {
  text: string;
  state: SearchFilterState | 'text';
}

/** The whole query cut into plain text and filters, for highlighting. */
export function getSearchQueryParts(
  query: string,
  filters: readonly SearchFilterToken[],
  aliases: SearchKindAliases = NO_ALIASES,
): SearchQueryPart[] {
  const parts: SearchQueryPart[] = [];
  let position = 0;

  for (const filter of filters) {
    parts.push(
      {
        text: query.slice(position, filter.start),
        state: 'text',
      },
      {
        text: query.slice(filter.start, filter.end),
        state: getSearchFilterIssue([filter], aliases)?.state ?? 'ready',
      },
    );
    position = filter.end;
  }

  parts.push({
    text: query.slice(position),
    state: 'text',
  });
  return parts.filter(part => part.text);
}
