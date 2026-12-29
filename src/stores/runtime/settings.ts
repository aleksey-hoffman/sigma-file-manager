// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import {
  ref,
  computed,
  shallowRef,
  markRaw,
  type Component,
} from 'vue';
import { i18n } from '@/localization';
import { formatKeybindingKeys } from '@/modules/extensions/api';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import { usePlatformStore } from '@/stores/runtime/platform';
import {
  formatShortcutKeys,
  useShortcutsStore,
} from '@/stores/runtime/shortcuts';
import { useGlobalShortcutsStore } from '@/stores/runtime/global-shortcuts';
import { useExtensionsStore } from '@/stores/runtime/extensions';
import {
  filterSettingsSections,
  globalSearchSectionMatchesSearch,
  shortcutSearchItemMatches,
} from '@/modules/settings/utils/settings-search';

export interface SettingsSection {
  key: string;
  titleKey: string;
  tags: string;
  component: Component;
  category: string;
}

export interface SettingsTab {
  name: string;
  labelKey: string;
}

const WINDOWS_ONLY_SECTION_KEYS = new Set(['defaultFileManager', 'fileDialog', 'shellExtensions']);

const settingsTabs: SettingsTab[] = [
  {
    name: 'about',
    labelKey: 'settings.categories.about',
  },
  {
    name: 'general',
    labelKey: 'settings.categories.general',
  },
  {
    name: 'appearance',
    labelKey: 'settings.categories.appearance',
  },
  {
    name: 'shortcuts',
    labelKey: 'settings.categories.shortcuts',
  },
  {
    name: 'tabs',
    labelKey: 'settings.categories.tabs',
  },
  {
    name: 'search',
    labelKey: 'settings.categories.search',
  },
  {
    name: 'storage',
    labelKey: 'settings.categories.storage',
  },
  {
    name: 'extensions',
    labelKey: 'settings.categories.extensions',
  },
  {
    name: 'stats',
    labelKey: 'settings.categories.stats',
  },
  {
    name: 'experimental',
    labelKey: 'settings.categories.experimental',
  },
];

function normalizeSettingsTabName(tabName: string): string {
  return settingsTabs.some(tab => tab.name === tabName) ? tabName : 'general';
}

function getExtensionCommandSearchTitles(extensionId: string, commandId: string): string[] {
  const extensionsStore = useExtensionsStore();
  const titles = [commandId];
  const command = extensionsStore.commands.find(registeredCommand => registeredCommand.command.id === commandId);

  if (command?.command.title) {
    titles.push(command.command.title);
  }

  const contextMenuItem = extensionsStore.contextMenuItems.find(
    item => item.extensionId === extensionId && item.item.id === commandId,
  );

  if (contextMenuItem?.item.title) {
    titles.push(contextMenuItem.item.title);
  }

  return titles;
}

function shortcutsSectionMatchesSearch(searchTerm: string): boolean {
  const shortcutsStore = useShortcutsStore();
  const globalShortcutsStore = useGlobalShortcutsStore();
  const extensionsStore = useExtensionsStore();

  const appShortcutMatches = shortcutsStore.definitions.some(definition =>
    shortcutSearchItemMatches({
      labelKey: definition.labelKey,
      combinations: [shortcutsStore.getShortcutBindingLabel(definition)],
    }, searchTerm),
  );

  if (appShortcutMatches) {
    return true;
  }

  const globalShortcutMatches = globalShortcutsStore.definitions.some(definition =>
    shortcutSearchItemMatches({
      labelKey: definition.labelKey,
      combinations: [globalShortcutsStore.getShortcutLabel(definition.id)],
    }, searchTerm),
  );

  if (globalShortcutMatches) {
    return true;
  }

  const extensionLocalMatches = extensionsStore.keybindings.some(keybinding =>
    shortcutSearchItemMatches({
      titles: getExtensionCommandSearchTitles(keybinding.extensionId, keybinding.commandId),
      combinations: [
        formatKeybindingKeys(keybinding.keys),
        formatShortcutKeys(keybinding.keys),
      ],
    }, searchTerm),
  );

  if (extensionLocalMatches) {
    return true;
  }

  return globalShortcutsStore.extensionDefinitions.some(shortcut =>
    shortcutSearchItemMatches({
      titles: [shortcut.commandTitle],
      combinations: [
        formatKeybindingKeys(shortcut.keys),
        formatShortcutKeys(shortcut.keys),
      ],
    }, searchTerm),
  );
}

export const useSettingsStore = defineStore('settings', () => {
  const userSettingsStore = useUserSettingsStore();
  const platformStore = usePlatformStore();

  const currentTab = computed({
    get: () => normalizeSettingsTabName(userSettingsStore.userSettings.settingsCurrentTab),
    set: (value: string) => {
      const normalizedValue = normalizeSettingsTabName(value);
      userSettingsStore.userSettings.settingsCurrentTab = normalizedValue;
      userSettingsStore.setUserSettingsStorage('settingsCurrentTab', normalizedValue);
    },
  });

  const search = ref<string>('');
  const allSections = shallowRef<SettingsSection[]>([]);
  const isInitialized = ref(false);

  const sections = computed(() => allSections.value.filter(
    section => !WINDOWS_ONLY_SECTION_KEYS.has(section.key) || platformStore.isWindows,
  ));
  const tabs = computed(() =>
    settingsTabs
      .filter(tab =>
        tab.name !== 'experimental'
        || sections.value.some(section => section.category === 'experimental'),
      )
      .map(tab => ({
        name: tab.name,
        label: i18n.global.t(tab.labelKey),
      })),
  );

  async function init() {
    if (isInitialized.value) return;

    const [
      { default: LanguageSection },
      { default: DateTimeSection },
      { default: WindowScalingSection },
      { default: StartupSection },
      { default: StartupPageSection },
      { default: WindowCloseSection },
      { default: TransfersSection },
      { default: PerformanceSection },
      { default: FileViewSection },
      { default: DefaultTerminalSection },
      { default: ShellExtensionsSection },
      { default: ThemeSection },
      { default: AnimationsSection },
      { default: HomePageMediaBannerSection },
      { default: DriveCardSection },
      { default: VisualEffectsSection },
      { default: VisualFiltersSection },
      { default: SystemIconsSection },
      { default: ShowHiddenItemsSection },
      { default: GroupingSection },
      { default: FontsSection },
      { default: DropdownFocusSection },
      { default: QuickAccessHoverSection },
      { default: TooltipsSection },
      { default: ClipboardSection },
      { default: InfoPanelSection },
      { default: GlobalSearchSection },
      { default: ShortcutsSection },
      { default: UserDataSection },
      { default: DriveDetectionSection },
      { default: AutoplaySection },
      { default: StartupTabsSection },
      { default: LastTabCloseBehaviorSection },
      { default: DefaultDirectorySection },
      { default: TabAppearanceSection },
      { default: ExtensionsListSection },
      { default: DefaultFileManagerSection },
      { default: FileDialogSection },
      { default: AppUpdatesSection },
      { default: WhatsNewSection },
    ] = await Promise.all([
      import('@/modules/settings/ui/categories/general/language.vue'),
      import('@/modules/settings/ui/categories/general/date-time.vue'),
      import('@/modules/settings/ui/categories/general/window-scaling.vue'),
      import('@/modules/settings/ui/categories/general/startup.vue'),
      import('@/modules/settings/ui/categories/general/startup-page.vue'),
      import('@/modules/settings/ui/categories/general/window-close.vue'),
      import('@/modules/settings/ui/categories/general/transfers.vue'),
      import('@/modules/settings/ui/categories/general/performance.vue'),
      import('@/modules/settings/ui/categories/general/file-view.vue'),
      import('@/modules/settings/ui/categories/general/default-terminal.vue'),
      import('@/modules/settings/ui/categories/general/shell-extensions.vue'),
      import('@/modules/settings/ui/categories/appearance/theme.vue'),
      import('@/modules/settings/ui/categories/appearance/animations.vue'),
      import('@/modules/settings/ui/categories/appearance/home-page-media-banner.vue'),
      import('@/modules/settings/ui/categories/appearance/drive-card.vue'),
      import('@/modules/settings/ui/categories/appearance/visual-effects.vue'),
      import('@/modules/settings/ui/categories/appearance/visual-filters.vue'),
      import('@/modules/settings/ui/categories/appearance/system-icons.vue'),
      import('@/modules/settings/ui/categories/appearance/show-hidden-items.vue'),
      import('@/modules/settings/ui/categories/appearance/grouping.vue'),
      import('@/modules/settings/ui/categories/appearance/fonts.vue'),
      import('@/modules/settings/ui/categories/appearance/dropdown-focus.vue'),
      import('@/modules/settings/ui/categories/appearance/quick-access-hover.vue'),
      import('@/modules/settings/ui/categories/appearance/tooltips.vue'),
      import('@/modules/settings/ui/categories/appearance/clipboard.vue'),
      import('@/modules/settings/ui/categories/appearance/info-panel.vue'),
      import('@/modules/settings/ui/categories/search/global-search.vue'),
      import('@/modules/settings/ui/categories/shortcuts/shortcuts.vue'),
      import('@/modules/settings/ui/categories/stats/user-data.vue'),
      import('@/modules/settings/ui/categories/storage/drive-detection.vue'),
      import('@/modules/settings/ui/categories/storage/autoplay.vue'),
      import('@/modules/settings/ui/categories/tabs/startup-tabs.vue'),
      import('@/modules/settings/ui/categories/tabs/last-tab-close-behavior.vue'),
      import('@/modules/settings/ui/categories/tabs/default-directory.vue'),
      import('@/modules/settings/ui/categories/tabs/tab-appearance.vue'),
      import('@/modules/settings/ui/categories/extensions/extensions-list.vue'),
      import('@/modules/settings/ui/categories/experimental/default-file-manager.vue'),
      import('@/modules/settings/ui/categories/experimental/file-dialog.vue'),
      import('@/modules/settings/ui/categories/about/app-updates.vue'),
      import('@/modules/settings/ui/categories/about/whats-new.vue'),
    ]);

    allSections.value = [
      {
        key: 'language',
        titleKey: 'settings.language.title',
        tags: 'settings.searchTags.language',
        component: markRaw(LanguageSection),
        category: 'general',
      },
      {
        key: 'uiScaling',
        titleKey: 'settings.general.windowScaling',
        tags: 'settings.searchTags.uiScaling',
        component: markRaw(WindowScalingSection),
        category: 'general',
      },
      {
        key: 'startup',
        titleKey: 'settings.general.startupBehavior',
        tags: 'settings.searchTags.autostart',
        component: markRaw(StartupSection),
        category: 'general',
      },
      {
        key: 'startupPage',
        titleKey: 'settings.general.startupPage.title',
        tags: 'settings.searchTags.startupPage',
        component: markRaw(StartupPageSection),
        category: 'general',
      },
      {
        key: 'windowClose',
        titleKey: 'settings.general.windowClose.title',
        tags: 'settings.searchTags.windowClose',
        component: markRaw(WindowCloseSection),
        category: 'general',
      },
      {
        key: 'transfers',
        titleKey: 'transferQueue.settings.title',
        tags: 'transferQueue.settings.searchTags',
        component: markRaw(TransfersSection),
        category: 'general',
      },
      {
        key: 'performance',
        titleKey: 'settings.general.performance.title',
        tags: 'settings.searchTags.performance',
        component: markRaw(PerformanceSection),
        category: 'general',
      },
      {
        key: 'fileView',
        titleKey: 'settings.general.fileView.title',
        tags: 'settings.searchTags.fileView',
        component: markRaw(FileViewSection),
        category: 'general',
      },
      {
        key: 'defaultTerminal',
        titleKey: 'settings.general.defaultTerminal.title',
        tags: 'settings.searchTags.defaultTerminal',
        component: markRaw(DefaultTerminalSection),
        category: 'general',
      },
      {
        key: 'shellExtensions',
        titleKey: 'settings.general.shellExtensions.title',
        tags: 'settings.searchTags.shellExtensions',
        component: markRaw(ShellExtensionsSection),
        category: 'general',
      },
      {
        key: 'dateTime',
        titleKey: 'settings.dateTime.title',
        tags: 'settings.searchTags.dateTime',
        component: markRaw(DateTimeSection),
        category: 'general',
      },
      {
        key: 'theme',
        titleKey: 'settings.theme.title',
        tags: 'settings.searchTags.theme',
        component: markRaw(ThemeSection),
        category: 'appearance',
      },
      {
        key: 'animations',
        titleKey: 'settings.animations.title',
        tags: 'settings.searchTags.animations',
        component: markRaw(AnimationsSection),
        category: 'appearance',
      },
      {
        key: 'systemIcons',
        titleKey: 'settings.iconTheme.title',
        tags: 'settings.searchTags.systemIcons',
        component: markRaw(SystemIconsSection),
        category: 'appearance',
      },
      {
        key: 'homePageMediaBanner',
        titleKey: 'settings.homePageMediaBanner.title',
        tags: 'settings.searchTags.homePageMediaBanner',
        component: markRaw(HomePageMediaBannerSection),
        category: 'appearance',
      },
      {
        key: 'visualEffects',
        titleKey: 'settings.visualEffects.title',
        tags: 'settings.searchTags.visualEffects',
        component: markRaw(VisualEffectsSection),
        category: 'appearance',
      },
      {
        key: 'visualFilters',
        titleKey: 'settings.visualFilters.title',
        tags: 'settings.searchTags.visualFilters',
        component: markRaw(VisualFiltersSection),
        category: 'appearance',
      },
      {
        key: 'driveCard',
        titleKey: 'settings.uiElements.showDriveSpaceIndicator',
        tags: 'settings.searchTags.driveCard',
        component: markRaw(DriveCardSection),
        category: 'appearance',
      },
      {
        key: 'showHiddenItems',
        titleKey: 'filter.showHiddenItems',
        tags: 'settings.searchTags.navigator',
        component: markRaw(ShowHiddenItemsSection),
        category: 'appearance',
      },
      {
        key: 'grouping',
        titleKey: 'navigator.grouping.title',
        tags: 'settings.searchTags.navigator',
        component: markRaw(GroupingSection),
        category: 'appearance',
      },
      {
        key: 'fonts',
        titleKey: 'settings.fonts.title',
        tags: 'settings.searchTags.fonts',
        component: markRaw(FontsSection),
        category: 'appearance',
      },
      {
        key: 'dropdownFocus',
        titleKey: 'settings.uiElements.preventDropdownCloseFocusReturn',
        tags: 'settings.searchTags.uiElements',
        component: markRaw(DropdownFocusSection),
        category: 'appearance',
      },
      {
        key: 'quickAccessHover',
        titleKey: 'settings.uiElements.quickAccessOnHover',
        tags: 'settings.searchTags.quickAccess',
        component: markRaw(QuickAccessHoverSection),
        category: 'appearance',
      },
      {
        key: 'tooltips',
        titleKey: 'settings.tooltips.title',
        tags: 'settings.searchTags.tooltips',
        component: markRaw(TooltipsSection),
        category: 'appearance',
      },
      {
        key: 'clipboard',
        titleKey: 'settings.clipboard.title',
        tags: 'settings.searchTags.clipboard',
        component: markRaw(ClipboardSection),
        category: 'appearance',
      },
      {
        key: 'infoPanel',
        titleKey: 'settings.infoPanel.title',
        tags: 'settings.searchTags.infoPanelPreview',
        component: markRaw(InfoPanelSection),
        category: 'appearance',
      },
      {
        key: 'globalSearch',
        titleKey: 'settings.globalSearch.title',
        tags: 'settings.searchTags.globalSearch',
        component: markRaw(GlobalSearchSection),
        category: 'search',
      },
      {
        key: 'shortcuts',
        titleKey: 'settings.categories.shortcuts',
        tags: 'settings.searchTags.shortcuts',
        component: markRaw(ShortcutsSection),
        category: 'shortcuts',
      },
      {
        key: 'startupTabs',
        titleKey: 'settings.tabs.startupTabs.title',
        tags: 'settings.searchTags.startupTabs',
        component: markRaw(StartupTabsSection),
        category: 'tabs',
      },
      {
        key: 'lastTabCloseBehavior',
        titleKey: 'settings.tabs.lastTabCloseBehavior.title',
        tags: 'settings.searchTags.tabsWorkspaces',
        component: markRaw(LastTabCloseBehaviorSection),
        category: 'tabs',
      },
      {
        key: 'defaultDirectory',
        titleKey: 'settings.tabs.defaultDirectory.title',
        tags: 'settings.searchTags.defaultDirectory',
        component: markRaw(DefaultDirectorySection),
        category: 'tabs',
      },
      {
        key: 'tabAppearance',
        titleKey: 'settings.tabs.tabAppearance.title',
        tags: 'settings.searchTags.tabAppearance',
        component: markRaw(TabAppearanceSection),
        category: 'tabs',
      },
      {
        key: 'userData',
        titleKey: 'settings.stats.title',
        tags: 'settings.searchTags.stats',
        component: markRaw(UserDataSection),
        category: 'stats',
      },
      {
        key: 'driveDetection',
        titleKey: 'settings.drives.driveDetection',
        tags: 'settings.searchTags.driveDetection',
        component: markRaw(DriveDetectionSection),
        category: 'storage',
      },
      {
        key: 'autoplay',
        titleKey: 'settings.drives.autoplaySettings',
        tags: 'settings.searchTags.autoplay',
        component: markRaw(AutoplaySection),
        category: 'storage',
      },
      {
        key: 'extensionSettings',
        titleKey: 'extensions.settings.title',
        tags: 'settings.searchTags.extensions',
        component: markRaw(ExtensionsListSection),
        category: 'extensions',
      },
      {
        key: 'defaultFileManager',
        titleKey: 'settings.experimental.defaultFileManager.title',
        tags: 'settings.searchTags.experimental',
        component: markRaw(DefaultFileManagerSection),
        category: 'experimental',
      },
      {
        key: 'fileDialog',
        titleKey: 'settings.experimental.fileDialog.title',
        tags: 'settings.searchTags.experimental',
        component: markRaw(FileDialogSection),
        category: 'experimental',
      },
      ...(platformStore.appUpdatesManagedExternally
        ? []
        : [
            {
              key: 'appUpdates',
              titleKey: 'settings.updates.title',
              tags: 'settings.searchTags.updates',
              component: markRaw(AppUpdatesSection),
              category: 'about',
            },
          ]),
      {
        key: 'whatsNew',
        titleKey: 'changelog.title',
        tags: 'settings.searchTags.whatsNew',
        component: markRaw(WhatsNewSection),
        category: 'about',
      },
    ];

    const normalizedStoredTab = normalizeSettingsTabName(userSettingsStore.userSettings.settingsCurrentTab);

    if (normalizedStoredTab !== userSettingsStore.userSettings.settingsCurrentTab) {
      setCurrentTab(normalizedStoredTab);
    }

    if (!sections.value.some(section => section.category === currentTab.value)) {
      setCurrentTab('general');
    }

    isInitialized.value = true;
  }

  function getSectionsForCategory(category: string): SettingsSection[] {
    return sections.value.filter(section => section.category === category);
  }

  const filteredSections = computed(() => filterSettingsSections(
    sections.value,
    search.value,
    currentTab.value,
    {
      shortcuts: shortcutsSectionMatchesSearch,
      globalSearch: globalSearchSectionMatchesSearch,
    },
  ));

  const currentTabSections = computed(() => filteredSections.value);

  function setCurrentTab(tab: string) {
    currentTab.value = tab;
  }

  function clearSearch() {
    search.value = '';
  }

  return {
    currentTab,
    tabs,
    search,
    sections,
    isInitialized,
    filteredSections,
    currentTabSections,
    init,
    getSectionsForCategory,
    setCurrentTab,
    clearSearch,
  };
});
