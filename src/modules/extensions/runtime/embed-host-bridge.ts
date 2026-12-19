// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import type { SigmaExtensionAPI } from '@/modules/extensions/api';
import type { ModalHandle } from '@/types/extension';
import { ensureClipboardChangeBridge } from '@/modules/extensions/api/clipboard-change-bridge';

type EmbedPostMessage = (message: Record<string, unknown>) => void;

type EmbedBridgeMessage = {
  type?: string;
  handlerId?: string;
  modalId?: string;
  requestId?: string;
  eventName?: string;
  args?: unknown[];
  options?: Record<string, unknown>;
  submitHandlerId?: string;
  closeHandlerId?: string;
  valueChangeHandlerId?: string;
  selectionChangeHandlerId?: string;
  searchChangeHandlerId?: string;
  filterChangeHandlerId?: string;
  elementId?: string;
  updates?: Record<string, unknown>;
  content?: unknown[];
  buttons?: unknown[];
  result?: unknown;
  error?: string;
};

type EmbedHostState = {
  disposed: boolean;
  pending: Map<string, {
    resolve: (value: unknown) => void;
    reject: (error: Error) => void;
  }>;
  clipboardDisposables: Map<string, { dispose: () => void }>;
  modalHandles: Map<string, ModalHandle>;
};

export function createEmbedHostState(): EmbedHostState {
  return {
    disposed: false,
    pending: new Map(),
    clipboardDisposables: new Map(),
    modalHandles: new Map(),
  };
}

function resolveEmbedHandlerResult(
  hostState: EmbedHostState,
  requestId: string,
  result: unknown,
  error?: string,
): void {
  const pending = hostState.pending.get(requestId);

  if (!pending) {
    return;
  }

  hostState.pending.delete(requestId);

  if (error) {
    pending.reject(new Error(error));
    return;
  }

  pending.resolve(result);
}

export function clearEmbedHostState(hostState: EmbedHostState): void {
  hostState.disposed = true;

  for (const pending of hostState.pending.values()) {
    pending.resolve(false);
  }

  hostState.pending.clear();

  for (const disposable of hostState.clipboardDisposables.values()) {
    disposable.dispose();
  }

  for (const modalHandle of hostState.modalHandles.values()) {
    modalHandle.close();
  }

  hostState.clipboardDisposables.clear();
  hostState.modalHandles.clear();
}

async function dispatchEmbedModalEvent(
  hostState: EmbedHostState,
  postMessageToEmbed: EmbedPostMessage,
  modalId: string,
  eventName: string,
  handlerId: string,
  args: unknown[],
): Promise<unknown> {
  if (hostState.disposed) return false;

  const requestId = `${modalId}:${eventName}:${Date.now()}:${Math.random().toString(36).slice(2, 8)}`;

  return new Promise((resolve, reject) => {
    hostState.pending.set(requestId, {
      resolve,
      reject,
    });

    try {
      postMessageToEmbed({
        type: 'embed-modal-event',
        modalId,
        requestId,
        eventName,
        handlerId,
        args,
      });
    }
    catch (error) {
      hostState.pending.delete(requestId);
      reject(error);
    }
  });
}

export async function handleEmbedBridgeMessage(
  hostState: EmbedHostState,
  api: SigmaExtensionAPI,
  message: EmbedBridgeMessage,
  postMessageToEmbed: EmbedPostMessage,
): Promise<void> {
  if (hostState.disposed) return;

  if (message.type === 'embed-handler-result' && message.requestId) {
    resolveEmbedHandlerResult(hostState, message.requestId, message.result, message.error);
    return;
  }

  if (message.type === 'embed-subscribe-clipboard' && message.handlerId) {
    await ensureClipboardChangeBridge();
    if (hostState.disposed) return;
    const disposable = api.ui.onClipboardChange(() => {
      postMessageToEmbed({
        type: 'embed-clipboard-changed',
        handlerId: message.handlerId,
      });
    });
    hostState.clipboardDisposables.set(message.handlerId, disposable);
    return;
  }

  if (message.type === 'embed-unsubscribe-clipboard' && message.handlerId) {
    hostState.clipboardDisposables.get(message.handlerId)?.dispose();
    hostState.clipboardDisposables.delete(message.handlerId);
    return;
  }

  if (message.type === 'embed-create-modal' && message.modalId && message.options) {
    const modalHandle = api.ui.createModal(message.options as never);
    hostState.modalHandles.set(message.modalId, modalHandle);

    if (message.submitHandlerId) {
      modalHandle.onSubmit(async (values, buttonId) => {
        const result = await dispatchEmbedModalEvent(
          hostState,
          postMessageToEmbed,
          message.modalId!,
          'submit',
          message.submitHandlerId!,
          [values, buttonId],
        );

        return result !== false;
      });
    }

    if (message.closeHandlerId) {
      modalHandle.onClose(async () => {
        hostState.modalHandles.delete(message.modalId!);

        await dispatchEmbedModalEvent(
          hostState,
          postMessageToEmbed,
          message.modalId!,
          'close',
          message.closeHandlerId!,
          [],
        );
      });
    }

    if (message.valueChangeHandlerId) {
      modalHandle.onValueChange(async (elementId, value, allValues) => {
        await dispatchEmbedModalEvent(
          hostState,
          postMessageToEmbed,
          message.modalId!,
          'valueChange',
          message.valueChangeHandlerId!,
          [elementId, value, allValues],
        );
      });
    }

    if (message.selectionChangeHandlerId) {
      modalHandle.onSelectionChange(async (itemId) => {
        await dispatchEmbedModalEvent(
          hostState,
          postMessageToEmbed,
          message.modalId!,
          'selectionChange',
          message.selectionChangeHandlerId!,
          [itemId],
        );
      });
    }

    if (message.searchChangeHandlerId) {
      modalHandle.onSearchChange(async (searchQuery) => {
        await dispatchEmbedModalEvent(
          hostState,
          postMessageToEmbed,
          message.modalId!,
          'searchChange',
          message.searchChangeHandlerId!,
          [searchQuery],
        );
      });
    }

    if (message.filterChangeHandlerId) {
      modalHandle.onFilterChange(async (filterValue) => {
        await dispatchEmbedModalEvent(
          hostState,
          postMessageToEmbed,
          message.modalId!,
          'filterChange',
          message.filterChangeHandlerId!,
          [filterValue],
        );
      });
    }

    postMessageToEmbed({
      type: 'embed-modal-ready',
      modalId: message.modalId,
    });
    return;
  }

  if (message.type === 'embed-modal-close' && message.modalId) {
    hostState.modalHandles.get(message.modalId)?.close();
    hostState.modalHandles.delete(message.modalId);
    return;
  }

  if (message.type === 'embed-modal-update-element' && message.modalId && message.elementId) {
    hostState.modalHandles.get(message.modalId)?.updateElement(
      message.elementId,
      (message.updates ?? {}) as never,
    );
    return;
  }

  if (message.type === 'embed-modal-set-content' && message.modalId && message.content) {
    hostState.modalHandles.get(message.modalId)?.setContent(
      message.content as never,
      message.options as { preserveValues?: boolean } | undefined,
    );
    return;
  }

  if (message.type === 'embed-modal-set-buttons' && message.modalId && message.buttons) {
    hostState.modalHandles.get(message.modalId)?.setButtons(message.buttons as never);
    return;
  }

  if (message.type === 'embed-modal-set-list-detail' && message.modalId && message.updates) {
    hostState.modalHandles.get(message.modalId)?.setListDetail(message.updates as never);
  }
}
