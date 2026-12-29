// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { usePreferredReducedMotion } from '@vueuse/core';
import { applyMotion, normalizeAnimationMode } from '@/utils/motion';
import cloneDeep from 'lodash.clonedeep';
import { defineStore } from 'pinia';
import { LazyStore } from '@tauri-apps/plugin-store';
import { ref, computed, watch } from 'vue';
import type {
  UserSettings,
  LocalizationLanguage,
  NavigatorFolderSettingsMap,
  UserSettingsPath,
  UserSettingsValue,
  InfusionPageSettings,
  VisualFiltersSettings,
  Theme,
} from '@/types/user-settings';
import {
  backgroundMedia,
  DEFAULT_BACKGROUND_FILE_NAME,
  DEFAULT_INFUSION_BACKGROUND_FILE_NAME,
} from '@/data/background-media';
import { normalizeThemeSelection } from '@/modules/themes/registry';
import { useTheme } from './composables/use-theme';
import type { ThemeTransitionOrigin } from './composables/use-theme';
import { useUserPathsStore } from './user-paths';
import type { MovedPathPair } from '@/stores/runtime/clipboard';
import { useExtensionsStorageStore } from './extensions';
import { usePlatformStore } from '@/stores/runtime/platform';
import { activateLocale } from '@/localization';
import { getLanguage } from '@/localization/data';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { emit, listen, type UnlistenFn } from '@tauri-apps/api/event';
import {
  buildAllowedUserSettingsStorageKeys,
  DEFAULT_GLOBAL_SEARCH_IGNORED_PATHS,
  migrateUserSettingsStorage,
  USER_SETTINGS_SCHEMA_VERSION_KEY,
  USER_SETTINGS_SCHEMA_VERSION,
} from '@/stores/schemas/user-settings';
import { SEARCH_CONSTANTS } from '@/constants';
import { DEFAULT_AUTO_PREVIEW_MAX_SIZE_MB } from '@/modules/navigator/components/info-panel/utils/info-panel-preview-gate';
import {
  DEFAULT_INFUSION_BLEND_MODE,
  DEFAULT_INFUSION_BLEND_TARGET,
  DEFAULT_INFUSION_BLEND_TINT,
  normalizeInfusionBlendSettings,
} from '@/utils/infusion-blend';
import { createMovedPathResolver } from '@/utils/file-operation-paths';
import {
  canUseStartupStorageFastPath,
  getStartupStorageFile,
  getStartupStorageRecord,
  type StartupStorageFileBootstrap,
} from './utils/startup-storage-bootstrap';
import { BUILTIN_NAVIGATOR_ICON_THEME_IDS } from '@/types/icon-theme';
import {
  getStoredNavigatorFolderSettingsMap,
  remapNavigatorFolderSettingsPaths,
  removeNavigatorFolderSettingsPaths,
  type StoredNavigatorFolderSettingsMap,
} from '@/modules/navigator/utils/resolve-navigator-folder-settings';
import { createDefaultTerminalSettings } from '@/utils/default-terminal';

export const USER_SETTINGS_THEME_CHANGED_EVENT = 'user-settings:theme-changed';
export const USER_SETTINGS_INFO_PANEL_SHOW_CHANGED_EVENT = 'user-settings:info-panel-show-changed';

type ThemeChangedEventPayload = {
  theme: Theme;
};

type InfoPanelShowChangedEventPayload = {
  show: boolean;
};

type StorageSaveMode = 'now' | 'delayed';

const DELAYED_SAVE_MS = 30_000;

export const useUserSettingsStore = defineStore('userSettings', () => {
  const userPathsStore = useUserPathsStore();
  const extensionsStorageStore = useExtensionsStorageStore();

  const userSettingsStorage = ref<LazyStore | null>(null);
  const userSettingsDefault = ref<UserSettings | null>(null);
  const themeTransitionOrigin = ref<ThemeTransitionOrigin | null>(null);
  const themeTransitionsEnabled = ref(false);
  const themeChangeEventUnlisten = ref<UnlistenFn | null>(null);
  const infoPanelShowChangeEventUnlisten = ref<UnlistenFn | null>(null);
  const allowedUserSettingsStorageKeys = ref<Set<string>>(new Set());
  let hasUnsavedDelayedChanges = false;
  let isSavingDelayedChangesOnBlur = false;
  const userSettings = ref<UserSettings>({
    language: {
      name: 'English',
      locale: 'en',
      isHumanReviewed: true,
      isRtl: false,
    },
    theme: 'dark',
    animations: 'none',
    text: {
      font: 'system-ui',
    },
    transparentToolbars: false,
    dateTime: {
      month: 'short',
      regionalFormat: {
        code: 'en',
        name: 'English',
      },
      autoDetectRegionalFormat: true,
      hour12: false,
      showRelativeDates: true,
      properties: {
        showSeconds: false,
        showMilliseconds: false,
      },
    },
    navigator: {
      lastTabCloseBehavior: 'createDefaultTab',
      defaultDirectory: {
        kind: 'userHome',
        customPath: '',
      },
      boldActiveTabTitle: false,
      layout: {
        type: {
          title: 'listLayout',
          name: 'list',
        },
        dirItemOptions: {
          title: {
            height: 32,
          },
          directory: {
            height: 48,
          },
          file: {
            height: 48,
          },
        },
      },
      infoPanel: {
        show: true,
        dynamicSize: false,
        widthPx: null,
        previewHeightPx: null,
        showFullSizeImagePreview: false,
        muteVideoPreviewByDefault: false,
        autoplayVideoPreview: false,
        mediaFit: 'cover',
        autoPreviewFileTypes: {
          image: true,
          video: true,
          audio: true,
          pdf: true,
          text: true,
        },
        autoPreviewMaxSizeMb: DEFAULT_AUTO_PREVIEW_MAX_SIZE_MB,
      },
      navigationPanel: {
        show: false,
        widthPx: null,
      },
      showHiddenFiles: false,
      browseArchives: true,
      splitViewMode: 'split',
      folderSettings: {},
      folderIconTheme: BUILTIN_NAVIGATOR_ICON_THEME_IDS.system,
      fileIconTheme: BUILTIN_NAVIGATOR_ICON_THEME_IDS.system,
      listColumnVisibility: {
        kind: true,
        links: false,
        linkTarget: false,
        linkStatus: false,
        items: true,
        size: true,
        modified: true,
        created: false,
        tags: false,
      },
      listColumnFillWidth: true,
      listColumnWidths: {},
      listColumnFlexWeights: {},
      listColumnOrder: ['items', 'size', 'modified', 'created', 'tags', 'kind', 'links', 'linkStatus'],
      recycleBinColumnVisibility: {
        originalLocation: true,
        deletedAt: true,
        size: true,
        kind: false,
      },
      recycleBinColumnOrder: ['originalLocation', 'deletedAt', 'size', 'kind'],
      listSortColumn: null,
      listSortDirection: 'asc',
      gridSortColumn: 'name',
      gridSortDirection: 'asc',
      enableBoxSelection: false,
      pinFavorites: false,
      increaseFileViewGaps: false,
      gridThumbnailFit: 'cover',
      grouping: 'kind',
      skippedShellExtensions: [],
    },
    globalSearch: {
      scanDepth: 7,
      autoScanPeriodMinutes: 240,
      autoReindexWhenIdle: true,
      watchUserFolders: true,
      ignoredPaths: [...DEFAULT_GLOBAL_SEARCH_IGNORED_PATHS],
      selectedDriveRoots: [],
      parallelScan: false,
      resultLimit: SEARCH_CONSTANTS.DEFAULT_RESULT_LIMIT,
      includeFiles: true,
      includeDirectories: true,
      exactMatch: false,
      typoTolerance: true,
      lastManualCancelTime: null,
    },
    UIZoomLevel: 1.0,
    showHomeBanner: true,
    homeBannerIndex: 0,
    homeBannerMediaId: DEFAULT_BACKGROUND_FILE_NAME,
    homeBannerPauseVideoWhenIdle: true,
    customBackgroundMedia: [],
    homeBannerPositions: {},
    driveCard: {
      showSpaceIndicator: true,
      spaceIndicatorStyle: 'linearVertical',
    },
    clipboard: {
      showToolbarForExternalImages: true,
      showToolbarForExternalPaths: true,
    },
    userDirectories: {},
    infusion: {
      enabled: true,
      sameSettingsForAllPages: true,
      selectedPageToCustomize: '',
      pauseVideoWhenIdle: true,
      pages: {
        '': createDefaultInfusionPageSettings(),
        'home': createDefaultInfusionPageSettingsHome(),
        'navigator': createDefaultInfusionPageSettings(),
        'dashboard': createDefaultInfusionPageSettings(),
        'settings': createDefaultInfusionPageSettings(),
        'extensions': createDefaultInfusionPageSettings(),
      },
    },
    visualFilters: createDefaultVisualFiltersSettings(),
    settingsCurrentTab: 'general',
    shortcuts: {},
    shortcutUserAlternateChordSlots: {},
    globalShortcuts: {},
    focusWindowOnDriveConnected: true,
    preventDropdownCloseFocusReturn: false,
    quickAccessOnHover: true,
    quickAccessSectionOrder: ['favorites', 'tagged'],
    tooltipDelayMs: 0,
    launchAtStartup: false,
    launchAtStartupHidden: false,
    startupPage: 'home',
    startupTabs: 'previousTabs',
    windowCloseBehavior: 'keepRunning',
    lastRoute: {
      name: 'home',
      fullPageId: '',
    },
    transfers: {
      isQueueEnabled: true,
      isSpeedLimited: false,
      speedLimit: 50,
    },
    performance: {
      prelaunchQuickViewWindow: true,
      prelaunchPrintViewWindow: false,
    },
    quickView: {
      showFileStrip: true,
    },
    appUpdates: {
      autoCheck: true,
      autoDownload: true,
      lastCheckTimestamp: 0,
    },
    changelog: {
      showOnUpdate: true,
      lastSeenVersion: '',
    },
    terminal: createDefaultTerminalSettings(),
  });

  function createDefaultInfusionBackground() {
    const media = backgroundMedia.find(item => item.fileName === DEFAULT_INFUSION_BACKGROUND_FILE_NAME)
      ?? backgroundMedia[0];
    const index = backgroundMedia.findIndex(item => item.fileName === media.fileName);

    return {
      type: media.type as 'image' | 'video',
      path: media.fileName,
      index: index >= 0 ? index : 0,
      mediaId: media.fileName,
    };
  }

  function createDefaultInfusionPageSettings(): InfusionPageSettings {
    const background = createDefaultInfusionBackground();

    return {
      blur: 64,
      mediaContrast: 100,
      mediaBrightness: 100,
      opacity: 15,
      noise: 5,
      noiseScale: 0.5,
      mixBlendMode: DEFAULT_INFUSION_BLEND_MODE,
      blendTarget: DEFAULT_INFUSION_BLEND_TARGET,
      blendTint: DEFAULT_INFUSION_BLEND_TINT,
      background,
    };
  }

  function createDefaultInfusionPageSettingsHome(): InfusionPageSettings {
    const background = createDefaultInfusionBackground();

    return {
      blur: 32,
      mediaContrast: 100,
      mediaBrightness: 100,
      opacity: 5,
      noise: 5,
      noiseScale: 0.5,
      mixBlendMode: DEFAULT_INFUSION_BLEND_MODE,
      blendTarget: DEFAULT_INFUSION_BLEND_TARGET,
      blendTint: DEFAULT_INFUSION_BLEND_TINT,
      background,
    };
  }

  function createDefaultVisualFiltersSettings(): VisualFiltersSettings {
    return {
      brightness: 100,
      contrast: 100,
      dialogOverlayBlur: 8,
    };
  }

  function clampVisualFilterValue(value: number): number {
    return Math.min(200, Math.max(80, value));
  }

  function clampDialogOverlayBlur(value: number): number {
    const candidate = Number.isFinite(value) ? Math.round(value) : 8;
    return Math.min(32, Math.max(0, candidate));
  }

  function applyDialogOverlayBackdropBlur(blurPixels: number) {
    if (typeof document === 'undefined' || !document.documentElement) {
      return;
    }

    const blur = clampDialogOverlayBlur(blurPixels);
    document.documentElement.style.setProperty('--sigma-dialog-overlay-backdrop-blur', `${blur}px`);
  }

  function applyBodyVisualFilters(visualFilters: Pick<VisualFiltersSettings, 'brightness' | 'contrast'>) {
    if (typeof document === 'undefined' || !document.documentElement) {
      return;
    }

    const brightness = clampVisualFilterValue(visualFilters.brightness);
    const contrast = clampVisualFilterValue(visualFilters.contrast);

    document.documentElement.style.setProperty('--sigma-visual-filter-brightness', String(brightness));
    document.documentElement.style.setProperty('--sigma-visual-filter-contrast', String(contrast));
  }

  const defaultFontFamily = computed(
    () => userSettings.value.text?.font ?? 'system-ui',
  );
  const reducedMotion = usePreferredReducedMotion();
  watch(
    () => reducedMotion.value === 'reduce' ? 'none' : normalizeAnimationMode(userSettings.value.animations),
    applyMotion,
    {
      immediate: true,
      flush: 'sync',
    },
  );

  const themeSettingRef = computed(() => userSettings.value.theme);
  const normalizedThemeSelection = computed(() => {
    if (!extensionsStorageStore.isInitialized) {
      return userSettings.value.theme;
    }

    return normalizeThemeSelection(
      userSettings.value.theme,
      extensionsStorageStore.extensionsData.installedExtensions,
    );
  });
  const { setTheme } = useTheme(themeSettingRef, themeTransitionOrigin, themeTransitionsEnabled);

  watch(
    () => [
      userSettings.value.visualFilters.brightness,
      userSettings.value.visualFilters.contrast,
      userSettings.value.visualFilters.dialogOverlayBlur,
    ] as const,
    ([brightness, contrast, dialogOverlayBlur]) => {
      applyBodyVisualFilters({
        brightness,
        contrast,
      });
      applyDialogOverlayBackdropBlur(dialogOverlayBlur);
    },
    { immediate: true },
  );

  watch(normalizedThemeSelection, (normalizedTheme) => {
    if (!extensionsStorageStore.isInitialized || normalizedTheme === userSettings.value.theme) {
      return;
    }

    void set('theme', normalizedTheme);
  });

  function applyUserSettingsEntries(settingsEntries: Iterable<[string, unknown]>) {
    for (const [key, value] of settingsEntries) {
      if (key === USER_SETTINGS_SCHEMA_VERSION_KEY) {
        continue;
      }

      const normalizedKey = normalizeStorageKeyToMemory(key);

      if (!allowedUserSettingsStorageKeys.value.has(normalizedKey)) {
        continue;
      }

      setNestedValue(userSettings.value as Record<string, unknown>, normalizedKey, value);
    }

    userSettings.value.animations = normalizeAnimationMode(userSettings.value.animations);
    normalizeInfusionPagesBlendSettings();
  }

  function normalizeInfusionPagesBlendSettings() {
    const pages = userSettings.value.infusion?.pages;

    if (!pages) {
      return;
    }

    for (const pageSettings of Object.values(pages)) {
      if (!pageSettings || typeof pageSettings !== 'object') {
        continue;
      }

      Object.assign(pageSettings, normalizeInfusionBlendSettings(pageSettings));
    }
  }

  async function loadUserSettings() {
    try {
      const settings = await userSettingsStorage.value?.entries();

      if (!settings || settings.length === 0) {
        return;
      }

      applyUserSettingsEntries(settings);
    }
    catch (error) {
      console.error('Failed to load user settings:', error);
    }
  }

  function normalizeStorageKeyToMemory(key: string): string {
    return key.replace('infusion.pages.global.', 'infusion.pages..');
  }

  function setNestedValue(obj: Record<string, unknown>, path: string, value: unknown) {
    const keys = path.split('.');
    let current = obj;

    for (let keyIndex = 0; keyIndex < keys.length - 1; keyIndex++) {
      const key = keys[keyIndex];

      if (current[key] === undefined || typeof current[key] !== 'object') {
        current[key] = {};
      }

      current = current[key] as Record<string, unknown>;
    }

    current[keys[keys.length - 1]] = value;
  }

  async function initUserSettings() {
    try {
      if (!userSettingsStorage.value) {
        userSettingsStorage.value = new LazyStore(userPathsStore.customPaths.appUserDataSettingsPath, {
          defaults: {},
          autoSave: DELAYED_SAVE_MS,
        });
      }

      if (!userSettingsDefault.value) {
        userSettingsDefault.value = cloneDeep(userSettings.value);
      }

      if (userSettingsDefault.value && allowedUserSettingsStorageKeys.value.size === 0) {
        allowedUserSettingsStorageKeys.value = buildAllowedUserSettingsStorageKeys(userSettingsDefault.value);
      }
    }
    catch (error) {
      console.error('Failed to initialize user settings storage:', error);
    }
  }

  async function setUserSettingsStorage(key: string, value: unknown, saveMode: StorageSaveMode = 'now') {
    try {
      if (userSettingsStorage.value) {
        await userSettingsStorage.value.set(key, value);

        if (saveMode === 'now') {
          hasUnsavedDelayedChanges = false;
          await userSettingsStorage.value.save();
        }
        else {
          hasUnsavedDelayedChanges = true;
        }
      }
    }
    catch (error: unknown) {
      console.error(`Failed to save to storage: ${key}: ${value}`, error);
    }
  }

  async function broadcastThemeChange(theme: Theme) {
    try {
      await emit(USER_SETTINGS_THEME_CHANGED_EVENT, { theme } satisfies ThemeChangedEventPayload);
    }
    catch (error) {
      console.error('Failed to broadcast theme change:', error);
    }
  }

  async function broadcastInfoPanelShowChange(show: boolean) {
    try {
      await emit(USER_SETTINGS_INFO_PANEL_SHOW_CHANGED_EVENT, { show } satisfies InfoPanelShowChangedEventPayload);
    }
    catch (error) {
      console.error('Failed to broadcast info panel visibility:', error);
    }
  }

  async function ensureThemeChangeListener() {
    if (themeChangeEventUnlisten.value) {
      return;
    }

    try {
      themeChangeEventUnlisten.value = await listen<ThemeChangedEventPayload>(
        USER_SETTINGS_THEME_CHANGED_EVENT,
        (event) => {
          if (event.payload.theme === userSettings.value.theme) {
            return;
          }

          userSettings.value.theme = event.payload.theme;
        },
      );
    }
    catch (error) {
      console.error('Failed to listen for theme changes:', error);
    }
  }

  async function ensureInfoPanelShowChangeListener() {
    if (infoPanelShowChangeEventUnlisten.value) {
      return;
    }

    try {
      infoPanelShowChangeEventUnlisten.value = await listen<InfoPanelShowChangedEventPayload>(
        USER_SETTINGS_INFO_PANEL_SHOW_CHANGED_EVENT,
        (event) => {
          if (event.payload.show === userSettings.value.navigator.infoPanel.show) {
            return;
          }

          userSettings.value.navigator.infoPanel.show = event.payload.show;
        },
      );
    }
    catch (error) {
      console.error('Failed to listen for info panel visibility changes:', error);
    }
  }

  function applyTextDirection(locale: string) {
    // Resolve the canonical language definition so the text direction stays
    // correct even if older stored settings predate the `isRtl` flag.
    const language = getLanguage(locale);
    const isRtl = language?.isRtl ?? false;
    const root = document.documentElement;
    root.setAttribute('dir', isRtl ? 'rtl' : 'ltr');
    root.setAttribute('lang', locale);
  }

  async function setLanguage(newLanguage: LocalizationLanguage) {
    userSettings.value.language = newLanguage;

    if (!await activateLocale(newLanguage.locale)) {
      return;
    }

    applyTextDirection(newLanguage.locale);
    await setUserSettingsStorage('language', newLanguage);
  }

  function initTheme() {
    setTheme(userSettings.value.theme);
  }

  function setThemeTransitionOrigin(origin: ThemeTransitionOrigin | null) {
    themeTransitionOrigin.value = origin;
  }

  async function initLanguage() {
    if (await activateLocale(userSettings.value.language.locale)) {
      applyTextDirection(userSettings.value.language.locale);
    }
  }

  async function initZoom() {
    const webview = getCurrentWebview();
    const zoomLevel = userSettings.value.UIZoomLevel ?? 1.0;
    await webview.setZoom(zoomLevel);
  }

  function applySettingValue(key: string, value: unknown) {
    const keys = key.split('.');
    let current: Record<string, unknown> = userSettings.value as Record<string, unknown>;

    for (let keyIndex = 0; keyIndex < keys.length - 1; keyIndex++) {
      current = current[keys[keyIndex]] as Record<string, unknown>;
    }

    current[keys[keys.length - 1]] = value;
  }

  async function set<P extends UserSettingsPath>(key: P, value: UserSettingsValue<P>) {
    applySettingValue(key, value);

    if (key === 'theme') {
      await broadcastThemeChange(value as Theme);
    }

    if (key === 'navigator.infoPanel.show') {
      await broadcastInfoPanelShowChange(value as boolean);
    }

    await setUserSettingsStorage(key, value);
  }

  /**
   * For values that change often and cost little to lose. The file is written when the window
   * loses focus, with the next regular save, on exit, or by the store 30 s after the change.
   */
  async function setWithDelayedSave<P extends UserSettingsPath>(key: P, value: UserSettingsValue<P>) {
    applySettingValue(key, value);
    await setUserSettingsStorage(key, value, 'delayed');
  }

  async function saveDelayedChanges() {
    if (!hasUnsavedDelayedChanges || !userSettingsStorage.value) {
      return;
    }

    hasUnsavedDelayedChanges = false;
    await userSettingsStorage.value.save();
  }

  function saveDelayedChangesOnBlur() {
    if (isSavingDelayedChangesOnBlur) {
      return;
    }

    isSavingDelayedChangesOnBlur = true;
    window.addEventListener('blur', () => {
      saveDelayedChanges().catch((error: unknown) => {
        console.error('Failed to save settings:', error);
      });
    });
  }

  async function toggleInfoPanel() {
    await set('navigator.infoPanel.show', !userSettings.value.navigator.infoPanel.show);
  }

  async function setMany(entries: Array<{
    key: UserSettingsPath;
    value: unknown;
  }>) {
    if (entries.length === 0) {
      return;
    }

    for (const entry of entries) {
      applySettingValue(entry.key, entry.value);

      if (entry.key === 'theme') {
        await broadcastThemeChange(entry.value as Theme);
      }

      if (entry.key === 'navigator.infoPanel.show' && typeof entry.value === 'boolean') {
        await broadcastInfoPanelShowChange(entry.value);
      }
    }

    if (!userSettingsStorage.value) {
      return;
    }

    for (const entry of entries) {
      await userSettingsStorage.value.set(entry.key, entry.value);
    }

    hasUnsavedDelayedChanges = false;
    await userSettingsStorage.value.save();
  }

  let folderSettingsWriteQueue: Promise<void> = Promise.resolve();

  async function updateFolderSettings(
    mutator: (currentMap: StoredNavigatorFolderSettingsMap) => StoredNavigatorFolderSettingsMap | null,
  ) {
    const run = folderSettingsWriteQueue.then(async () => {
      const nextMap = mutator(getStoredNavigatorFolderSettingsMap(userSettings.value.navigator));

      if (!nextMap) {
        return;
      }

      await set('navigator.folderSettings', nextMap as NavigatorFolderSettingsMap);
    });

    folderSettingsWriteQueue = run.then(() => undefined, () => undefined);
    await run;
  }

  async function handlePathsMoved(movedPaths: MovedPathPair[]) {
    await updateFolderSettings(() => {
      const folderSettings = userSettings.value.navigator.folderSettings;

      if (!folderSettings || typeof folderSettings !== 'object') {
        return null;
      }

      return remapNavigatorFolderSettingsPaths(
        folderSettings as StoredNavigatorFolderSettingsMap,
        createMovedPathResolver(movedPaths),
      );
    });
  }

  function getFolderSettingsUnderPaths(
    paths: string[],
    folderSettings = getStoredNavigatorFolderSettingsMap(userSettings.value.navigator),
  ): StoredNavigatorFolderSettingsMap {
    const remainingMap = removeNavigatorFolderSettingsPaths(folderSettings, paths) ?? folderSettings;

    return Object.fromEntries(
      Object.entries(folderSettings).filter(([path]) => !(path in remainingMap)),
    );
  }

  async function restoreFolderSettings(
    folderSettings: StoredNavigatorFolderSettingsMap,
    restoredPaths: string[],
  ) {
    const restoredSettings = getFolderSettingsUnderPaths(restoredPaths, folderSettings);

    if (Object.keys(restoredSettings).length === 0) {
      return;
    }

    await updateFolderSettings(currentMap => ({
      ...restoredSettings,
      ...currentMap,
    }));
  }

  async function handlePathsDeleted(deletedPaths: string[]) {
    await updateFolderSettings(currentMap => (
      removeNavigatorFolderSettingsPaths(currentMap, deletedPaths)
    ));
  }

  function hydrateUserSettingsFromBootstrap(bootstrapFile?: StartupStorageFileBootstrap): boolean {
    if (!canUseStartupStorageFastPath(bootstrapFile, USER_SETTINGS_SCHEMA_VERSION)) {
      return false;
    }

    const bootstrapRecord = getStartupStorageRecord(bootstrapFile);

    if (bootstrapRecord) {
      applyUserSettingsEntries(Object.entries(bootstrapRecord));
    }

    return true;
  }

  let listeningForSettings = false;

  async function init(bootstrapFile?: StartupStorageFileBootstrap) {
    const resolvedBootstrapFile = bootstrapFile ?? await getStartupStorageFile('userSettings');
    await initUserSettings();
    const loadedFromBootstrap = hydrateUserSettingsFromBootstrap(resolvedBootstrapFile);

    if (resolvedBootstrapFile?.status === 'missing') {
      await setUserSettingsStorage(USER_SETTINGS_SCHEMA_VERSION_KEY, USER_SETTINGS_SCHEMA_VERSION);
    }

    if (!loadedFromBootstrap && userSettingsStorage.value) {
      try {
        await migrateUserSettingsStorage(userSettingsStorage.value);
      }
      catch (error) {
        console.error('[UserSettings] Migration failed, loading with current storage state:', error);
      }
    }

    if (!loadedFromBootstrap) {
      await loadUserSettings();
    }

    initTheme();
    themeTransitionsEnabled.value = !usePlatformStore().webviewCompositingDisabled;
    await ensureThemeChangeListener();
    await ensureInfoPanelShowChangeListener();

    if (userSettingsStorage.value && !listeningForSettings) {
      await userSettingsStorage.value.onKeyChange('navigator.pinFavorites', (value) => {
        userSettings.value.navigator.pinFavorites = value === true;
      });
      await userSettingsStorage.value.onKeyChange('animations', (value) => {
        userSettings.value.animations = normalizeAnimationMode(value);
      });
      listeningForSettings = true;
    }

    saveDelayedChangesOnBlur();
    await initLanguage();
    await initZoom();
  }

  return {
    userSettings,
    userSettingsDefault,
    defaultFontFamily,
    init,
    set,
    setWithDelayedSave,
    setMany,
    updateFolderSettings,
    setUserSettingsStorage,
    setLanguage,
    setThemeTransitionOrigin,
    toggleInfoPanel,
    handlePathsMoved,
    getFolderSettingsUnderPaths,
    restoreFolderSettings,
    handlePathsDeleted,
  };
});
