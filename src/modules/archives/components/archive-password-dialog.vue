<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Loader2Icon } from '@lucide/vue';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Button } from '@/components/ui/button';
import { useArchivePasswordStore } from '@/stores/runtime/archive-password';
import { getPathLeafName } from '@/utils/normalize-path';

const { t } = useI18n();
const archivePasswordStore = useArchivePasswordStore();
const password = ref('');
// Keeps the text in place while the dialog closes.
const archiveName = ref('');
const isOpen = computed(() => archivePasswordStore.archivePath !== null);

watch(() => archivePasswordStore.archivePath, (archivePath) => {
  password.value = '';

  if (archivePath) {
    archiveName.value = getPathLeafName(archivePath);
  }
});

watch(password, () => archivePasswordStore.clearError());

function handleOpenChange(open: boolean) {
  if (!open) {
    archivePasswordStore.answer(false);
  }
}
</script>

<template>
  <Dialog
    :open="isOpen"
    @update:open="handleOpenChange"
  >
    <DialogContent class="archive-password-dialog">
      <DialogHeader>
        <DialogTitle>{{ t('archive.optionsDialog.passwordTitle') }}</DialogTitle>
        <DialogDescription>
          <span
            class="archive-password-dialog__name"
            dir="auto"
          >{{ archiveName }}</span>
          {{ t('archive.optionsDialog.passwordDescription') }}
        </DialogDescription>
      </DialogHeader>

      <form
        id="archive-password-form"
        class="archive-password-dialog__form"
        @submit.prevent="archivePasswordStore.submit(password)"
      >
        <Label for="archive-password">
          {{ t('archive.optionsDialog.passwordLabel') }}
        </Label>
        <Input
          id="archive-password"
          v-model="password"
          type="password"
          autocomplete="off"
          :placeholder="t('archive.optionsDialog.passwordPlaceholder')"
          :aria-invalid="!!archivePasswordStore.error"
          aria-describedby="archive-password-error"
        />
        <p
          id="archive-password-error"
          class="archive-password-dialog__error"
          role="alert"
        >
          {{ archivePasswordStore.error }}
        </p>
      </form>

      <DialogFooter>
        <Button
          variant="outline"
          @click="handleOpenChange(false)"
        >
          {{ t('common.cancel') }}
        </Button>
        <Button
          type="submit"
          form="archive-password-form"
          :disabled="!password || archivePasswordStore.isChecking"
        >
          <Loader2Icon
            v-if="archivePasswordStore.isChecking"
            :size="16"
            class="archive-password-dialog__spinner"
          />
          {{ t('archive.optionsDialog.unlock') }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>

<style>
.archive-password-dialog {
  width: 420px;
  max-width: calc(100vw - 32px);
}

.archive-password-dialog__name {
  display: block;
  margin-bottom: 4px;
  color: hsl(var(--foreground));
  font-weight: 500;
  overflow-wrap: anywhere;
}

.archive-password-dialog__form {
  display: flex;
  flex-direction: column;
  padding: 8px 0;
  gap: 8px;
}

.archive-password-dialog__error {
  min-height: 20px;
  margin: 0;
  color: hsl(var(--destructive));
  font-size: 13px;
  line-height: 20px;
}

.archive-password-dialog__spinner {
  animation: archive-password-dialog-spin 1s linear infinite;
}

@keyframes archive-password-dialog-spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
