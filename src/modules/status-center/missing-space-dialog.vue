<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { shallowRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { ConfirmDialog } from '@/components/ui/confirm-dialog';
import { useMissingSpaceStore } from '@/stores/runtime/missing-space';
import { describeMissingSpace } from './describe-missing-space';

const { t } = useI18n();
const missingSpaceStore = useMissingSpaceStore();

// Keeps the text in place while the dialog fades out.
const shownDescription = shallowRef('');

watch(() => missingSpaceStore.question, (question) => {
  if (question) {
    shownDescription.value = describeMissingSpace(question);
  }
});

let isConfirmed = false;

// The dialog closes right after it is confirmed, and each question gets only one answer.
function handleOpenChange(open: boolean) {
  if (!open) {
    missingSpaceStore.answer(isConfirmed);
    isConfirmed = false;
  }
}
</script>

<template>
  <ConfirmDialog
    :open="missingSpaceStore.question !== null"
    :title="t('missingSpace.title')"
    :description="shownDescription"
    :confirm-label="t('missingSpace.continueAnyway')"
    @update:open="handleOpenChange"
    @confirm="isConfirmed = true"
  />
</template>
