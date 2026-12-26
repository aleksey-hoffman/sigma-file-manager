<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  ClipboardIcon,
  EllipsisIcon,
  Link2Icon,
  Share2Icon,
  StarIcon,
  Trash2Icon,
  XIcon,
} from '@lucide/vue';
import { Button } from '@/components/ui/button';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import type { ContextMenuAction } from '@/modules/navigator/components/file-browser/types';
import { useUserStatsStore } from '@/stores/storage/user-stats';
import type { DirEntry } from '@/types/dir-entry';

const props = defineProps<{
  entries: DirEntry[];
  removableCount: number;
}>();

const emit = defineEmits<{
  action: [action: ContextMenuAction];
  remove: [];
}>();

const { t } = useI18n();
const userStatsStore = useUserStatsStore();
const areAllFavorites = computed(() => props.entries.every(entry => userStatsStore.isFavorite(entry.path)));
</script>

<template>
  <div class="shelf-item-actions">
    <Tooltip>
      <TooltipTrigger as-child>
        <Button
          variant="ghost"
          size="icon"
          class="shelf-item-actions__button"
          :aria-label="t('shelf.copyToClipboard')"
          :disabled="props.entries.length === 0"
          @click="emit('action', 'copy')"
        >
          <ClipboardIcon :size="15" />
        </Button>
      </TooltipTrigger>
      <TooltipContent>{{ t('shelf.copyToClipboard') }}</TooltipContent>
    </Tooltip>
    <Tooltip>
      <TooltipTrigger as-child>
        <Button
          variant="ghost"
          size="icon"
          class="shelf-item-actions__button"
          :aria-label="t('shelf.removeFromShelf')"
          :disabled="props.removableCount === 0"
          @click="emit('remove')"
        >
          <XIcon :size="15" />
        </Button>
      </TooltipTrigger>
      <TooltipContent>{{ t('shelf.removeFromShelf') }}</TooltipContent>
    </Tooltip>
    <DropdownMenu :modal="false">
      <DropdownMenuTrigger as-child>
        <Button
          variant="ghost"
          size="icon"
          class="shelf-item-actions__button"
          :aria-label="t('common.menu')"
          :disabled="props.entries.length === 0"
        >
          <EllipsisIcon :size="15" />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent
        align="end"
        :side-offset="6"
      >
        <DropdownMenuItem @select="emit('action', 'share')">
          <Share2Icon :size="16" />
          <span>{{ t('fileBrowser.actions.share') }}</span>
        </DropdownMenuItem>
        <DropdownMenuItem @select="emit('action', 'copy-path')">
          <Link2Icon :size="16" />
          <span>{{ t('addressBar.copyPathToClipboard') }}</span>
        </DropdownMenuItem>
        <DropdownMenuItem @select="emit('action', 'toggle-favorite')">
          <StarIcon
            :size="16"
            :fill="areAllFavorites ? 'currentColor' : 'none'"
          />
          <span>{{ areAllFavorites ? t('fileBrowser.actions.removeFromFavorites') : t('fileBrowser.actions.addToFavorites') }}</span>
        </DropdownMenuItem>
        <DropdownMenuSeparator />
        <DropdownMenuItem @select="emit('action', 'delete')">
          <Trash2Icon :size="16" />
          <span>{{ t('fileBrowser.actions.delete') }}</span>
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  </div>
</template>

<style scoped>
.shelf-item-actions {
  display: flex;
}

.shelf-item-actions__button {
  width: 28px;
  height: 28px;
}
</style>
