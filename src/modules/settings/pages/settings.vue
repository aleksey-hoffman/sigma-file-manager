<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, onMounted, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import SettingsHeader from '@/modules/settings/ui/header.vue';
import SettingsContent from '@/modules/settings/ui/content.vue';
import SettingsSearch from '@/modules/settings/ui/search.vue';
import SettingsActions from '@/modules/settings/ui/actions.vue';
import { usePageLayoutScrollRestoration } from '@/composables/use-page-layout-scroll-restoration';
import { PageDefaultLayout } from '@/layouts';
import { useSettingsStore } from '@/stores/runtime/settings';
import {
  getScrollRestorationKey,
  useScrollRestorationStore,
} from '@/stores/runtime/scroll-restoration';

const { t } = useI18n();
const settingsStore = useSettingsStore();
const scrollStore = useScrollRestorationStore();

const settingsScrollKey = computed(() => getScrollRestorationKey(
  scrollStore.getResetVersion('settings'),
  settingsStore.search ? 'search' : settingsStore.currentTab,
));
const { pageLayoutRef } = usePageLayoutScrollRestoration({
  pageKey: 'settings',
  activeTab: settingsScrollKey,
});

onMounted(() => {
  settingsStore.init();
});

watch(
  () => settingsStore.currentTab,
  (currentTab, previousTab) => {
    if (previousTab && currentTab !== previousTab) {
      scrollStore.resetScrollNamespace('settings');
    }
  },
);
</script>

<template>
  <PageDefaultLayout
    ref="pageLayoutRef"
    class="settings-page"
    :title="t('pages.settings')"
  >
    <SettingsActions />
    <SettingsSearch />
    <SettingsHeader v-if="!settingsStore.search" />
    <SettingsContent />
  </PageDefaultLayout>
</template>

<style scoped>
.settings-page {
  color: hsl(var(--foreground));
}
</style>
