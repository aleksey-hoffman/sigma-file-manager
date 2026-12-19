// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it, vi } from 'vitest';
import type { SigmaExtensionAPI } from '@/modules/extensions/api';
import { clearEmbedHostState, createEmbedHostState, handleEmbedBridgeMessage } from '../embed-host-bridge';
import { createExtensionApiMethodMap } from '../api-method-map';
import embedSource from '../embed-bridge.js?raw';

vi.mock('@/modules/extensions/api/clipboard-change-bridge', () => ({
  ensureClipboardChangeBridge: vi.fn(),
}));

describe('embed bridge', () => {
  it('does not reattach after an unsubscribe during clipboard startup', async () => {
    const frame = createEmbedHostState();
    const dispose = vi.fn();
    const onClipboardChange = vi.fn(() => ({ dispose }));
    const api = { ui: { onClipboardChange } } as unknown as SigmaExtensionAPI;

    function dispatch(type: string) {
      return handleEmbedBridgeMessage(frame, api, {
        type,
        handlerId: 'watcher',
      }, vi.fn());
    }

    const pending = dispatch('embed-subscribe-clipboard');
    await dispatch('embed-unsubscribe-clipboard');
    await pending;
    expect(onClipboardChange).not.toHaveBeenCalled();

    await dispatch('embed-subscribe-clipboard');
    await dispatch('embed-unsubscribe-clipboard');
    expect(dispose).toHaveBeenCalledOnce();
  });

  it('settles only the disposed frame and does not request another reply while closing', async () => {
    async function mount() {
      const frame = createEmbedHostState();
      const send = vi.fn();
      let submit!: () => Promise<boolean>;
      let close!: () => Promise<void>;
      const api = {
        ui: {
          createModal: () => ({
            onSubmit(handler: typeof submit) { submit = handler; },
            onClose(handler: typeof close) { close = handler; },
            close: () => close(),
          }),
        },
      } as unknown as SigmaExtensionAPI;
      await handleEmbedBridgeMessage(frame, api, {
        type: 'embed-create-modal',
        modalId: 'modal',
        options: {},
        submitHandlerId: 'submit',
        closeHandlerId: 'close',
      }, send);
      const result = submit();
      const requestId = send.mock.calls.at(-1)?.[0].requestId;

      return {
        result,
        requestId,
        frame,
        send,
        api,
      };
    }

    const first = await mount();
    const second = await mount();
    clearEmbedHostState(first.frame);
    expect(await first.result).toBe(false);
    expect(first.send.mock.calls.map(call => call[0].type)).toEqual(['embed-modal-ready', 'embed-modal-event']);
    await handleEmbedBridgeMessage(second.frame, second.api, {
      type: 'embed-handler-result',
      requestId: second.requestId,
      result: true,
    }, second.send);
    expect(await second.result).toBe(true);
    clearEmbedHostState(second.frame);
  });

  it('routes every forwarded embed call to a host method without requiring local helpers to match', () => {
    const map = createExtensionApiMethodMap({} as SigmaExtensionAPI);
    const forwarded = Array.from(embedSource.matchAll(/callHost\(\s*['"]([^'"]+)['"]/g), match => match[1]);
    expect(forwarded.length).toBeGreaterThan(0);
    expect(forwarded.filter(method => !Object.hasOwn(map, method))).toEqual([]);
  });
});
