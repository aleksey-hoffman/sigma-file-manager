<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { TooltipProvider } from '@/components/ui/tooltip';
import { Toaster } from '@/components/ui/toaster';
import { BulkRenameDialog } from '@/modules/bulk-rename';
import { FileUnlockDialog } from '@/modules/file-unlock';
import { ArchivePasswordDialog } from '@/modules/archives';
import { FailedItemsDialog, MissingSpaceDialog, TransferReviewDialog } from '@/modules/status-center';
import { RecycleBinDeleteDialog } from '@/modules/recycle-bin';
import { useUserSettingsStore } from '@/stores/storage/user-settings';

const userSettingsStore = useUserSettingsStore();

const TOAST_OFFSET_ABOVE_FOOTER = { bottom: 72 };
</script>

<template>
  <div
    class="file-dialog-layout"
    :style="{ '--font': userSettingsStore.defaultFontFamily }"
  >
    <Toaster
      :offset="TOAST_OFFSET_ABOVE_FOOTER"
      :mobile-offset="TOAST_OFFSET_ABOVE_FOOTER"
    />
    <TooltipProvider :delay-duration="userSettingsStore.userSettings.tooltipDelayMs">
      <RouterView />
      <BulkRenameDialog />
      <FileUnlockDialog />
      <FailedItemsDialog />
      <MissingSpaceDialog />
      <TransferReviewDialog />
      <ArchivePasswordDialog />
      <RecycleBinDeleteDialog />
    </TooltipProvider>
  </div>
</template>

<style>
.file-dialog-layout {
  --default-font-family: var(--font, system-ui);

  position: fixed;
  display: flex;
  overflow: hidden;
  background-color: hsl(var(--background-3));
  font-family: var(--default-font-family);
  inset: 0;
}
</style>
