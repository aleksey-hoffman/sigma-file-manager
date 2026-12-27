<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { FolderOpenIcon, LockIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { EmptyState } from '@/components/ui/empty-state';
import { isArchiveError, isArchivePasswordError, translateArchiveErrorMessage } from '@/utils/translate-archive-error-message';

const props = defineProps<{
  error: string;
}>();

defineEmits<{
  goHome: [];
  unlockArchive: [];
}>();

const { t } = useI18n();
const needsPassword = computed(() => isArchivePasswordError(props.error));
const description = computed(() => (isArchiveError(props.error) ? translateArchiveErrorMessage(props.error) : props.error));
</script>

<template>
  <div
    class="file-browser__empty-state-container"
    data-e2e-root="file-browser-access-error"
  >
    <EmptyState
      :icon="needsPassword ? LockIcon : FolderOpenIcon"
      :title="needsPassword ? t('archive.optionsDialog.passwordTitle') : t('fileBrowser.directoryAccessErrorTitle')"
      :description="description"
      :bordered="false"
    >
      <template #footer>
        <div class="file-browser-error__actions">
          <Button
            v-if="needsPassword"
            @click="$emit('unlockArchive')"
          >
            {{ t('archive.browse.enterPassword') }}
          </Button>
          <Button
            variant="secondary"
            @click="$emit('goHome')"
          >
            {{ t('fileBrowser.goHome') }}
          </Button>
        </div>
      </template>
    </EmptyState>
  </div>
</template>

<style scoped>
.file-browser-error__actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px;
}
</style>
