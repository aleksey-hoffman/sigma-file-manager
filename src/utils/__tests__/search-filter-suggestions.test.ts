// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it } from 'vitest';
import type { SearchKind } from '../search-filters';
import { applySearchSuggestion, getSearchSuggestions } from '../search-filter-suggestions';

function suggest(queryWithCaret: string, aliases?: ReadonlyMap<string, SearchKind>) {
  const caret = queryWithCaret.indexOf('|');
  const query = queryWithCaret.replace('|', '');
  const suggestions = getSearchSuggestions(query, caret, aliases);

  return {
    query,
    suggestions,
    texts: suggestions?.items.map(item => item.text) ?? [],
  };
}

function acceptFirst(queryWithCaret: string): string {
  const { query, suggestions } = suggest(queryWithCaret);
  const result = applySearchSuggestion(query, suggestions!, suggestions!.items[0]);
  return `${result.query.slice(0, result.caret)}|${result.query.slice(result.caret)}`;
}

describe('getSearchSuggestions', () => {
  it('offers filter names after two letters of a word', () => {
    expect(suggest('ki|').texts).toEqual(['kind:']);
    expect(suggest('report EX|').texts).toEqual(['ext:']);
    expect(suggest('-k|').texts).toEqual(['-kind:']);
    expect(suggest('k|').texts).toEqual([]);
    expect(suggest('ki|te').texts).toEqual([]);
    expect(suggest('"ki|').texts).toEqual([]);
    expect(suggest('kite|').texts).toEqual([]);
  });

  it('offers kinds by keyword, synonym and local name', () => {
    expect(suggest('kind:|').texts).toHaveLength(10);
    expect(suggest('kind:f|').texts).toEqual(['video', 'font', 'folder', 'file']);
    expect(suggest('kind:pho|').texts).toEqual(['image']);
    expect(suggest('kind:bil|', new Map([['bilder', 'image']])).texts).toEqual(['image']);
    expect(suggest('kind:image|').texts).toEqual([]);
    expect(suggest('kind:foo|').texts).toEqual([]);
  });

  it('offers extensions until a known one is typed', () => {
    expect(suggest('ext:|').texts[0]).toBe('pdf');
    expect(suggest('ext:.do|').texts).toContain('docx');
    expect(suggest('ext:pdf|').texts).toEqual([]);
    expect(suggest('ext:pdf,|').texts).not.toContain('pdf');
  });

  it('replaces only the value at the caret', () => {
    expect(acceptFirst('report ki|')).toBe('report kind:|');
    expect(acceptFirst('report kind:im|')).toBe('report kind:image |');
    expect(acceptFirst('kind:im|,video report')).toBe('kind:image|,video report');
    expect(acceptFirst('ext:jpg,pn| report')).toBe('ext:jpg,png| report');
    expect(acceptFirst('kind: |')).toBe('kind: image |');
  });
});
