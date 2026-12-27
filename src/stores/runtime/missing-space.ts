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
  jobId: string;
  answer: (shouldContinue: boolean) => void;
}

export const useMissingSpaceStore = defineStore('missing-space', () => {
  const questions = ref<MissingSpaceQuestion[]>([]);
  const question = computed<MissingSpace | null>(() => questions.value[0] ?? null);

  /** Resolves to true when the user wants to continue although the files don't seem to fit. */
  function ask(jobId: string, missingSpace: MissingSpace): Promise<boolean> {
    return new Promise((resolve) => {
      questions.value.push({
        ...missingSpace,
        jobId,
        answer: resolve,
      });
    });
  }

  function answer(shouldContinue: boolean) {
    questions.value.shift()?.answer(shouldContinue);
  }

  /** Answers with no for a job that was cancelled in the meantime. */
  function withdraw(jobId: string) {
    const question = questions.value.find(other => other.jobId === jobId);

    if (question) {
      questions.value = questions.value.filter(other => other !== question);
      question.answer(false);
    }
  }

  return {
    question,
    ask,
    withdraw,
    answer,
  };
});
