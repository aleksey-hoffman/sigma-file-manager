<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { NavSidebar, WindowToolbar } from '@/modules/shell';
import { TooltipProvider } from '@/components/ui/tooltip';
import { Toaster } from '@/components/ui/toaster';
import { InfusionWrapper } from '@/components/ui/infusion';
import { ChangelogDialog } from '@/modules/changelog';
import { BulkRenameDialog } from '@/modules/bulk-rename';
import { FileUnlockDialog } from '@/modules/file-unlock';
import { ArchivePasswordDialog } from '@/modules/archives';
import { FailedItemsDialog, MissingSpaceDialog, QuitDialog, TransferReviewDialog } from '@/modules/status-center';
import { RecycleBinDeleteDialog } from '@/modules/recycle-bin';
import { PageIframeLayout } from '@/layouts';
import FileBrowserDragOverlay from '@/modules/navigator/components/file-browser/file-browser-drag-overlay.vue';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useEmbedPages } from '@/modules/extensions/composables/use-embed-pages';
import ExtensionDialog from '@/modules/extensions/components/extension-dialog.vue';
import ExtensionEmbed from '@/modules/extensions/components/extension-embed.vue';
import CommandPalette from '@/modules/extensions/components/command-palette.vue';
import ExtensionBinarySetupModal from '@/modules/extensions/components/extension-binary-setup-modal.vue';
import ExtensionModalsContainer from '@/modules/extensions/components/extension-modals-container.vue';

const userSettingsStore = useUserSettingsStore();
const { activeEmbedPageId, visitedEmbedPages } = useEmbedPages();
</script>

<template>
  <div
    class="app-layout"
    :style="{ '--font': userSettingsStore.defaultFontFamily }"
  >
    <InfusionWrapper />
    <Toaster />
    <ChangelogDialog />
    <ExtensionDialog />
    <CommandPalette />
    <ExtensionModalsContainer />
    <ExtensionBinarySetupModal />
    <TooltipProvider :delay-duration="userSettingsStore.userSettings.tooltipDelayMs">
      <NavSidebar />
      <div class="app-layout__main">
        <WindowToolbar />
        <div class="app-layout__content">
          <PageIframeLayout
            v-for="embedPage in visitedEmbedPages"
            :key="embedPage.pageId"
            :class="[
              'app-layout__extension-embed-page',
              { 'app-layout__extension-embed-page--hidden': activeEmbedPageId !== embedPage.pageId },
            ]"
          >
            <ExtensionEmbed
              class="app-layout__extension-embed"
              :extension-id="embedPage.extensionId"
              :embed-script-path="embedPage.url"
              :icon-path="embedPage.iconPath"
              :is-active="activeEmbedPageId === embedPage.pageId"
            />
          </PageIframeLayout>
          <RouterView v-slot="{ Component }">
            <div
              data-vaul-drawer-wrapper
              class="app-layout__router-view-wrapper"
            >
              <KeepAlive :include="['ExtensionPage']">
                <component
                  :is="Component"
                  :key="$route.name === 'extension-page' ? $route.params.fullPageId : $route.fullPath"
                />
              </KeepAlive>
            </div>
          </RouterView>
        </div>
      </div>
      <BulkRenameDialog />
      <FileUnlockDialog />
      <FailedItemsDialog />
      <MissingSpaceDialog />
      <TransferReviewDialog />
      <QuitDialog />
      <ArchivePasswordDialog />
      <RecycleBinDeleteDialog />
      <FileBrowserDragOverlay />
    </TooltipProvider>
  </div>
</template>

<style>
.app-layout {
  --default-font-family: var(--font, system-ui);

  display: flex;
  width: 100%;
  height: 100%;
  font-family: var(--default-font-family);
}

.app-layout__main {
  position: relative;
  display: flex;
  overflow: hidden;
  width: 100%;
  min-width: 0;
  height: 100%;
  flex-direction: column;
  background-color: hsl(var(--background-3));
}

.app-layout__main > .window-toolbar {
  flex-shrink: 0;
}

.app-layout__content {
  position: relative;
  overflow: hidden;
  min-width: 0;
  min-height: 0;
  flex: 1;
}

.app-layout__extension-embed-page {
  position: absolute;
  z-index: 1;
  inset: 0;
}

.app-layout__extension-embed-page--hidden {
  pointer-events: none;
  visibility: hidden;
}

.app-layout__router-view-wrapper {
  display: flex;
  overflow: hidden;
  min-width: 0;
  min-height: 0;
  flex: 1;
  flex-direction: column;
}

.app-layout__extension-embed {
  display: flex;
  overflow: hidden;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  border-radius: var(--radius-sm);
}
</style>
