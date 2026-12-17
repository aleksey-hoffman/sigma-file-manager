<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { motion } from '@/utils/motion';
import {
  ref, onBeforeUnmount, onMounted, computed, watch, nextTick,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { Tab, TabDraggable } from '.';
import { Button } from '@/components/ui/button';
import {
  Tooltip,
  TooltipTrigger,
  TooltipContent,
} from '@/components/ui/tooltip';
import { ContextMenuShortcut } from '@/components/ui/context-menu';
import { useWorkspacesStore } from '@/stores/storage/workspaces';
import { useShortcutsStore } from '@/stores/runtime/shortcuts';
import { useUserDirectories } from '@/modules/home/composables/use-user-directories';
import { useHorizontalScrollFade } from '@/composables/use-horizontal-scroll-fade';
import { getScrollLeftToRevealInFadedContainer } from '@/composables/get-scroll-left-to-reveal-in-faded-container';
import type { Tab as TabType, TabGroup } from '@/types/workspaces';
import { PlusIcon } from '@lucide/vue';

const { t } = useI18n();

const props = withDefaults(defineProps<{
  teleportTarget?: string;
  compact?: boolean;
}>(), {
  teleportTarget: '.window-toolbar-primary-teleport-target',
  compact: false,
});

const workspacesStore = useWorkspacesStore();
const shortcutsStore = useShortcutsStore();
const { userDirectories } = useUserDirectories();

const tabGroupCount = computed(() => workspacesStore.currentWorkspace?.tabGroups?.length ?? 0);
const lastTabId = computed(() => workspacesStore.currentWorkspace?.tabGroups?.at(-1)?.at(-1)?.id);
const teleportDisabled = computed(() => !props.teleportTarget);
const teleportTo = computed(() => props.teleportTarget || 'body');
const { openNewTabGroup, closeTabGroup, setTabs } = workspacesStore;

const previewEnabled = ref(true);
const scrollContainerRef = ref<HTMLElement | null>(null);
const scrollContentRef = ref<HTMLElement | null>(null);
let scrollDisableTimeoutId: number | null = null;
const { fadeWidth, scrollFadeClass, scrollFadeStyle, updateScrollFade } = useHorizontalScrollFade(scrollContainerRef, {
  scrollContentRef,
});

watch([tabGroupCount, lastTabId], ([newCount, newLastTabId], [previousCount, previousLastTabId]) => {
  nextTick(() => {
    if (newCount > previousCount && newLastTabId !== previousLastTabId) {
      scrollTabBarToEnd();
      return;
    }

    updateScrollFade();
  });
});

watch(
  [
    () => workspacesStore.currentTabGroup?.[0]?.id,
    () => workspacesStore.currentTabGroup?.length,
  ],
  ([currentTabId]) => {
    if (!currentTabId) {
      return;
    }

    scrollSelectedTabGroupIntoView();
  },
);

function handleScrollActivity() {
  previewEnabled.value = false;

  if (scrollDisableTimeoutId !== null) {
    clearTimeout(scrollDisableTimeoutId);
  }

  scrollDisableTimeoutId = window.setTimeout(() => {
    previewEnabled.value = true;
  }, 200);
}

function handleWheel(event: WheelEvent) {
  const container = scrollContainerRef.value;
  if (!container) return;
  container.scrollLeft += event.deltaY || event.deltaX || 0;
  handleScrollActivity();
}

function onScroll() {
  handleScrollActivity();
  updateScrollFade();
}

function scrollTabBarToEnd() {
  nextTick(() => {
    const container = scrollContainerRef.value;
    if (!container) return;

    container.scrollTo({
      left: container.scrollWidth - container.clientWidth,
      behavior: motion.value.layout ? 'smooth' : 'instant',
    });

    updateScrollFade();
  });
}

function scrollSelectedTabGroupIntoView() {
  nextTick(() => {
    const container = scrollContainerRef.value;
    const selectedTab = container?.querySelector('.tab[is-active="true"]');

    if (!container || !(selectedTab instanceof HTMLElement)) {
      return;
    }

    const elementOffsetLeft = selectedTab.getBoundingClientRect().left
      - container.getBoundingClientRect().left
      + container.scrollLeft;

    container.scrollTo({
      left: getScrollLeftToRevealInFadedContainer({
        containerScrollLeft: container.scrollLeft,
        containerClientWidth: container.clientWidth,
        containerScrollWidth: container.scrollWidth,
        elementOffsetLeft,
        elementWidth: selectedTab.offsetWidth,
        fadeWidth,
      }),
      behavior: 'instant',
    });

    updateScrollFade();
  });
}

onMounted(() => {
  scrollSelectedTabGroupIntoView();
});

onBeforeUnmount(() => {
  if (scrollDisableTimeoutId !== null) {
    clearTimeout(scrollDisableTimeoutId);
  }
});
</script>

<template>
  <Teleport
    :to="teleportTo"
    :disabled="teleportDisabled"
  >
    <div
      class="tab-bar animate-sigma-ui-fade-in"
      :class="{ 'tab-bar--compact': compact }"
    >
      <div
        ref="scrollContainerRef"
        class="tab-bar__base-container"
        :class="scrollFadeClass"
        :style="scrollFadeStyle"
        @wheel.prevent="handleWheel"
        @scroll="onScroll"
      >
        <div
          ref="scrollContentRef"
          class="tab-bar__base"
        >
          <TabDraggable
            :items="workspacesStore.currentWorkspace?.tabGroups || []"
            :draggable-bg-color-var="'window-toolbar-color'"
            parent-selector=".tab-bar"
            @set="setTabs($event as TabGroup[])"
            @drag-start="previewEnabled = false"
            @drag-end="previewEnabled = true"
          >
            <template #item="{ item }">
              <Tab
                :tab-group="(item as TabType[])"
                :preview-enabled="previewEnabled"
                :user-directories="userDirectories"
                @close-tab="closeTabGroup($event)"
              />
            </template>
          </TabDraggable>
        </div>
      </div>

      <Tooltip>
        <TooltipTrigger as-child>
          <Button
            class="tab-bar__add-tab-button"
            variant="ghost"
            size="xs"
            @click="openNewTabGroup()"
          >
            <PlusIcon :size="14" />
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          <div class="tab-bar__tooltip">
            <div class="tab-bar__tooltip-row">
              {{ t('tabs.newTab') }}
              <ContextMenuShortcut>{{ shortcutsStore.getShortcutLabel('openNewTab') }}</ContextMenuShortcut>
            </div>
            <div class="tab-bar__tooltip-row">
              {{ t('shortcuts.duplicateCurrentTab') }}
              <ContextMenuShortcut>{{ shortcutsStore.getShortcutLabel('duplicateCurrentTab') }}</ContextMenuShortcut>
            </div>
          </div>
        </TooltipContent>
      </Tooltip>
    </div>
  </Teleport>
</template>

<style>
.tab-bar,
.tab-bar * {
  -webkit-app-region: no-drag;
}

.tab-bar {
  display: flex;
  max-width: 100%;
  height: 100%;
  align-items: center;
  gap: 4px;
}

.tab-bar__base-container {
  display: flex;
  overflow: auto;
  align-items: center;
  scrollbar-width: none;
}

.tab-bar__base {
  display: flex;
  width: fit-content;
  height: calc(var(--window-toolbar-height) - 4px);
  align-items: center;
  justify-content: center;
}

.tab-bar__add-tab-button {
  color: hsl(var(--muted-foreground));
}

.tab-bar__tooltip {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.tab-bar__tooltip-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.tab-bar--compact {
  width: 100%;
  height: var(--window-toolbar-height);
  padding: 0;
}

.tab-bar--compact .tab-bar__base-container {
  overflow: auto hidden;
  min-width: 0;
  flex: 1;
}
</style>
