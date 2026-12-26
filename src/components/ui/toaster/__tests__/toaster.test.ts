// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { flushPromises, mount } from '@vue/test-utils';
import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { defineComponent, nextTick } from 'vue';
import { Dialog, DialogContent, DialogTitle } from '@/components/ui/dialog';
import { i18n } from '@/localization';
import { toast, Toaster, ToastStatic } from '..';

vi.mock('@/stores/storage/user-settings', () => ({
  useUserSettingsStore: () => ({
    userSettings: {
      language: {
        locale: 'en',
        isRtl: false,
      },
    },
  }),
}));

const TestPage = defineComponent({
  components: {
    TestDialog: Dialog,
    DialogContent,
    DialogTitle,
    Toaster,
  },
  emits: ['update:open'],
  template: `
    <Toaster />
    <TestDialog :open="true" @update:open="$emit('update:open', $event)">
      <DialogContent><DialogTitle>Dialog</DialogTitle></DialogContent>
    </TestDialog>
  `,
});

async function pressOn(element: Element) {
  element.dispatchEvent(new MouseEvent('pointerdown', { bubbles: true }));
  await flushPromises();
}

describe('Toaster over a modal dialog', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    HTMLElement.prototype.setPointerCapture = vi.fn();
  });

  afterEach(() => {
    toast.dismiss();
    vi.useRealTimers();
    document.body.innerHTML = '';
  });

  it('keeps the dialog open when a toast is pressed, and closes it on a press outside', async () => {
    const wrapper = mount(TestPage, {
      attachTo: document.body,
      global: { plugins: [i18n] },
    });
    toast.custom(ToastStatic, {
      componentProps: {
        data: {
          title: 'Moved',
          actionText: 'Undo',
        },
      },
    });
    await nextTick();
    await vi.advanceTimersByTimeAsync(50);

    const actionButton = document.querySelector('.sigma-ui-toast-card__actions button');
    expect(actionButton).not.toBeNull();

    await pressOn(actionButton!);
    expect(wrapper.emitted('update:open')).toBeUndefined();

    await pressOn(document.body);
    expect(wrapper.emitted('update:open')).toEqual([[false]]);

    wrapper.unmount();
  });
});

describe('ToastStatic', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    toast.dismiss();
    vi.useRealTimers();
    document.body.innerHTML = '';
  });

  it('is removed by its close button', async () => {
    const wrapper = mount(Toaster, {
      attachTo: document.body,
      global: { plugins: [i18n] },
    });
    toast.error('Failed', { duration: Infinity });
    await nextTick();
    await vi.advanceTimersByTimeAsync(50);

    document.querySelector<HTMLElement>('.sigma-ui-toast-card__close')!.click();
    await vi.advanceTimersByTimeAsync(500);

    expect(document.querySelector('.sigma-ui-toast-card')).toBeNull();
    wrapper.unmount();
  });
});
