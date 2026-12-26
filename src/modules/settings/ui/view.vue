<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { useScrollRestoration } from '@/composables/use-scroll-restoration';
import {
  getScrollRestorationKey,
  useScrollRestorationStore,
} from '@/stores/runtime/scroll-restoration';
import { useSettingsStore } from '@/stores/runtime/settings';
import { computed, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { resetSettingsItemStaggerIndex } from '@/utils/settings-item-stagger';
import SettingsHeader from '@/modules/settings/ui/header.vue';

import AboutCategory from './categories/about/index.vue';
import AppearanceCategory from './categories/appearance/index.vue';
import ExperimentalCategory from './categories/experimental/index.vue';
import ExtensionsCategory from './categories/extensions/index.vue';
import GeneralCategory from './categories/general/index.vue';
import SearchCategory from './categories/search/index.vue';
import ShortcutsCategory from './categories/shortcuts/index.vue';
import StatsCategory from './categories/stats/index.vue';
import StorageCategory from './categories/storage/index.vue';
import TabsCategory from './categories/tabs/index.vue';

import { Button } from '@/components/ui/button';
import { DeleteIcon } from '@lucide/vue';

const settingsStore = useSettingsStore();
const scrollStore = useScrollRestorationStore();
const { t } = useI18n();
const scrollContainerRef = ref<HTMLElement | null>(null);
const scrollStateKey = computed(() => getScrollRestorationKey(
  'settings',
  scrollStore.getResetVersion('settings'),
  settingsStore.search ? 'search' : settingsStore.currentTab,
  'panel',
));

useScrollRestoration({
  stateKey: scrollStateKey,
  scrollContainerRef,
});

const currentTabLabel = computed(() => {
  const currentTab = settingsStore.tabs.find(tab => tab.name === settingsStore.currentTab);
  return currentTab?.label || '';
});

const categoryComponentMap: Record<string, unknown> = {
  about: AboutCategory,
  general: GeneralCategory,
  appearance: AppearanceCategory,
  experimental: ExperimentalCategory,
  search: SearchCategory,
  shortcuts: ShortcutsCategory,
  tabs: TabsCategory,
  stats: StatsCategory,
  storage: StorageCategory,
  extensions: ExtensionsCategory,
};

function getComponentForTab(tabName: string) {
  return categoryComponentMap[tabName];
}

watch(
  () => [settingsStore.search, settingsStore.currentTabSections] as const,
  () => {
    if (settingsStore.search) {
      resetSettingsItemStaggerIndex();
    }
  },
  { flush: 'pre' },
);
</script>

<template>
  <div class="settings-view">
    <div class="settings-view__header">
      <SettingsHeader v-if="!settingsStore.search && settingsStore.currentTab === 'about'" />
      <div
        v-else
        class="settings-view__title-section"
      >
        <div>
          <h2 class="settings-view__title">
            {{ settingsStore.search ? t('globalSearch.searchResults') : currentTabLabel }}
          </h2>
        </div>
        <Button
          v-if="settingsStore.search"
          variant="outline"
          class="settings-view__clear-search"
          @click="settingsStore.clearSearch"
        >
          {{ t('globalSearch.clearSearchField') }}
          <DeleteIcon :size="18" />
        </Button>
      </div>
    </div>

    <div
      ref="scrollContainerRef"
      class="settings-view__content"
    >
      <component
        v-if="!settingsStore.search && getComponentForTab(settingsStore.currentTab)"
        :is="getComponentForTab(settingsStore.currentTab)"
      />

      <template v-else-if="settingsStore.search">
        <component
          v-for="section in settingsStore.currentTabSections"
          :key="section.key"
          :is="section.component"
        />
      </template>
    </div>
  </div>
</template>

<style scoped>
.settings-view {
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  gap: 1rem;
}

.settings-view__header {
  padding-bottom: 1rem;
  border-bottom: 1px solid hsl(var(--border));
}

.settings-view__title-section {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}

.settings-view__title {
  margin: 0;
  color: hsl(var(--foreground));
  font-size: 1.5rem;
  font-weight: 600;
}

.settings-view__search-info {
  margin: 0;
  color: hsl(var(--muted-foreground));
  font-size: 0.875rem;
}

.settings-view__content {
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  padding-bottom: 12px;
  gap: 1rem;
  overflow-y: auto;
}
</style>
