<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, onMounted, provide, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import { useRouter } from 'vue-router';
import {
  BlocksIcon, HardDriveIcon, NetworkIcon, Trash2Icon, TrashIcon, UsbIcon,
} from '@lucide/vue';
import { useAppStore } from '@/stores/runtime/app';
import { useAppWindowStore } from '@/stores/runtime/app-window';
import { useExtensionsStore } from '@/stores/runtime/extensions';
import { useRecycleBinStore } from '@/stores/runtime/recycle-bin';
import {
  BUILTIN_NAVIGATION_PAGE_SHORTCUTS,
  useShortcutsStore,
} from '@/stores/runtime/shortcuts';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { openNavigatorPath, openNavigatorPathInNewTab, openRecycleBin } from '@/utils/open-navigator-directory';
import { isRecycleBinVirtualPath, RECYCLE_BIN_VIRTUAL_PATH } from '@/utils/virtual-path-constants';
import { useDrives } from '@/modules/home/composables';
import { DriveCard } from '@/modules/home/components';
import { getLucideIcon } from '@/utils/lucide-icons';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import { Button } from '@/components/ui/button';
import { ContextMenuShortcut } from '@/components/ui/context-menu';
import { CONTEXT_MENU_OPEN_COUNT_KEY } from '@/components/dir-entry-interactive';
import { formatKeybindingKeys } from '@/modules/extensions/api';
import { RecycleBinNavMenu } from '@/modules/recycle-bin';
import NavSidebarButton from './components/nav-sidebar-button.vue';
import QuickAccessPanel from './components/quick-access-panel.vue';
import UbuntuWslIcon from '@/components/icons/ubuntu-wsl-icon.vue';
import { useTextDirection } from '@/composables/use-text-direction';

const router = useRouter();
const appStore = useAppStore();
const appWindowStore = useAppWindowStore();
const extensionsStore = useExtensionsStore();
const recycleBinStore = useRecycleBinStore();
const shortcutsStore = useShortcutsStore();
const userSettingsStore = useUserSettingsStore();
const workspacesStore = useWorkspacesStore();
const { t } = useI18n();
const { drives } = useDrives();
const { inlineEndSide } = useTextDirection();

const quickAccessOnHover = computed(() => userSettingsStore.userSettings.quickAccessOnHover);
const windowDragRegion = computed(() => (appWindowStore.isMainWindowFullscreen ? 'false' : ''));

const quickAccessContextMenuOpenCount = ref(0);
provide(CONTEXT_MENU_OPEN_COUNT_KEY, quickAccessContextMenuOpenCount);

const quickAccessHoverOpen = ref(false);
const quickAccessReorderOpen = ref(false);
const quickAccessTooltipOpen = computed(() =>
  quickAccessHoverOpen.value
  || quickAccessContextMenuOpenCount.value > 0
  || quickAccessReorderOpen.value,
);

function handleQuickAccessTooltipOpenChange(value: boolean) {
  quickAccessHoverOpen.value = value;
}

function handleQuickAccessReorderStart() {
  quickAccessReorderOpen.value = true;
}

function handleQuickAccessReorderEnd() {
  quickAccessHoverOpen.value = true;
  quickAccessReorderOpen.value = false;
}

onMounted(recycleBinStore.trackIsEmpty);

const isRecycleBinActive = computed(() =>
  router.currentRoute.value.name === 'navigator'
  && isRecycleBinVirtualPath(workspacesStore.currentTab?.path ?? ''));

function isDashboardPage(item: { name?: unknown }) {
  return item.name === 'dashboard';
}

const sortedExtensionPages = computed(() => {
  return [...extensionsStore.sidebarPages].sort((a, b) => {
    const orderA = a.page.order ?? 0;
    const orderB = b.page.order ?? 0;
    return orderA - orderB;
  });
});

function isExtensionPageActive(pageId: string) {
  return router.currentRoute.value.name === 'extension-page'
    && router.currentRoute.value.params.fullPageId === pageId;
}

function openExtensionPage(pageId: string) {
  router.push({
    name: 'extension-page',
    params: { fullPageId: pageId },
  });
}

function getPageShortcutLabel(routeName: unknown): string {
  const shortcut = BUILTIN_NAVIGATION_PAGE_SHORTCUTS.find(
    item => item.routeName === routeName,
  );

  return shortcut ? shortcutsStore.getShortcutLabel(shortcut.id) : '';
}

function getPageButtonProps(page: typeof appStore.pages[number]) {
  return {
    icon: page.icon,
    title: page.title,
    shortcut: getPageShortcutLabel(page.name),
    isActive: page.name === router.currentRoute.value.name && !isRecycleBinActive.value,
    value: page.name,
  };
}

function getExtensionPageShortcutLabel(pageId: string): string {
  const keybinding = extensionsStore.getSidebarPageKeybinding(pageId);
  return keybinding?.keys?.key ? formatKeybindingKeys(keybinding.keys) : '';
}

function openDrive(path: string) {
  openNavigatorPath(router, path);
}

function handlePathMouseDown(event: MouseEvent, path: string) {
  if (event.button !== 1) {
    return;
  }

  event.preventDefault();
  event.stopPropagation();
  openNavigatorPathInNewTab(router, path);
}

function getDriveIcon(drive: {
  drive_type: string;
  is_removable: boolean;
}) {
  if (drive.drive_type === 'Network') {
    return NetworkIcon;
  }

  return drive.is_removable ? UsbIcon : HardDriveIcon;
}
</script>

<template>
  <div
    class="nav-sidebar"
    data-e2e-root="nav-sidebar"
  >
    <div
      class="nav-sidebar-header"
      :data-tauri-drag-region="windowDragRegion"
    >
      <div class="nav-sidebar-header-logo">
        <img
          :data-tauri-drag-region="windowDragRegion"
          src="@/assets/icons/logo-32x32.png"
          width="20"
          height="20"
        >
      </div>
    </div>

    <div class="nav-sidebar-items">
      <template
        v-for="(item, index) in appStore.pages"
        :key="index"
      >
        <Tooltip
          v-if="isDashboardPage(item) && quickAccessOnHover"
          :open="quickAccessTooltipOpen"
          @update:open="handleQuickAccessTooltipOpenChange"
        >
          <TooltipTrigger as-child>
            <Button
              class="nav-sidebar-item"
              size="icon"
              :value="item.name"
              :is-active="item.name === router.currentRoute.value.name"
              @click="router.push({ name: item.name })"
            >
              <component
                :is="item.icon"
                :size="18"
                class="nav-sidebar-item-icon"
              />
            </Button>
          </TooltipTrigger>
          <TooltipContent
            :side="inlineEndSide"
            align="start"
            :side-offset="12"
            :collision-padding="6"
            class="nav-sidebar__quick-access-tooltip"
          >
            <div class="nav-sidebar__quick-access-title">
              <div class="nav-sidebar__tooltip-row">
                <span>{{ item.title }}</span>
                <ContextMenuShortcut v-if="getPageShortcutLabel(item.name)">
                  {{ getPageShortcutLabel(item.name) }}
                </ContextMenuShortcut>
              </div>
            </div>
            <QuickAccessPanel
              @drag-start="handleQuickAccessReorderStart"
              @drag-end="handleQuickAccessReorderEnd"
            />
          </TooltipContent>
        </Tooltip>
        <NavSidebarButton
          v-else
          v-bind="getPageButtonProps(item)"
          @click="router.push({ name: item.name })"
        />
      </template>

      <RecycleBinNavMenu>
        <NavSidebarButton
          :icon="recycleBinStore.isEmpty ? TrashIcon : Trash2Icon"
          :title="t('recycleBin.title')"
          :shortcut="shortcutsStore.getShortcutLabel('openRecycleBin')"
          :is-active="isRecycleBinActive"
          @click="openRecycleBin(router)"
          @mousedown="handlePathMouseDown($event, RECYCLE_BIN_VIRTUAL_PATH)"
        />
      </RecycleBinNavMenu>

      <NavSidebarButton
        v-for="registration in sortedExtensionPages"
        :key="registration.page.id"
        :icon="getLucideIcon(registration.page.icon) ?? BlocksIcon"
        :title="registration.page.title"
        :shortcut="getExtensionPageShortcutLabel(registration.page.id)"
        :is-active="isExtensionPageActive(registration.page.id)"
        @click="openExtensionPage(registration.page.id)"
      />
    </div>

    <div class="nav-sidebar-spacer" />

    <div class="nav-sidebar-drives">
      <Tooltip
        v-for="drive in drives"
        :key="drive.path"
      >
        <TooltipTrigger as-child>
          <Button
            class="nav-sidebar-drive"
            size="icon"
            @click="openDrive(drive.path)"
            @mousedown="handlePathMouseDown($event, drive.path)"
          >
            <UbuntuWslIcon
              v-if="drive.drive_type === 'WSL'"
              :size="16"
              class="nav-sidebar-drive-icon"
            />
            <component
              v-else
              :is="getDriveIcon(drive)"
              :size="16"
              class="nav-sidebar-drive-icon"
            />
          </Button>
        </TooltipTrigger>
        <TooltipContent
          :side="inlineEndSide"
          :side-offset="12"
          :collision-padding="6"
          class="nav-sidebar-drive-tooltip"
        >
          <DriveCard :drive="drive" />
        </TooltipContent>
      </Tooltip>
    </div>
  </div>
</template>

<style scoped>
.nav-sidebar {
  z-index: 10;
  display: flex;
  width: var(--nav-sidebar-width);
  height: calc(100vh - 12px);
  flex-direction: column;
  border-radius: var(--radius-sm);
  margin: 6px;
  background-color: hsl(var(--background-2));
}

.nav-sidebar-header {
  display: flex;
  height: var(--window-toolbar-height);
  height: 40px;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
  margin-bottom: 12px;
  background-color: hsl(var(--background-2));
}

.nav-sidebar-items {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 4px;
  gap: 12px;
}

.nav-sidebar-spacer {
  flex: 1;
}

.nav-sidebar-drives {
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
  align-items: center;
  padding: 4px;
  padding-bottom: 12px;
  gap: 8px;
}

.nav-sidebar-drive {
  display: flex;
  width: 24px;
  height: 24px;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
  background-color: transparent;
  cursor: pointer;
}

.nav-sidebar-drive:hover {
  background-color: hsl(var(--foreground) / 3%);
}

.nav-sidebar-drive-icon {
  color: hsl(var(--muted-foreground));
  stroke: hsl(var(--muted-foreground));
}

.nav-sidebar-drive:hover .nav-sidebar-drive-icon {
  color: hsl(var(--foreground));
  stroke: hsl(var(--foreground));
}

</style>

<style>
.nav-sidebar-item {
  display: flex;
  width: 28px;
  height: 28px;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-sm);
  background-color: transparent;
  cursor: pointer;
}

.nav-sidebar-item:hover {
  background-color: hsl(var(--foreground) / 3%);
}

.nav-sidebar-item[is-active="true"] {
  background-color: hsl(var(--foreground) / 5%);
}

.nav-sidebar-item-icon {
  stroke: hsl(var(--icon));
}

.nav-sidebar-item[is-active="true"] .nav-sidebar-item-icon {
  stroke: hsl(var(--primary));
}

.sigma-ui-tooltip-content.nav-sidebar__quick-access-tooltip {
  overflow: visible;
  padding: 0;
  border: 1px solid hsl(var(--border) / 50%);
  margin-top: 0;
}

.nav-sidebar__quick-access-title {
  padding: 8px 10px;
  border-bottom: 1px solid hsl(var(--border) / 50%);
}

.nav-sidebar-drive-tooltip {
  padding: 0;
  border: none;
  background: transparent;
}

.nav-sidebar__tooltip-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.nav-sidebar-drive-tooltip .drive-card {
  min-width: 260px;
}
</style>
