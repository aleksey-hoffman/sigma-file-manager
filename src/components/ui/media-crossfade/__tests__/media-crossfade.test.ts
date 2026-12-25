// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { mount } from '@vue/test-utils';
import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { nextTick } from 'vue';
import MediaCrossfade from '../media-crossfade.vue';

function mountCrossfade(props: Record<string, unknown> = {}) {
  return mount(MediaCrossfade, {
    props: {
      src: 'first.jpg',
      type: 'image',
      ...props,
    },
  });
}

type Wrapper = ReturnType<typeof mountCrossfade>;

function getSources(wrapper: Wrapper) {
  return wrapper.findAll('.media-crossfade__layer').map(layer => ({
    src: layer.get('img, video').attributes('src'),
    isVisible: layer.classes('media-crossfade__layer--visible'),
  }));
}

async function finishLoading(wrapper: Wrapper, src: string) {
  await wrapper.get(`[src="${src}"]`).trigger('load');
  await Promise.resolve();
  await nextTick();
}

describe('MediaCrossfade', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    HTMLImageElement.prototype.decode = vi.fn(() => Promise.resolve());
    HTMLMediaElement.prototype.play = vi.fn(() => Promise.resolve());
    HTMLMediaElement.prototype.pause = vi.fn();
    HTMLMediaElement.prototype.load = vi.fn();
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('keeps the old media visible until the new one is ready, then removes it', async () => {
    const wrapper = mountCrossfade();
    await wrapper.setProps({ src: 'second.jpg' });

    expect(getSources(wrapper)).toEqual([
      {
        src: 'first.jpg',
        isVisible: true,
      },
      {
        src: 'second.jpg',
        isVisible: false,
      },
    ]);

    await finishLoading(wrapper, 'second.jpg');
    expect(getSources(wrapper).map(layer => layer.isVisible)).toEqual([true, true]);

    vi.runAllTimers();
    await nextTick();
    expect(getSources(wrapper)).toEqual([{
      src: 'second.jpg',
      isVisible: true,
    }]);
  });

  it('drops media that never finished loading when the source changes again', async () => {
    const wrapper = mountCrossfade();
    await wrapper.setProps({ src: 'second.jpg' });
    await wrapper.setProps({ src: 'third.jpg' });
    expect(getSources(wrapper).map(layer => layer.src)).toEqual(['first.jpg', 'third.jpg']);

    await wrapper.setProps({ src: 'first.jpg' });
    expect(getSources(wrapper).map(layer => layer.src)).toEqual(['first.jpg']);
  });

  it('keeps the old media and reports the source when the new one fails', async () => {
    const wrapper = mountCrossfade();
    await wrapper.setProps({ src: 'broken.jpg' });
    await wrapper.get('[src="broken.jpg"]').trigger('error');

    expect(getSources(wrapper).map(layer => layer.src)).toEqual(['first.jpg']);
    expect(wrapper.emitted('error')).toEqual([['broken.jpg']]);
  });

  it('leaves the position of the outgoing media alone', async () => {
    const wrapper = mountCrossfade({ mediaStyle: { objectPosition: '50% 10%' } });
    await wrapper.setProps({
      src: 'second.jpg',
      mediaStyle: { objectPosition: '50% 90%' },
    });

    expect((wrapper.get('[src="first.jpg"]').element as HTMLElement).style.objectPosition).toBe('50% 10%');
    expect((wrapper.get('[src="second.jpg"]').element as HTMLElement).style.objectPosition).toBe('50% 90%');
  });
});
