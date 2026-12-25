<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, onUnmounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { Switch } from '@/components/ui/switch';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectItemText,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { Collapsible, CollapsibleContent } from '@/components/ui/collapsible';
import {
  ArrowUpDownIcon,
  BookmarkIcon,
  CheckIcon,
  EyeIcon,
  LayersIcon,
  LayoutGridIcon,
  ListIcon,
  RotateCcwIcon,
} from '@lucide/vue';
import { useNavigatorFolderSettings } from '@/modules/navigator/composables/use-navigator-folder-settings';
import { persistNavigatorOptions } from '@/modules/navigator/utils/persist-navigator-folder-settings';
import type { NavigatorFolderSettingsPatch } from '@/modules/navigator/utils/resolve-navigator-folder-settings';
import NavigatorOptionsPopover from '@/modules/navigator/components/navigator-toolbar-actions/navigator-options-popover.vue';
import NavigatorLayoutSortControls from '@/modules/navigator/components/navigator-toolbar-actions/navigator-layout-sort-controls.vue';
import { isNavigatorGrouping } from '@/types/user-settings';
import { NAVIGATOR_GROUPING_OPTIONS } from '@/modules/navigator/utils/navigator-grouping-options';
import { canonicalizePath } from '@/utils/normalize-path';
import { isRecycleBinVirtualPath } from '@/utils/virtual-path-constants';

type LayoutType = 'list' | 'grid';

const props = defineProps<{
  path: string;
}>();

const { t } = useI18n();
const {
  applied,
  clearFolderSettings,
  hasFolderSettings,
} = useNavigatorFolderSettings(() => props.path);
const canEditFolder = computed(() => Boolean(canonicalizePath(props.path)));
const currentLayout = computed(() => applied.value.layout);
const showHiddenFiles = computed(() => applied.value.showHiddenFiles);
const grouping = computed(() => applied.value.grouping);
const groupingOptions = computed(() => NAVIGATOR_GROUPING_OPTIONS.map(option => ({
  value: option.value,
  label: t(option.labelKey),
})));
const defaultSaved = ref(false);
const SAVED_CONFIRMATION_MS = 1500;
let savedConfirmationTimer = 0;

function clearSavedConfirmationTimer() {
  window.clearTimeout(savedConfirmationTimer);
  savedConfirmationTimer = 0;
}

function scheduleOverrideNoticeDismiss() {
  clearSavedConfirmationTimer();
  savedConfirmationTimer = window.setTimeout(() => {
    savedConfirmationTimer = 0;
    defaultSaved.value = false;
  }, SAVED_CONFIRMATION_MS);
}

watch(hasFolderSettings, (hasOverride) => {
  if (!hasOverride) {
    return;
  }

  clearSavedConfirmationTimer();
  defaultSaved.value = false;
});

onUnmounted(() => {
  clearSavedConfirmationTimer();
});

async function persistFolderPatch(patch: NavigatorFolderSettingsPatch) {
  if (!canonicalizePath(props.path)) {
    return;
  }

  await persistNavigatorOptions({ folder: props.path }, patch);
}

async function handleLayoutChange(value: string | number) {
  if (value !== 'list' && value !== 'grid') {
    return;
  }

  await setLayout(value);
}

async function setLayout(layoutName: LayoutType) {
  await persistFolderPatch({ layout: layoutName });
}

async function handleGroupingChange(value: unknown) {
  if (!isNavigatorGrouping(value)) {
    return;
  }

  await persistFolderPatch({ grouping: value });
}

async function handleToggleHiddenFiles(checked: boolean) {
  await persistFolderPatch({ showHiddenFiles: checked });
}

async function handleSetAsDefault() {
  if (defaultSaved.value) {
    return;
  }

  clearSavedConfirmationTimer();
  defaultSaved.value = true;

  await persistNavigatorOptions('global', applied.value);
  await clearFolderSettings();

  if (!defaultSaved.value) {
    return;
  }

  scheduleOverrideNoticeDismiss();
}

async function handleUseGlobalSettings() {
  if (defaultSaved.value) {
    return;
  }

  clearSavedConfirmationTimer();
  defaultSaved.value = false;
  await clearFolderSettings();
}
</script>

<template>
  <NavigatorOptionsPopover
    v-if="canEditFolder"
    class="file-browser-pane-options-menu__button"
    :title="t('navigator.folderOptions.title')"
  >
    <template #icon>
      <LayoutGridIcon
        :size="16"
        class="file-browser-pane-options-menu__icon"
      />
    </template>
    <Tabs
      :model-value="currentLayout"
      @update:model-value="handleLayoutChange"
    >
      <TabsList
        class="navigator-options-popover__segments"
        :aria-label="t('navigator.layout')"
      >
        <TabsTrigger value="list">
          <ListIcon :size="16" />
          {{ t('common.list') }}
        </TabsTrigger>
        <TabsTrigger value="grid">
          <LayoutGridIcon :size="16" />
          {{ t('common.grid') }}
        </TabsTrigger>
      </TabsList>
    </Tabs>
    <div class="navigator-options-popover__group">
      <div class="navigator-options-popover__row">
        <span class="navigator-options-popover__label">
          <ArrowUpDownIcon
            :size="16"
            class="navigator-options-popover__label-icon"
          />
          {{ t('navigator.sorting') }}
        </span>
        <NavigatorLayoutSortControls
          class="navigator-options-popover__control"
          :sort-layout="currentLayout"
          :sort-source="applied"
          :path="props.path"
          @persist="persistFolderPatch"
        />
      </div>
      <div class="navigator-options-popover__row">
        <span class="navigator-options-popover__label">
          <LayersIcon
            :size="16"
            class="navigator-options-popover__label-icon"
          />
          {{ t('navigator.grouping.title') }}
        </span>
        <Select
          :model-value="grouping"
          @update:model-value="handleGroupingChange"
        >
          <SelectTrigger
            class="navigator-options-popover__select navigator-options-popover__control"
            :aria-label="t('navigator.grouping.title')"
          >
            <SelectValue>
              {{ groupingOptions.find(option => option.value === grouping)?.label }}
            </SelectValue>
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="option in groupingOptions"
              :key="option.value"
              :value="option.value"
            >
              <SelectItemText>{{ option.label }}</SelectItemText>
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
      <label class="navigator-options-popover__row">
        <span class="navigator-options-popover__label">
          <EyeIcon
            :size="16"
            class="navigator-options-popover__label-icon"
          />
          {{ t('filter.showHiddenItems') }}
        </span>
        <Switch
          class="navigator-options-popover__switch"
          :model-value="showHiddenFiles"
          @update:model-value="handleToggleHiddenFiles"
        />
      </label>
    </div>
    <Collapsible
      class="file-browser-pane-options-menu__override-section"
      :open="hasFolderSettings || defaultSaved"
    >
      <CollapsibleContent>
        <div class="file-browser-pane-options-menu__override">
          <p class="file-browser-pane-options-menu__note">
            {{ t('navigator.folderOptions.overridesDefaults') }}
          </p>
          <button
            v-if="!isRecycleBinVirtualPath(props.path)"
            type="button"
            class="file-browser-pane-options-menu__action"
            @click="handleSetAsDefault"
          >
            <span class="file-browser-pane-options-menu__action-swap">
              <span
                class="file-browser-pane-options-menu__action-face"
                :class="{ 'is-hidden': defaultSaved }"
              >
                <BookmarkIcon
                  :size="16"
                  class="file-browser-pane-options-menu__action-icon"
                />
                {{ t('navigator.folderOptions.setAsDefault') }}
              </span>
              <span
                class="file-browser-pane-options-menu__action-face file-browser-pane-options-menu__action-face--saved"
                :class="{ 'is-hidden': !defaultSaved }"
              >
                <CheckIcon
                  :size="16"
                  class="file-browser-pane-options-menu__action-icon"
                />
                {{ t('navigator.folderOptions.savedAsDefault') }}
              </span>
            </span>
          </button>
          <div
            class="file-browser-pane-options-menu__reset"
            :class="{ 'is-collapsed': defaultSaved }"
          >
            <div class="file-browser-pane-options-menu__reset-clip">
              <button
                type="button"
                class="file-browser-pane-options-menu__action"
                :disabled="defaultSaved"
                @click="handleUseGlobalSettings"
              >
                <RotateCcwIcon
                  :size="16"
                  class="file-browser-pane-options-menu__action-icon"
                />
                {{ t('navigator.folderOptions.resetToDefaults') }}
              </button>
            </div>
          </div>
        </div>
      </CollapsibleContent>
    </Collapsible>
  </NavigatorOptionsPopover>
</template>

<style scoped>
:global(.file-browser-pane-options-menu__button.sigma-ui-button) {
  width: 36px;
  height: 36px;
}

.file-browser-pane-options-menu__icon {
  stroke: hsl(var(--foreground) / 70%);
}

.file-browser-pane-options-menu__override-section {
  margin: -12px -12px 0;
}

.file-browser-pane-options-menu__override {
  display: flex;
  flex-direction: column;
  padding: 10px 4px 0;
  border-top: 1px solid hsl(var(--border));
  margin-top: 12px;
}

.file-browser-pane-options-menu__action-swap {
  display: grid;
  width: 100%;
}

.file-browser-pane-options-menu__action-face {
  display: flex;
  align-items: center;
  font-size: 13px;
  gap: 8px;
  grid-area: 1 / 1;
  opacity: 1;
  transition: opacity var(--motion-standard) var(--motion-ease);
}

.file-browser-pane-options-menu__action-face.is-hidden {
  opacity: 0;
  pointer-events: none;
}

.file-browser-pane-options-menu__action-face--saved .file-browser-pane-options-menu__action-icon {
  color: hsl(var(--primary));
}

.file-browser-pane-options-menu__note {
  padding: 0 8px 4px;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  line-height: 1.4;
}

.file-browser-pane-options-menu__reset {
  display: grid;
  overflow: hidden;
  grid-template-rows: 1fr;
  opacity: 1;
  transition: grid-template-rows var(--motion-layout) var(--motion-ease), opacity var(--motion-standard) var(--motion-ease);
}

.file-browser-pane-options-menu__reset.is-collapsed {
  grid-template-rows: 0fr;
  opacity: 0;
  pointer-events: none;
}

.file-browser-pane-options-menu__reset-clip {
  overflow: hidden;
  min-height: 0;
}

.file-browser-pane-options-menu__action {
  display: flex;
  width: 100%;
  min-height: 32px;
  align-items: center;
  padding: 4px 8px;
  border-radius: var(--radius-sm);
  color: hsl(var(--foreground));
  font-size: 13px;
  gap: 8px;
  text-align: start;
  transition: background-color var(--motion-quick) var(--motion-ease);
}

.file-browser-pane-options-menu__action:hover {
  background-color: hsl(var(--foreground) / 6%);
}

.file-browser-pane-options-menu__action:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: -2px;
}

.file-browser-pane-options-menu__action-icon {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
}
</style>
