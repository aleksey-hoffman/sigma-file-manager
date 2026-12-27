// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import {
  createSearchFilterMatcher,
  getHiddenSearchFilterType,
  getSearchFilterIssue,
  getSearchFilterRules,
  getSearchKindState,
  getSearchQueryParts,
  parseSearchQuery,
  quoteSearchFilter,
  removeSearchFilterValue,
  toggleSearchKind,
  unquoteSearchText,
  type SearchKind,
} from '../search-filters';

function summarize(query: string) {
  const { text, filters } = parseSearchQuery(query);
  return [
    text,
    ...filters.map(filter => `${filter.isNegated ? '-' : ''}${filter.key}:${filter.values.map(({ value }) => value).join(',')}`),
  ];
}

function matches(query: string, name: string, isDirectory = false): boolean {
  const rules = getSearchFilterRules(parseSearchQuery(query).filters);
  return createSearchFilterMatcher(rules)({
    name,
    is_file: !isDirectory,
    is_dir: isDirectory,
  });
}

describe('parseSearchQuery', () => {
  it.each([
    ['ext:pdf', ['', 'ext:pdf']],
    ['report ext:pdf', ['report', 'ext:pdf']],
    ['ext:pdf annual report', ['annual report', 'ext:pdf']],
    ['annual ext:pdf report', ['annual report', 'ext:pdf']],
    ['EXT:PDF Kind:Image', ['', 'ext:pdf', 'kind:image']],
    ['ext:jpg,png', ['', 'ext:jpg,png']],
    ['ext:jpg, png report', ['report', 'ext:jpg,png']],
    ['ext:jpg;png', ['', 'ext:jpg,png']],
    ['ext: pdf report', ['report', 'ext:pdf']],
    ['ext:.pdf', ['', 'ext:pdf']],
    ['ext:*.pdf', ['', 'ext:pdf']],
    ['extension:tar.gz', ['', 'ext:tar.gz']],
    ['report *.PDF', ['report', 'ext:pdf']],
    ['-*.tmp report', ['report', '-ext:tmp']],
    ['*.tar.gz', ['', 'ext:tar.gz']],
    ['-ext:tmp -kind:folder', ['', '-ext:tmp', '-kind:folder']],
    ['kind:photos,"music"', ['', 'kind:image,audio']],
    ['kind: ext:pdf', ['', 'kind:', 'ext:pdf']],
  ])('reads the filters of %s', (query, expected) => {
    expect(summarize(query)).toEqual(expected);
  });

  it.each([
    'C:\\Users\\me',
    'C:\\kind:image',
    'foo:bar',
    'mykind:image',
    'kind of blue',
    'text: hello',
    '"kind:of"',
    'say "ext:pdf now" loudly',
    '"kind:image',
    '- report',
    '*report*',
    '*.',
  ])('keeps %s as text', (query) => {
    expect(summarize(query)).toEqual([query]);
  });

  it('removes only the quotes around words', () => {
    expect(unquoteSearchText('"kind:of" 7" "blue note"')).toBe('kind:of 7" blue note');
    expect(unquoteSearchText('"kind:o')).toBe('kind:o');
  });

  it('understands the names of kinds in the language of the app', () => {
    const aliases = new Map<string, SearchKind>([['bilder', 'image']]);
    expect(parseSearchQuery('kind:Bilder', aliases).filters[0].values[0].value).toBe('image');
  });
});

describe('getSearchFilterRules', () => {
  it('treats values of one property as alternatives and combines the properties', () => {
    expect(getSearchFilterRules(parseSearchQuery('ext:jpg kind:folder ext:png,foo kind:file -ext:tmp').filters)).toEqual([
      {
        extensions: ['jpg', 'png', 'foo'],
        files: false,
        directories: false,
        negated: false,
      },
      {
        extensions: [],
        files: true,
        directories: true,
        negated: false,
      },
      {
        extensions: ['tmp'],
        files: false,
        directories: false,
        negated: true,
      },
    ]);
  });

  it('leaves out what is unfinished or unknown', () => {
    expect(getSearchFilterRules(parseSearchQuery('kind: ext: kind:foo ext:a/b').filters)).toEqual([]);
    expect(getSearchFilterRules(parseSearchQuery('kind:foo,folder').filters)).toHaveLength(1);
  });

  // The same cases as in the tests of `EntryFilter` in the backend.
  it.each([
    ['ext:pdf', 'Report.PDF', true],
    ['ext:tar.gz', 'backup.2026.tar.gz', true],
    ['ext:pdf', '.pdf', true],
    ['ext:tar.gz', 'data.gz', false],
    ['ext:pdf', 'reportpdf', false],
    ['ext:pdf', 'report.pdf.txt', false],
    ['ext:pdf', 'report.', false],
    ['-ext:tmp', 'a.tmp', false],
    ['-ext:tmp', 'a.txt', true],
    ['kind:image -ext:png', 'a.png', false],
    ['kind:image -ext:png', 'a.jpg', true],
    ['kind:folder', 'a.txt', false],
    ['kind:file', 'a.txt', true],
  ])('%s and the file %s', (query, name, expected) => {
    expect(matches(query, name)).toBe(expected);
  });

  it('keeps folders apart from files', () => {
    expect(matches('ext:pdf', 'report.pdf', true)).toBe(false);
    expect(matches('-ext:tmp', 'cache', true)).toBe(true);
    expect(matches('kind:folder,image', 'photos', true)).toBe(true);
    expect(matches('kind:app', 'Safari.app', true)).toBe(true);
    expect(matches('-kind:folder', 'photos', true)).toBe(false);
  });

  it('tells which option hides everything the filters ask for', () => {
    function getHiddenType(query: string, files: boolean, directories: boolean) {
      return getHiddenSearchFilterType(getSearchFilterRules(parseSearchQuery(query).filters), {
        files,
        directories,
      });
    }

    expect(getHiddenType('kind:folder', true, false)).toBe('directories');
    expect(getHiddenType('ext:pdf', false, true)).toBe('files');
    expect(getHiddenType('kind:folder,image', true, false)).toBeNull();
    expect(getHiddenType('-kind:folder', true, false)).toBeNull();
  });
});

describe('getSearchFilterIssue', () => {
  it.each([
    ['kind:', 'unfinished'],
    ['kind:im', 'unfinished'],
    ['ext:', 'unfinished'],
    ['ext:.', 'unfinished'],
    ['kind:foo', 'unknown'],
    ['kind:image,foo', 'unknown'],
    ['ext:a*b', 'unknown'],
    ['kind:image ext:pdf', undefined],
  ])('%s is %s', (query, state) => {
    expect(getSearchFilterIssue(parseSearchQuery(query).filters)?.state).toBe(state);
  });

  it('can turn a filter into text', () => {
    const query = 'miles kind:of blue';
    const { filters } = parseSearchQuery(query);
    expect(quoteSearchFilter(query, filters[0])).toBe('miles "kind:of" blue');
  });
});

describe('changing filters in the query', () => {
  it.each([
    ['', 'image', 'kind:image'],
    ['report', 'image', 'report kind:image'],
    ['report kind:image', 'image', 'report'],
    ['kind:image report', 'folder', 'kind:image,folder report'],
    ['kind:photos,folder report', 'image', 'kind:folder report'],
    ['kind:image a kind:image,video b', 'image', 'a kind:video b'],
    ['-kind:folder report', 'folder', 'report'],
    ['report kind:', 'video', 'report kind:video'],
    ['report kind:foo', 'video', 'report kind:video'],
  ] as const)('toggling in "%s" the kind %s gives "%s"', (query, kind, expected) => {
    expect(toggleSearchKind(query, kind)).toBe(expected);
  });

  it('removes one extension and keeps the rest', () => {
    expect(removeSearchFilterValue('a ext:jpg,png -ext:png', {
      key: 'ext',
      value: 'png',
      isNegated: false,
    })).toBe('a ext:jpg -ext:png');
  });

  it('tells whether a kind is asked for or left out', () => {
    const { filters } = parseSearchQuery('kind:image -kind:folders');
    expect(getSearchKindState(filters, 'image')).toBe('included');
    expect(getSearchKindState(filters, 'folder')).toBe('excluded');
    expect(getSearchKindState(filters, 'video')).toBe('none');
  });
});

it('cuts the query into parts without losing a character', () => {
  const query = '  a  kind:image  b ext: kind:foo ';
  const parts = getSearchQueryParts(query, parseSearchQuery(query).filters);

  expect(parts.map(part => part.text).join('')).toBe(query);
  expect(parts.filter(part => part.state !== 'text')).toEqual([
    {
      text: 'kind:image',
      state: 'ready',
    },
    {
      text: 'ext:',
      state: 'unfinished',
    },
    {
      text: 'kind:foo',
      state: 'unknown',
    },
  ]);
});
