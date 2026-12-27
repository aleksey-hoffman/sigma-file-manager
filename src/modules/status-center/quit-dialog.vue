<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { UnlistenFn } from '@tauri-apps/api/event';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { quitAfterFileOperations } from '@/composables/use-main-window-close';
import { useWorkspacesStore } from '@/stores/storage/workspaces';

const { t } = useI18n();
const isOpen = ref(false);
let unlisten: UnlistenFn | undefined;

onMounted(async () => {
  unlisten = await getCurrentWindow().listen('quit-requested', () => {
    isOpen.value = true;
  });
});

onUnmounted(() => unlisten?.());

function closeDialog() {
  isOpen.value = false;
  void invoke('keep_running');
}

async function quitWhenFinished() {
  closeDialog();
  await getCurrentWindow().hide();
  await quitAfterFileOperations();
}

async function quitNow() {
  isOpen.value = false;
  await useWorkspacesStore().saveWorkspaces().catch(() => {});
  await invoke('quit_now');
}
</script>

<template>
  <Dialog
    :open="isOpen"
    @update:open="closeDialog"
  >
    <DialogContent class="quit-dialog">
      <DialogHeader>
        <DialogTitle>{{ t('interruptedTransfers.quit.title') }}</DialogTitle>
        <DialogDescription>{{ t('interruptedTransfers.quit.description') }}</DialogDescription>
      </DialogHeader>
      <DialogFooter>
        <Button
          variant="outline"
          @click="closeDialog"
        >
          {{ t('common.cancel') }}
        </Button>
        <Button
          variant="outline"
          @click="quitNow"
        >
          {{ t('interruptedTransfers.quit.now') }}
        </Button>
        <Button @click="quitWhenFinished">
          {{ t('interruptedTransfers.quit.whenFinished') }}
        </Button>
      </DialogFooter>
    </DialogContent>
  </Dialog>
</template>
