// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { mount } from '@vue/test-utils';
import { createPinia, setActivePinia } from 'pinia';
import {
  afterEach,
  beforeEach,
  describe,
  expect,
  it,
  vi,
} from 'vitest';
import {
  defineComponent,
  h,
  nextTick,
  ref,
} from 'vue';
import { i18n } from '@/localization';
import { useDismissalLayerStore } from '@/stores/runtime/dismissal-layer';
import SearchQueryInput from '../components/search-query-input.vue';

const parentKeydown = vi.fn();
const query = ref('');

const Host = defineComponent(() => () => h(SearchQueryInput, {
  'query': query.value,
  'placeholder': 'Search',
  'onUpdate:query': (value: string) => {
    query.value = value;
  },
  'onKeydown': parentKeydown,
}));

describe('search query input', () => {
  let wrapper: ReturnType<typeof mount>;

  async function type(text: string) {
    const input = wrapper.get('input');
    await input.setValue(text);
    input.element.setSelectionRange(text.length, text.length);
    await input.trigger('keyup');
  }

  async function press(key: string, options: KeyboardEventInit = {}): Promise<KeyboardEvent> {
    const event = new KeyboardEvent('keydown', {
      key,
      bubbles: true,
      cancelable: true,
      ...options,
    });
    wrapper.get('input').element.dispatchEvent(event);
    await nextTick();
    await nextTick();
    return event;
  }

  function getOptions() {
    return wrapper.findAll('[role="option"]').map(option => option.get('bdi').text());
  }

  beforeEach(async () => {
    setActivePinia(createPinia());
    Element.prototype.scrollIntoView = vi.fn();
    query.value = '';
    parentKeydown.mockReset();
    wrapper = mount(Host, {
      attachTo: document.body,
      global: { plugins: [i18n] },
    });
    wrapper.get('input').element.focus();
    await nextTick();
  });

  afterEach(() => wrapper.unmount());

  it('takes only Tab while a filter name is suggested, so results can still be picked', async () => {
    await type('ki');
    expect(getOptions()).toEqual(['kind:']);

    await press('Enter');
    await press('ArrowDown');
    expect(parentKeydown).toHaveBeenCalledTimes(2);
    expect(query.value).toBe('ki');

    expect((await press('Tab')).defaultPrevented).toBe(true);
    expect(query.value).toBe('kind:');
    expect(getOptions()).toHaveLength(10);
  });

  it('picks a value with the arrows and Enter', async () => {
    await type('report kind:a');
    expect(getOptions()).toEqual(['kind:audio', 'kind:archive', 'kind:app']);

    await press('ArrowDown');
    await press('ArrowDown');
    expect(wrapper.get('input').attributes('aria-activedescendant'))
      .toBe(wrapper.findAll('[role="option"]')[1].attributes('id'));

    await press('Enter');
    expect(query.value).toBe('report kind:archive ');
    expect(getOptions()).toEqual([]);
    expect(parentKeydown).not.toHaveBeenCalled();
  });

  it('goes on to the results below the last suggestion', async () => {
    await type('ext:psd1');
    expect(getOptions()).toEqual([]);

    await type('ext:fla');
    expect(getOptions()).toEqual(['ext:flac']);
    parentKeydown.mockImplementation((event: KeyboardEvent) => event.preventDefault());
    await press('ArrowDown');
    expect(parentKeydown).not.toHaveBeenCalled();
    await press('ArrowDown');
    expect(parentKeydown).toHaveBeenCalledOnce();
    expect(getOptions()).toEqual([]);
  });

  it('leaves Enter to the results when the typed extension can be used as it is', async () => {
    await type('ext:fla');
    await press('Enter');
    expect(parentKeydown).toHaveBeenCalledOnce();
    expect(query.value).toBe('ext:fla');
  });

  it('closes the suggestions on Escape before anything else', async () => {
    await type('kind:');
    const dismissalLayerStore = useDismissalLayerStore();
    expect(dismissalLayerStore.dismissTopLayer()).toBe(true);
    await nextTick();
    expect(getOptions()).toEqual([]);
    expect(dismissalLayerStore.hasLayers).toBe(false);
    expect((await press('Tab')).defaultPrevented).toBe(false);
  });

  it('marks the filters in the text', async () => {
    await type('report kind:image kind:foo');
    expect(wrapper.get('.search-query-input__part--ready').text()).toBe('kind:image');
    expect(wrapper.get('.search-query-input__part--unknown').text()).toBe('kind:foo');
  });

  it('keeps the marks under the text while an input method is composing', async () => {
    await type('kind:image');
    const input = wrapper.get('input');
    await input.trigger('compositionstart');
    input.element.value = '写真 kind:image';
    input.element.dispatchEvent(new InputEvent('input', { isComposing: true }));
    await nextTick();
    expect(query.value).toBe('kind:image');
    expect(wrapper.get('.search-query-input__highlight').text()).toBe('写真 kind:image');

    await input.trigger('compositionend');
    expect(query.value).toBe('写真 kind:image');
    expect(wrapper.get('.search-query-input__highlight').text()).toBe('写真 kind:image');
  });
});
