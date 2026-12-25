<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import { BrushCleaningIcon } from '@lucide/vue';
import {
  ContextMenu,
  ContextMenuContent,
  ContextMenuItem,
  ContextMenuTrigger,
} from '@/components/ui/context-menu';
import { useRecycleBinStore } from '@/stores/runtime/recycle-bin';

const { t } = useI18n();
const recycleBinStore = useRecycleBinStore();
</script>

<template>
  <ContextMenu>
    <ContextMenuTrigger as-child>
      <slot />
    </ContextMenuTrigger>
    <ContextMenuContent>
      <ContextMenuItem
        :disabled="recycleBinStore.isEmpty"
        @select="recycleBinStore.requestEmpty"
      >
        <BrushCleaningIcon :size="16" />
        <span>{{ t('recycleBin.empty') }}</span>
      </ContextMenuItem>
    </ContextMenuContent>
  </ContextMenu>
</template>
