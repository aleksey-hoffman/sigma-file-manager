// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';
import { i18n } from '@/localization';
import SearchFilterChips from '../search-filter-chips.vue';
import SearchFilterHint from '../search-filter-hint.vue';

function mountWithQuery(component: typeof SearchFilterChips | typeof SearchFilterHint, query: string) {
  return mount(component, {
    props: { query },
    global: { plugins: [i18n] },
  });
}

describe('search filter chips', () => {
  it('follow the text and change it', async () => {
    const wrapper = mountWithQuery(SearchFilterChips, 'report kind:photos -kind:folder ext:pdf');
    const imageChip = wrapper.get('[data-kind="image"]');

    expect(imageChip.attributes('aria-pressed')).toBe('true');
    expect(wrapper.get('[data-kind="folder"]').text()).toBe('Not Folders');
    expect(wrapper.get('[data-kind="video"]').attributes('aria-pressed')).toBe('false');

    await wrapper.get('[data-kind="video"]').trigger('click');
    await wrapper.get('[aria-label="Remove filter: .pdf"]').trigger('click');
    expect(wrapper.emitted('update:query')).toEqual([
      ['report kind:photos,video -kind:folder ext:pdf'],
      ['report kind:photos -kind:folder'],
    ]);
  });
});

describe('search filter hint', () => {
  it('explains an unknown kind and offers a text search', async () => {
    const wrapper = mountWithQuery(SearchFilterHint, 'kind:of blue');

    expect(wrapper.text()).toContain('"of" is not a known kind');
    await wrapper.get('button').trigger('click');
    expect(wrapper.emitted('update:query')).toEqual([['"kind:of" blue']]);
  });

  it('is empty while the filters make sense', () => {
    expect(mountWithQuery(SearchFilterHint, 'kind:image foo:bar').text()).toBe('');
    expect(mountWithQuery(SearchFilterHint, 'ext:').text()).toContain('ext:pdf');
  });
});
