<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { ExternalLinkIcon, FolderGit2Icon, MessageSquareTextIcon } from '@lucide/vue';
import { openUrl } from '@tauri-apps/plugin-opener';
import externalLinks from '@/data/external-links';
import SettingsItem from '@/modules/settings/ui/item.vue';
import { useSettingsStore } from '@/stores/runtime/settings';
import { resetSettingsItemStaggerIndex } from '@/utils/settings-item-stagger';

resetSettingsItemStaggerIndex();

const { t } = useI18n();
const settingsStore = useSettingsStore();

const categorySections = computed(() => settingsStore.getSectionsForCategory('about'));

const projectLinks = [
  {
    labelKey: 'settings.actions.projectPage',
    icon: FolderGit2Icon,
    url: externalLinks.githubRepoLink,
  },
  {
    labelKey: 'settings.actions.requestsIssues',
    icon: MessageSquareTextIcon,
    url: externalLinks.githubIssuesLink,
  },
];
</script>

<template>
  <div class="settings-category">
    <component
      :is="section.component"
      v-for="section in categorySections"
      :key="section.key"
    />
    <SettingsItem
      v-for="link in projectLinks"
      :key="link.url"
      compact
      class="about-link"
      :title="t(link.labelKey)"
      :icon="link.icon"
    >
      <button
        type="button"
        class="about-link__button"
        :aria-label="t(link.labelKey)"
        @click="openUrl(link.url)"
      >
        <ExternalLinkIcon :size="18" />
      </button>
    </SettingsItem>
  </div>
</template>

<style scoped>
.settings-category {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.about-link {
  position: relative;
  transition: background-color var(--motion-quick) var(--motion-ease);
}

.about-link:hover {
  background-color: hsl(var(--secondary));
}

.about-link:has(:focus-visible) {
  border-color: hsl(var(--ring));
}

.about-link__button {
  display: flex;
  color: hsl(var(--icon));
  cursor: pointer;
}

.about-link__button::after {
  position: absolute;
  content: '';
  inset: 0;
}
</style>
