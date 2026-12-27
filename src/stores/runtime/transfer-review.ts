// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { computed, shallowRef } from 'vue';
import type { ConflictItem, ConflictResolutionPayload } from '@/stores/runtime/clipboard';

interface TransferReview {
  jobId: string;
  operationType: 'copy' | 'move';
  conflicts: ConflictItem[];
}

interface PendingTransferReview extends TransferReview {
  answer: (payload: ConflictResolutionPayload | null) => void;
}

/** Name conflicts that came up while a transfer waited for its turn, when its page can be gone. */
export const useTransferReviewStore = defineStore('transfer-review', () => {
  const reviews = shallowRef<PendingTransferReview[]>([]);
  const review = computed<TransferReview | null>(() => reviews.value[0] ?? null);

  /** Resolves to null when the user does not want to continue. */
  function ask(newReview: TransferReview): Promise<ConflictResolutionPayload | null> {
    return new Promise((resolve) => {
      reviews.value = [...reviews.value, {
        ...newReview,
        answer: resolve,
      }];
    });
  }

  function finish(jobId: string | undefined, payload: ConflictResolutionPayload | null) {
    const finished = reviews.value.find(other => other.jobId === jobId);

    if (finished) {
      reviews.value = reviews.value.filter(other => other !== finished);
      finished.answer(payload);
    }
  }

  return {
    review,
    ask,
    answer: (payload: ConflictResolutionPayload | null) => finish(review.value?.jobId, payload),
    withdraw: (jobId: string) => finish(jobId, null),
  };
});
