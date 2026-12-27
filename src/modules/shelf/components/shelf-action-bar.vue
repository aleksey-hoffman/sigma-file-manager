<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { CopyIcon, FolderInputIcon } from '@lucide/vue';
import { useRoute } from 'vue-router';
import type { ExternalClipboardPasteTarget } from '@/modules/navigator/components/clipboard-toolbar/external-clipboard-context';
import TransferTargetButton from '@/modules/navigator/components/clipboard-toolbar/external-clipboard-paste-button.vue';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import type { DirEntry } from '@/types/dir-entry';
import type { CopyMoveOperationType } from '@/utils/copy-move-operation';
import { isVirtualDirectoryPath } from '@/utils/virtual-path-constants';
import { getTransferablePaths } from '../composables/use-shelf-transfer';
import { isArchiveLocation } from '@/utils/archive-paths';

const props = defineProps<{
  entries: DirEntry[];
}>();

const emit = defineEmits<{
  transfer: [destinationPath: string, operation: CopyMoveOperationType];
}>();

const { t } = useI18n();
const route = useRoute();
const workspacesStore = useWorkspacesStore();

const targets = computed<ExternalClipboardPasteTarget[]>(() => {
  const tabs = route.name === 'navigator' ? workspacesStore.currentTabGroup ?? [] : [];
  const paths = tabs.map(tab => tab.type === 'directory' ? tab.path : undefined);

  if (paths.length < 2) {
    return [{
      paneIndex: null,
      path: paths[0],
    }];
  }

  return paths.map((path, paneIndex) => ({
    paneIndex,
    path,
  }));
});

function canTransferTo({ path }: ExternalClipboardPasteTarget, operation: CopyMoveOperationType): boolean {
  return path !== undefined
    && !isVirtualDirectoryPath(path)
    && !isArchiveLocation(path)
    && getTransferablePaths(props.entries, path, operation).length > 0;
}

function getPaneLabelKey(target: ExternalClipboardPasteTarget): string {
  return target.paneIndex === 0 ? 'shelf.pane1' : 'shelf.pane2';
}

function transferTo(target: ExternalClipboardPasteTarget, operation: CopyMoveOperationType) {
  if (target.path) {
    emit('transfer', target.path, operation);
  }
}
</script>

<template>
  <div
    class="shelf-action-bar"
    role="toolbar"
    :aria-label="t('common.actions')"
  >
    <div class="shelf-action-bar__transfer">
      <TransferTargetButton
        size="small"
        label-key="shelf.copyHere"
        :icon="CopyIcon"
        :targets="targets"
        :can-paste-to="target => canTransferTo(target, 'copy')"
        :get-target-label-key="getPaneLabelKey"
        @paste="transferTo($event, 'copy')"
      />
    </div>
    <div class="shelf-action-bar__transfer">
      <TransferTargetButton
        size="small"
        label-key="shelf.moveHere"
        :icon="FolderInputIcon"
        :targets="targets"
        :can-paste-to="target => canTransferTo(target, 'move')"
        :get-target-label-key="getPaneLabelKey"
        @paste="transferTo($event, 'move')"
      />
    </div>
  </div>
</template>

<style scoped>
.shelf-action-bar {
  --external-clipboard-accent: var(--primary);

  display: flex;
  align-items: center;
  padding: 8px;
  border-top: 1px solid hsl(var(--border) / 60%);
  gap: 4px;
}

.shelf-action-bar__transfer {
  min-width: 0;
  flex: 1 1 0;
}

.shelf-action-bar__transfer :deep(.external-clipboard-paste-button) {
  width: 100%;
  min-width: 0;
}

.shelf-action-bar__transfer :deep(.external-clipboard-paste-button > span) {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
