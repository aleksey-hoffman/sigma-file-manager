// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

type NestedPaths<T, K extends keyof T = keyof T> = K extends string
  ? T[K] extends Record<string, unknown>
    ? T[K] extends unknown[]
      ? K
      : K | `${K}.${NestedPaths<T[K]>}`
    : K
  : never;

type GetNestedValue<T, P extends string> = P extends keyof T
  ? T[P]
  : P extends `${infer K}.${infer Rest}`
    ? K extends keyof T
      ? GetNestedValue<T[K], Rest>
      : never
    : never;

export type UserSettingsPath = NestedPaths<UserSettings>;

export type UserSettingsValue<P extends UserSettingsPath> = GetNestedValue<UserSettings, P>;

export type HomeBannerPosition = {
  positionX: number;
  positionY: number;
  zoom: number;
};

export type HomeBannerPositions = Record<string, HomeBannerPosition>;

export type CustomBackgroundMediaItem = {
  path: string;
  id: string;
};

export type CustomBackgroundMedia = CustomBackgroundMediaItem[];

export type UserDirectoryCustomization = {
  title?: string;
  path?: string;
  icon?: string;
  deleted?: boolean;
};

export type UserDirectoriesCustomizations = Record<string, UserDirectoryCustomization>;

export type MixBlendMode
  = | 'normal'
    | 'darken'
    | 'multiply'
    | 'color-burn'
    | 'lighten'
    | 'screen'
    | 'color-dodge'
    | 'plus-lighter'
    | 'overlay'
    | 'soft-light'
    | 'hard-light'
    | 'difference'
    | 'exclusion'
    | 'color'
    | 'luminosity';

export type InfusionBlendTarget = 'ui' | 'fill';

export type InfusionPageSettings = {
  blur: number;
  mediaContrast: number;
  mediaBrightness: number;
  opacity: number;
  noise: number;
  noiseScale: number;
  mixBlendMode: MixBlendMode;
  blendTarget: InfusionBlendTarget;
  blendTint: string;
  background: {
    type: 'image' | 'video';
    path: string;
    index: number;
    mediaId?: string;
  };
};

export type InfusionPage = '' | 'home' | 'navigator' | 'dashboard' | 'settings' | 'extensions';

export type InfusionSettings = {
  enabled: boolean;
  sameSettingsForAllPages: boolean;
  selectedPageToCustomize: InfusionPage;
  pauseVideoWhenIdle: boolean;
  pages: Record<InfusionPage, InfusionPageSettings>;
};

export type VisualFiltersSettings = {
  brightness: number;
  contrast: number;
  dialogOverlayBlur: number;
};

export type ShortcutKeys = {
  ctrl?: boolean;
  alt?: boolean;
  shift?: boolean;
  meta?: boolean;
  key: string;
};

export type UserShortcutStoredValue = ShortcutKeys | Array<ShortcutKeys | null>;

export type ShortcutId
  = 'toggleGlobalSearch'
    | 'switchToHomePage'
    | 'switchToNavigatorPage'
    | 'switchToDashboardPage'
    | 'switchToSettingsPage'
    | 'switchToExtensionsPage'
    | 'openRecycleBin'
    | 'toggleShelf'
    | 'navigatePageBack'
    | 'navigatePageForward'
    | 'toggleFilter'
    | 'toggleSettingsSearch'
    | 'toggleCommandPalette'
    | 'toggleAddressBar'
    | 'openEntry'
    | 'toggleSplitView'
    | 'toggleNavigationPanel'
    | 'toggleInfoPanel'
    | 'createNewFile'
    | 'createNewDirectory'
    | 'copyCurrentDirectoryPath'
    | 'openCopiedPath'
    | 'copy'
    | 'cut'
    | 'paste'
    | 'addToShelf'
    | 'selectAll'
    | 'delete'
    | 'deletePermanently'
    | 'undo'
    | 'redo'
    | 'rename'
    | 'escape'
    | 'quickView'
    | 'print'
    | 'properties'
    | 'openNewTab'
    | 'duplicateCurrentTab'
    | 'closeCurrentTab'
    | 'restoreLastClosedTab'
    | 'switchToNextTab'
    | 'switchToPreviousTab'
    | 'openTerminal'
    | 'openTerminalAdmin'
    | 'navigateUp'
    | 'navigateDown'
    | 'navigateLeft'
    | 'navigateRight'
    | 'openSelected'
    | 'navigateHistoryBack'
    | 'navigateHistoryForward'
    | 'goUpDirectory'
    | 'switchToLeftPane'
    | 'switchToRightPane'
    | 'reloadCurrentDirectory'
    | 'uiZoomIncrease'
    | 'uiZoomDecrease'
    | 'toggleFullscreen';

export type UserShortcuts = Partial<Record<ShortcutId, UserShortcutStoredValue>>;

export type ShortcutUserAlternateChordSlots = Partial<Record<ShortcutId, number[]>>;

export type GlobalShortcutId = 'launchApp';

export type UserGlobalShortcuts = Partial<Record<GlobalShortcutId, string>>;

export type AppUpdatesSettings = {
  autoCheck: boolean;
  autoDownload: boolean;
  lastCheckTimestamp: number;
};

export type ChangelogSettings = {
  showOnUpdate: boolean;
  lastSeenVersion: string;
};

export type DefaultTerminalMode = 'system' | 'detected' | 'custom';

export type DefaultTerminalSettings = {
  mode: DefaultTerminalMode;
  terminalId: string;
  customCommand: string;
  customArgs: string;
};

export type PerformanceSettings = {
  prelaunchQuickViewWindow: boolean;
  prelaunchPrintViewWindow: boolean;
};

export type TextSettings = {
  font: string;
};

export type ClipboardSettings = {
  showToolbarForExternalImages: boolean;
  showToolbarForExternalPaths: boolean;
};

export type QuickAccessSectionId = 'favorites' | 'tagged';

export type TransferSettings = {
  isQueueEnabled: boolean;
  isSpeedLimited: boolean;
  /** In megabytes per second. */
  speedLimit: number;
};

export type QuickViewSettings = {
  showFileStrip: boolean;
};

export type UserSettings = {
  language: LocalizationLanguage;
  theme: Theme;
  animations: AnimationMode;
  text: TextSettings;
  transparentToolbars: boolean;
  dateTime: DateTime;
  navigator: UserSettingsNavigator;
  globalSearch: UserSettingsGlobalSearch;
  UIZoomLevel?: number;
  showHomeBanner: boolean;
  homeBannerIndex: number;
  homeBannerMediaId: string;
  homeBannerPauseVideoWhenIdle: boolean;
  customBackgroundMedia: CustomBackgroundMedia;
  homeBannerPositions: HomeBannerPositions;
  driveCard: DriveCardSettings;
  clipboard: ClipboardSettings;
  userDirectories: UserDirectoriesCustomizations;
  infusion: InfusionSettings;
  visualFilters: VisualFiltersSettings;
  settingsCurrentTab: string;
  shortcuts?: UserShortcuts;
  shortcutUserAlternateChordSlots?: ShortcutUserAlternateChordSlots;
  globalShortcuts?: UserGlobalShortcuts;
  focusWindowOnDriveConnected: boolean;
  preventDropdownCloseFocusReturn: boolean;
  quickAccessOnHover: boolean;
  quickAccessSectionOrder: QuickAccessSectionId[];
  tooltipDelayMs: number;
  launchAtStartup: boolean;
  launchAtStartupHidden: boolean;
  startupPage: StartupPage;
  startupTabs: StartupTabs;
  windowCloseBehavior: WindowCloseBehavior;
  lastRoute: LastRoute;
  transfers: TransferSettings;
  performance: PerformanceSettings;
  quickView: QuickViewSettings;
  appUpdates: AppUpdatesSettings;
  changelog: ChangelogSettings;
  terminal: DefaultTerminalSettings;
};

export type UserSettingsGlobalSearch = {
  scanDepth: number;
  autoScanPeriodMinutes: number;
  autoReindexWhenIdle: boolean;
  watchUserFolders: boolean;
  ignoredPaths: string[];
  selectedDriveRoots: string[];
  parallelScan: boolean;
  resultLimit: number;
  includeFiles: boolean;
  includeDirectories: boolean;
  exactMatch: boolean;
  typoTolerance: boolean;
  lastManualCancelTime: number | null;
};

export type DriveSpaceIndicatorStyle = 'linearVertical' | 'linearHorizontal' | 'linearHorizontalCentered' | 'circular';

export type DriveCardSettings = {
  showSpaceIndicator: boolean;
  spaceIndicatorStyle: DriveSpaceIndicatorStyle;
};

export type LocalizationLanguage = {
  name: string;
  locale: string;
  isHumanReviewed: boolean;
  isRtl: boolean;
};

export type BuiltinThemeId = 'light' | 'dark' | 'system';
export type AnimationMode = 'none' | 'short' | 'long';
export type Theme = BuiltinThemeId | `extension:${string}:${string}`;
export type NavigatorIconTheme = string;

export type DateTime = {
  month: 'numeric' | 'short' | 'long';
  regionalFormat: {
    code: string;
    name: string;
  };
  autoDetectRegionalFormat: boolean;
  hour12: boolean;
  showRelativeDates: boolean;
  properties: {
    showSeconds: boolean;
    showMilliseconds: boolean;
  };
};

export type ListColumnVisibility = {
  kind: boolean;
  links: boolean;
  linkTarget: boolean;
  linkStatus: boolean;
  items: boolean;
  size: boolean;
  modified: boolean;
  created: boolean;
  tags: boolean;
  originalLocation?: boolean;
  deletedAt?: boolean;
} & Partial<Record<MediaListColumnId, boolean>>;

export type ListColumnWidths = {
  name?: number;
  items?: number;
  size?: number;
  modified?: number;
  created?: number;
  tags?: number;
  kind?: number;
  links?: number;
  linkStatus?: number;
  originalLocation?: number;
  deletedAt?: number;
} & Partial<Record<MediaListColumnId, number>>;

export type ListColumnFlexWeights = {
  name?: number;
  items?: number;
  size?: number;
  modified?: number;
  created?: number;
  tags?: number;
  kind?: number;
  links?: number;
  linkStatus?: number;
  originalLocation?: number;
  deletedAt?: number;
} & Partial<Record<MediaListColumnId, number>>;

/** Columns with details that are read from the files themselves. */
export type MediaListColumnId = 'dimensions' | 'duration' | 'dateTaken' | 'camera' | 'artist' | 'album' | 'bitrate';

/** Columns that exist only in the recycle bin. */
export type RecycleBinColumnId = 'originalLocation' | 'deletedAt';

/** Every column the recycle bin can show next to the name. */
export type RecycleBinListColumnId = RecycleBinColumnId | 'size' | 'kind';

export type ListReorderableColumnId
  = | 'items'
    | 'size'
    | 'modified'
    | 'created'
    | 'tags'
    | 'kind'
    | 'links'
    | 'linkStatus'
    | MediaListColumnId
    | RecycleBinColumnId;

export type ListColumnOrder = ListReorderableColumnId[];

export type ListSortColumn = 'name' | 'kind' | 'links' | 'items' | 'size' | 'modified' | 'created' | 'linkStatus' | 'tags' | MediaListColumnId | RecycleBinColumnId;

export type ListSortDirection = 'asc' | 'desc';

export type LastTabCloseBehavior = 'createDefaultTab' | 'closeWindow' | 'navigateToHomePage';

export type StartupPage = 'last' | 'home' | 'dashboard' | 'navigator';

export type StartupTabs = 'previousTabs' | 'defaultTab';

export type WindowCloseBehavior = 'keepRunning' | 'quitApp';

export type RestorableRouteName
  = 'home'
    | 'navigator'
    | 'dashboard'
    | 'settings'
    | 'extensions'
    | 'extension-page';

export type LastRoute = {
  name: RestorableRouteName;
  fullPageId: string;
};

export type DefaultDirectoryKind = 'userHome' | 'locations' | 'custom';

export type DefaultDirectorySettings = {
  kind: DefaultDirectoryKind;
  customPath: string;
};

export type SplitViewMode = 'split' | 'linked';

export type NavigatorFolderLayoutName = 'list' | 'grid';

export type NavigatorGrouping = 'none' | 'kind' | 'modified';

export function isNavigatorGrouping(value: unknown): value is NavigatorGrouping {
  return value === 'none' || value === 'kind' || value === 'modified';
}

export type NavigatorFolderSettings = {
  layout: NavigatorFolderLayoutName;
  listSortColumn: ListSortColumn | null;
  listSortDirection: ListSortDirection;
  gridSortColumn: ListSortColumn | null;
  gridSortDirection: ListSortDirection;
  showHiddenFiles: boolean;
  grouping: NavigatorGrouping;
};

export type NavigatorFolderSettingsMap = Record<string, NavigatorFolderSettings>;

export type UserSettingsNavigator = {
  lastTabCloseBehavior: LastTabCloseBehavior;
  defaultDirectory: DefaultDirectorySettings;
  boldActiveTabTitle: boolean;
  layout: NavigatorLayout;
  infoPanel: UserSettingsNavigatorInfoPanel;
  navigationPanel: UserSettingsNavigatorNavigationPanel;
  showHiddenFiles: boolean;
  browseArchives: boolean;
  splitViewMode: SplitViewMode;
  folderSettings: NavigatorFolderSettingsMap;
  folderIconTheme: NavigatorIconTheme;
  fileIconTheme: NavigatorIconTheme;
  listColumnVisibility: ListColumnVisibility;
  listColumnFillWidth: boolean;
  listColumnWidths: ListColumnWidths;
  listColumnFlexWeights: ListColumnFlexWeights;
  listColumnOrder: ListColumnOrder;
  recycleBinColumnVisibility: Record<RecycleBinListColumnId, boolean>;
  recycleBinColumnOrder: RecycleBinListColumnId[];
  listSortColumn: ListSortColumn | null;
  listSortDirection: ListSortDirection;
  gridSortColumn: ListSortColumn | null;
  gridSortDirection: ListSortDirection;
  enableBoxSelection: boolean;
  pinFavorites: boolean;
  increaseFileViewGaps: boolean;
  gridThumbnailFit: MediaFit;
  grouping: NavigatorGrouping;
  skippedShellExtensions: SkippedShellExtension[];
};

export type SkippedShellExtension = {
  id: string;
  name: string;
  hangCount: number;
};

export type UserSettingsNavigatorNavigationPanel = {
  show: boolean;
  widthPx: number | null;
};

export type UserSettingsNavigatorInfoPanel = {
  show: boolean;
  dynamicSize: boolean;
  widthPx: number | null;
  previewHeightPx: number | null;
  showFullSizeImagePreview: boolean;
  muteVideoPreviewByDefault: boolean;
  autoplayVideoPreview: boolean;
  mediaFit: MediaFit;
  autoPreviewFileTypes: InfoPanelAutoPreviewFileTypes;
  autoPreviewMaxSizeMb: number;
};

export type MediaFit = 'cover' | 'contain';

export type InfoPanelPreviewFileType = 'image' | 'video' | 'audio' | 'pdf' | 'text';

export type InfoPanelAutoPreviewFileTypes = Record<InfoPanelPreviewFileType, boolean>;

export type NavigatorLayout = {
  type: {
    title: 'compactListLayout' | 'listLayout' | 'gridLayout';
    name: 'compact-list' | 'list' | 'grid';
  };
  dirItemOptions: {
    title: {
      height: number;
    };
    directory: {
      height: number;
    };
    file: {
      height: number;
    };
  };
};
