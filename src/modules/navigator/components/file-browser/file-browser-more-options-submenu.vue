<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import type { DirEntry } from '@/types/dir-entry';
import { rememberStuckShellExtensions, type ShellExtension } from '@/composables/skipped-shell-extensions';
import { ContextMenuSub } from 'reka-ui';
import {
  ContextMenuItem,
  ContextMenuSeparator,
  ContextMenuSubTrigger,
  ContextMenuSubContent,
} from '@/components/ui/context-menu';
import {
  MoreHorizontalIcon,
  Loader2Icon,
} from '@lucide/vue';

type MenuItemSource = 'legacy' | 'modern';

interface ShellContextMenuItem {
  id: number;
  name: string;
  verb: string | null;
  icon: string | null;
  children: ShellContextMenuItem[] | null;
  source?: MenuItemSource;
  isSeparator?: false;
}

interface MenuSeparatorItem {
  id: 0;
  name: string;
  verb: null;
  icon: null;
  children: null;
  isSeparator: true;
}

type MenuListItem = ShellContextMenuItem | MenuSeparatorItem;

interface GetShellContextMenuResult {
  success: boolean;
  items: ShellContextMenuItem[];
  error: string | null;
  stuck_extensions: ShellExtension[];
}

interface OpenWithResult {
  success: boolean;
  error: string | null;
}

const props = defineProps<{
  selectedEntries: DirEntry[];
}>();

const { t } = useI18n();

const triggerLabel = computed(() =>
  t('moreOptions.shellExtensions'),
);

const WAIT_FOR_ALL_ITEMS_MS = 1000;

const isLoading = ref(false);
const stuckExtensions = ref<ShellExtension[]>([]);
const menuItems = ref<MenuListItem[]>([]);
const loadError = ref<string | null>(null);
const hasLoadedForPath = ref<string | null>(null);

function normalizeMenuItemName(name: string) {
  return name.trim().replace(/\s+/g, ' ').toLocaleLowerCase();
}

function filterMenuItems(items: ShellContextMenuItem[], source: MenuItemSource): ShellContextMenuItem[] {
  return items
    .filter(item => item.name && !item.name.startsWith('-'))
    .filter(item => item.id > 0 || (item.children && item.children.length > 0))
    .map(item => ({
      ...item,
      source,
      children: item.children ? filterMenuItems(item.children, source) : null,
    }));
}

function withoutItemsNamedAs(items: ShellContextMenuItem[], otherItems: MenuListItem[]) {
  const otherNames = new Set(otherItems.map(item => normalizeMenuItemName(item.name)));

  return items.filter(item => !otherNames.has(normalizeMenuItemName(item.name)));
}

function buildCombinedMenuItems(
  shownItems: MenuListItem[],
  addedItems: ShellContextMenuItem[],
): MenuListItem[] {
  if (shownItems.length === 0) {
    return addedItems;
  }

  if (addedItems.length === 0) {
    return shownItems;
  }

  return [
    ...shownItems,
    {
      id: 0,
      name: '__separator__',
      verb: null,
      icon: null,
      children: null,
      isSeparator: true,
    },
    ...addedItems,
  ];
}

async function loadShellContextMenu() {
  const entries = props.selectedEntries;
  if (entries.length === 0) return;

  const filePaths = entries.map(entry => entry.path);
  const cacheKey = filePaths.join('|');
  if (cacheKey === hasLoadedForPath.value && menuItems.value.length > 0) return;

  isLoading.value = true;
  loadError.value = null;

  if (hasLoadedForPath.value !== cacheKey) {
    menuItems.value = [];
  }

  hasLoadedForPath.value = cacheKey;

  stuckExtensions.value = [];

  let isSlow = false;
  const settledItems: ShellContextMenuItem[][] = [];

  function isMenuCurrent() {
    return hasLoadedForPath.value === cacheKey;
  }

  // Items that are already on screen must stay in place under the pointer.
  function appendItems(items: ShellContextMenuItem[]) {
    if (isMenuCurrent()) {
      menuItems.value = buildCombinedMenuItems(menuItems.value, withoutItemsNamedAs(items, menuItems.value));
    }
  }

  const requests = [
    loadMenu('get_modern_context_menu', 'modern', filePaths),
    loadMenu('get_shell_context_menu', 'legacy', filePaths),
  ].map(async (request) => {
    const result = await request;

    if (isSlow) {
      appendItems(result.items);
    }
    else {
      settledItems.push(result.items);
    }

    return result;
  });

  const loadedResults = await Promise.race([
    Promise.all(requests),
    new Promise<null>(resolve => setTimeout(resolve, WAIT_FOR_ALL_ITEMS_MS, null)),
  ]);

  if (loadedResults) {
    const [modernResult, legacyResult] = loadedResults;
    appendItems(withoutItemsNamedAs(modernResult.items, legacyResult.items));
    appendItems(legacyResult.items);
  }
  else {
    isSlow = true;
    settledItems.forEach(appendItems);
  }

  const results = await Promise.all(requests);

  if (!isMenuCurrent()) {
    return;
  }

  if (results.every(result => !result.success)) {
    loadError.value = results.map(result => result.error).find(Boolean) ?? t('moreOptions.failedToLoad');
  }

  isLoading.value = false;
}

async function loadMenu(
  command: string,
  source: MenuItemSource,
  filePaths: string[],
): Promise<GetShellContextMenuResult> {
  const result = await invoke<GetShellContextMenuResult>(command, { filePaths }).catch(invokeError => ({
    success: false,
    items: [],
    error: String(invokeError),
    stuck_extensions: [],
  }));

  if (!result.success) {
    console.error(`Failed to load the menu (${command}):`, result.error);
  }

  stuckExtensions.value = [...stuckExtensions.value, ...result.stuck_extensions];
  void rememberStuckShellExtensions(result.stuck_extensions);

  return {
    ...result,
    items: filterMenuItems(result.items, source),
  };
}

onMounted(() => {
  loadShellContextMenu();
});

async function invokeMenuItem(item: MenuListItem, parentName?: string) {
  if (item.isSeparator) return;
  const filePaths = props.selectedEntries.map(entry => entry.path);
  if (!item.id || filePaths.length === 0 || filePaths.join('|') !== hasLoadedForPath.value) return;

  try {
    if (item.source === 'modern') {
      const result = await invoke<OpenWithResult>('invoke_modern_context_menu_item', {
        filePaths,
        commandVerb: item.verb,
      });

      if (!result.success) {
        console.error('Failed to invoke modern context menu command:', result.error);
      }

      return;
    }

    const result = await invoke<OpenWithResult>('invoke_shell_context_menu_item', {
      filePaths,
      commandPath: parentName ? [parentName, item.name] : [item.name],
      commandVerb: item.verb,
    });

    if (!result.success) {
      console.error('Failed to invoke shell command:', result.error);
    }
  }
  catch (invokeError) {
    console.error('Failed to invoke shell command:', invokeError);
  }
}
</script>

<template>
  <ContextMenuSub>
    <ContextMenuSubTrigger>
      <MoreHorizontalIcon :size="16" />
      <span>{{ triggerLabel }}</span>
    </ContextMenuSubTrigger>
    <ContextMenuSubContent class="more-options-submenu">
      <div class="more-options-submenu__scroll-container">
        <template v-if="loadError">
          <div class="more-options-submenu__error">
            {{ loadError }}
          </div>
        </template>

        <template v-else>
          <template v-if="menuItems.length > 0">
            <template
              v-for="item in menuItems"
              :key="item.isSeparator ? item.name : `${item.source}-${item.id}-${item.name}`"
            >
              <ContextMenuSeparator v-if="item.isSeparator" />
              <ContextMenuSub v-else-if="item.children && item.children.length > 0">
                <ContextMenuSubTrigger class="more-options-submenu__item">
                  <span class="more-options-submenu__item-icon">
                    <img
                      v-if="item.icon"
                      :src="item.icon"
                      class="more-options-submenu__item-icon-img"
                    >
                  </span>
                  <span>{{ item.name }}</span>
                </ContextMenuSubTrigger>
                <ContextMenuSubContent class="more-options-submenu more-options-submenu--nested">
                  <div class="more-options-submenu__scroll-container more-options-submenu__scroll-container--nested">
                    <ContextMenuItem
                      v-for="child in item.children"
                      :key="child.id"
                      class="more-options-submenu__item"
                      @select="invokeMenuItem(child, item.name)"
                    >
                      <span class="more-options-submenu__item-icon">
                        <img
                          v-if="child.icon"
                          :src="child.icon"
                          class="more-options-submenu__item-icon-img"
                        >
                      </span>
                      <span>{{ child.name }}</span>
                    </ContextMenuItem>
                  </div>
                </ContextMenuSubContent>
              </ContextMenuSub>
              <ContextMenuItem
                v-else
                class="more-options-submenu__item"
                @select="invokeMenuItem(item)"
              >
                <span class="more-options-submenu__item-icon">
                  <img
                    v-if="item.icon"
                    :src="item.icon"
                    class="more-options-submenu__item-icon-img"
                  >
                </span>
                <span>{{ item.name }}</span>
              </ContextMenuItem>
            </template>
          </template>

          <div
            v-else-if="!isLoading"
            class="more-options-submenu__empty"
          >
            {{ t('moreOptions.noOptionsAvailable') }}
          </div>
        </template>

        <div
          v-if="isLoading"
          class="more-options-submenu__loading"
        >
          <Loader2Icon
            :size="16"
            class="more-options-submenu__spinner"
          />
          <span>{{ t('moreOptions.loading') }}</span>
        </div>

        <div
          v-for="extension in stuckExtensions"
          :key="extension.id"
          class="more-options-submenu__empty"
        >
          {{ t('moreOptions.extensionLeftOut', { name: extension.name }) }}
        </div>
      </div>
    </ContextMenuSubContent>
  </ContextMenuSub>
</template>

<style>
.more-options-submenu {
  min-width: 200px;
  max-width: 320px;
  padding: 4px 0;
}

.more-options-submenu__scroll-container {
  overflow: hidden auto;
  max-height: 400px;
  scrollbar-color: hsl(var(--border)) transparent;
  scrollbar-width: thin;
}

.more-options-submenu__scroll-container--nested {
  max-height: 300px;
}

.more-options-submenu__scroll-container::-webkit-scrollbar {
  width: 8px;
}

.more-options-submenu__scroll-container::-webkit-scrollbar-track {
  background: transparent;
}

.more-options-submenu__scroll-container::-webkit-scrollbar-thumb {
  border-radius: 4px;
  background-color: hsl(var(--border));
}

.more-options-submenu__loading {
  display: flex;
  align-items: center;
  padding: 8px 12px;
  color: hsl(var(--muted-foreground));
  font-size: 13px;
  gap: 8px;
}

.more-options-submenu__spinner {
  animation: more-options-spin 1s linear infinite;
}

@keyframes more-options-spin {
  from {
    transform: rotate(0deg);
  }

  to {
    transform: rotate(360deg);
  }
}

.more-options-submenu__error {
  padding: 8px 12px;
  color: hsl(var(--destructive));
  font-size: 13px;
}

.more-options-submenu__empty {
  padding: 8px 12px;
  color: hsl(var(--muted-foreground));
  font-size: 13px;
}

.more-options-submenu__item {
  display: flex;
  min-width: 0;
  align-items: center;
  gap: 8px;
}

.more-options-submenu__item > span:last-child {
  overflow: hidden;
  min-width: 0;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.more-options-submenu__item-icon {
  display: flex;
  width: 16px;
  height: 16px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
}

.more-options-submenu__item-icon-img {
  width: 16px;
  height: 16px;
  object-fit: contain;
}
</style>
