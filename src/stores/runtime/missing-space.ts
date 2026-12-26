// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { computed, ref } from 'vue';

export interface MissingSpace {
  requiredBytes: number;
  availableBytes: number;
}

interface MissingSpaceQuestion extends MissingSpace {
  answer: (shouldContinue: boolean) => void;
}

export const useMissingSpaceStore = defineStore('missing-space', () => {
  const questions = ref<MissingSpaceQuestion[]>([]);
  const question = computed<MissingSpace | null>(() => questions.value[0] ?? null);

  /** Resolves to true when the user wants to continue although the files don't seem to fit. */
  function ask(missingSpace: MissingSpace): Promise<boolean> {
    return new Promise((resolve) => {
      questions.value.push({
        ...missingSpace,
        answer: resolve,
      });
    });
  }

  function answer(shouldContinue: boolean) {
    questions.value.shift()?.answer(shouldContinue);
  }

  return {
    question,
    ask,
    answer,
  };
});
