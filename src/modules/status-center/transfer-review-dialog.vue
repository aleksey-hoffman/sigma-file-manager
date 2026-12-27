<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { shallowRef, watch } from 'vue';
import FileBrowserConflictDialog from '@/modules/navigator/components/file-browser/file-browser-conflict-dialog.vue';
import { useTransferReviewStore } from '@/stores/runtime/transfer-review';

const transferReviewStore = useTransferReviewStore();

// Keeps the list in place while the dialog fades out.
const shownReview = shallowRef(transferReviewStore.review);

watch(() => transferReviewStore.review, (review) => {
  shownReview.value = review ?? shownReview.value;
});
</script>

<template>
  <FileBrowserConflictDialog
    v-if="shownReview"
    :open="transferReviewStore.review !== null"
    :conflicts="shownReview.conflicts"
    :operation-type="shownReview.operationType"
    @resolve="transferReviewStore.answer"
    @cancel="transferReviewStore.answer(null)"
  />
</template>
