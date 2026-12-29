// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { defineStore } from 'pinia';
import { toast } from '@/components/ui/toaster';
import { invoke } from '@tauri-apps/api/core';
import { getVersion } from '@tauri-apps/api/app';
import { ref, computed, watch, type Ref } from 'vue';
import type {
  ContextMenuContext,
  ExtensionRegistry,
  ExtensionRegistryEntry,
  ExtensionManifest,
  ExtensionActivationEvent,
  InstalledExtension,
  LoadedExtension,
  ExtensionLoadState,
  ContextMenuItemRegistration,
  SidebarPageRegistration,
  ToolbarDropdownRegistration,
  CommandRegistration,
  InstalledExtensionData,
  SharedBinaryInfo,
} from '@/types/extension';
import { getCurrentPath, getSelectedEntries } from '@/modules/extensions/context';
import externalLinks from '@/data/external-links';
import {
  EXTENSION_REGISTRY_CACHE_TTL_MS,
  getExtensionManifestUrl,
  getExtensionDownloadUrl,
  fetchGitHubTagsWithRetry,
  fetchUrlText,
  parseVersionFromTag,
  sortVersionsDescending,
  compareVersions,
  isOfficialExtension,
} from '@/data/extensions';
import { useExtensionsStorageStore } from '@/stores/storage/extensions';
import { loadExtensionRuntime, unloadExtensionRuntime, reactivateExtensionRuntime } from '@/modules/extensions/runtime/loader';
import { setPendingModalCommandTitle } from '@/modules/extensions/api/modal-state';
import { getBinaryLookupVersion } from '@/modules/extensions/utils/binary-metadata';
import {
  markGitHubRepositoryReachable,
  markGitHubRepositoryUnreachable,
} from '@/modules/extensions/utils/github-connectivity-status';
import { invokeAsExtension } from '@/modules/extensions/runtime/extension-invoke';
import {
  getContextMenuRegistrations, getKeybindingRegistrations, getCommandRegistrations, getSidebarRegistrations, getToolbarRegistrations, clearExtensionRegistrations, clearBinaryDownloadCount, clearBinaryReuseCount, parseKeybindingString,
} from '@/modules/extensions/api';
import { isBuiltinCommand, getBuiltinCommandHandler, getBuiltinCommandDefinitions } from '@/modules/extensions/builtin-commands';
import { assertValidManifestData, assertValidRegistryData } from '@/modules/extensions/runtime/validation';
import { EXTENSION_API_VERSION } from '@/modules/extensions/constants/extension-api-version';
import { checkEngineCompatibility } from '@/modules/extensions/utils/engine-compatibility';
import {
  getActivationEvents,
  getCommandIdParts,
  getFullCommandId,
  isCommandOwnedByAnotherExtension,
  matchesCommandActivationEvent,
  shouldActivateForEvent,
  shouldActivateOnStartup,
  isManifestCompatibleWithPlatform,
  assertManifestPlatformCompatibility,
  getRegistryIntegrity,
  shouldBlockCommandsForActivationEvent,
  cloneSerializableValue,
} from '@/modules/extensions/utils/manifest-utils';
import {
  dismissThemesInstalledToast,
  getExtensionDisplayName,
  showDependenciesInstalledToast,
  showExtensionReadyToast,
  type ExtensionReadyCommand,
  showThemesInstalledToast,
  showExtensionNoLongerAvailableToast,
  showExtensionBusyToast,
} from '@/modules/extensions/utils/toast-utils';
import { filterReachableRegistryEntries } from '@/modules/extensions/utils/registry-utils';
import { syncManifestBinariesForExtension } from '@/modules/extensions/runtime/manifest-binaries';
import { reconcileCustomBinaryPreferences } from '@/modules/extensions/utils/reconcile-custom-binary-preferences';
import {
  getPlatformBinaryDefinitions,
  promptBinarySetup,
  shouldPromptBinarySetupForUpdate,
} from '@/modules/extensions/utils/extension-binary-setup-state';
import { BinarySetupCancelledError, isBinarySetupCancelledError } from '@/modules/extensions/utils/binary-setup-cancelled-error';
import { validateCustomBinaryPaths } from '@/modules/extensions/utils/binary-health-check';
import { showInvalidCustomBinaryToasts } from '@/modules/extensions/utils/toast-utils';
import {
  beginExtensionInstall,
  cancelExtensionInstall as requestExtensionInstallCancel,
  endExtensionInstall,
  getExtensionInstallCancellationIdForExtension,
  isUserCancelledError,
} from '@/modules/extensions/utils/extension-install-cancellation';
import {
  clearExtensionActiveOperation,
  getPendingFolderInstalls,
  setExtensionActiveOperation,
  type ExtensionActiveOperation,
} from '@/modules/extensions/utils/extension-active-operations';
import { i18n } from '@/localization';
import type { ShortcutKeys } from '@/types/user-settings';
import type { ExtensionKeybindingWhen } from '@/types/extension';
import { clearInstalledIconThemeCache } from '@/modules/icon-theme/extension-icon-themes';
import { resetNavigatorIconThemesForExtension } from '@/modules/icon-theme/navigator-icon-theme-settings';

export const useExtensionsStore = defineStore('extensions', () => {
  const storageStore = useExtensionsStorageStore();

  const registry = ref<ExtensionRegistry | null>(null);
  const registryFetchedAt = ref<number | null>(null);
  const isFetchingRegistry = ref(false);
  const registryError = ref<string | null>(null);

  const loadedExtensions = ref<Map<string, LoadedExtension>>(new Map());
  const isInitialized = ref(false);
  const brokenExtensionIds = ref<Set<string>>(new Set());

  type VersionCacheEntry = {
    versions: string[];
    fetchedAt: number;
  };

  const extensionVersionsCache = ref<Map<string, VersionCacheEntry>>(new Map());
  const VERSIONS_CACHE_TTL_MS = 10 * 60 * 1000;
  const extensionRemoteMetadataFetchCount = ref(0);
  const isFetchingExtensionRemoteMetadata = computed(
    () => extensionRemoteMetadataFetchCount.value > 0,
  );

  const contextMenuItems = ref<ContextMenuItemRegistration[]>([]);
  const sidebarPages = ref<SidebarPageRegistration[]>([]);
  const toolbarDropdowns = ref<ToolbarDropdownRegistration[]>([]);
  const commands = ref<CommandRegistration[]>([]);
  const recentCommandIds = ref<string[]>([]);
  const MAX_RECENT_COMMANDS = 10;

  type KeybindingRegistration = {
    extensionId: string;
    commandId: string;
    keys: ShortcutKeys;
    when?: ExtensionKeybindingWhen;
  };

  type CommandShortcutRegistration = {
    extensionId: string;
    commandId: string;
    commandTitle: string;
    keys: ShortcutKeys;
    source: 'system' | 'user';
    scope: 'global' | 'local';
    when?: ExtensionKeybindingWhen;
  };

  const keybindings = ref<KeybindingRegistration[]>([]);
  let cachedAppVersion: string | null = null;

  function getCommandKeybinding(commandId: string): KeybindingRegistration | undefined {
    return keybindings.value.find(
      keybinding => keybinding.commandId === commandId && keybinding.keys.key,
    );
  }

  function getKeybindingOverride(
    extensionId: string,
    commandId: string,
    scope: 'local' | 'global',
  ) {
    const installedExtension = storageStore.extensionsData.installedExtensions[extensionId];
    return installedExtension?.settings?.keybindingOverrides?.find(
      keybinding => keybinding.commandId === commandId && (keybinding.scope ?? 'local') === scope,
    );
  }

  function getDefaultGlobalCommandShortcut(
    commandId: string,
    options?: { enabledOnly?: boolean },
  ): {
    extensionId: string;
    commandTitle: string;
    keys: ShortcutKeys;
  } | undefined {
    const runtimeCommand = commands.value.find(
      registration => registration.command.id === commandId && registration.command.shortcut,
    );

    if (runtimeCommand?.command.shortcut) {
      return {
        extensionId: runtimeCommand.extensionId,
        commandTitle: runtimeCommand.command.title,
        keys: parseKeybindingString(runtimeCommand.command.shortcut),
      };
    }

    const sourceExtensions = options?.enabledOnly
      ? enabledExtensions.value
      : installedExtensions.value;

    for (const extension of sourceExtensions) {
      const fullCommandIdPrefix = `${extension.id}.`;

      if (!commandId.startsWith(fullCommandIdPrefix)) {
        continue;
      }

      const shortCommandId = commandId.slice(fullCommandIdPrefix.length);
      const manifestCommand = extension.manifest.contributes?.commands?.find(
        command => command.id === shortCommandId && command.shortcut,
      );

      if (!manifestCommand?.shortcut) {
        continue;
      }

      return {
        extensionId: extension.id,
        commandTitle: manifestCommand.title,
        keys: parseKeybindingString(manifestCommand.shortcut),
      };
    }

    return undefined;
  }

  function getLocalCommandShortcut(commandId: string): CommandShortcutRegistration | undefined {
    const localKeybinding = getCommandKeybinding(commandId);

    if (localKeybinding?.keys.key) {
      return {
        extensionId: localKeybinding.extensionId,
        commandId: localKeybinding.commandId,
        commandTitle: commands.value.find(
          registration => registration.command.id === commandId,
        )?.command.title ?? commandId,
        keys: localKeybinding.keys,
        source: getKeybindingOverride(localKeybinding.extensionId, commandId, 'local') ? 'user' : 'system',
        scope: 'local',
        when: localKeybinding.when,
      };
    }

    return undefined;
  }

  function getGlobalCommandShortcut(commandId: string): CommandShortcutRegistration | undefined {
    const globalShortcut = getDefaultGlobalCommandShortcut(commandId);

    if (!globalShortcut?.keys.key) {
      return undefined;
    }

    const override = getKeybindingOverride(globalShortcut.extensionId, commandId, 'global');

    return {
      extensionId: globalShortcut.extensionId,
      commandId,
      commandTitle: globalShortcut.commandTitle,
      keys: override?.keys ?? globalShortcut.keys,
      source: override ? 'user' : 'system',
      scope: 'global',
    };
  }

  function getCommandShortcut(commandId: string): CommandShortcutRegistration | undefined {
    return getLocalCommandShortcut(commandId) ?? getGlobalCommandShortcut(commandId);
  }

  function getGlobalCommandShortcuts(): CommandShortcutRegistration[] {
    const commandShortcuts: CommandShortcutRegistration[] = [];
    const seenCommandIds = new Set<string>();

    for (const registration of commands.value) {
      const shortcut = getGlobalCommandShortcut(registration.command.id);

      if (!shortcut || shortcut.scope !== 'global' || seenCommandIds.has(shortcut.commandId)) {
        continue;
      }

      seenCommandIds.add(shortcut.commandId);
      commandShortcuts.push(shortcut);
    }

    for (const extension of enabledExtensions.value) {
      const manifestCommands = extension.manifest.contributes?.commands ?? [];

      for (const manifestCommand of manifestCommands) {
        const fullCommandId = `${extension.id}.${manifestCommand.id}`;

        if (seenCommandIds.has(fullCommandId)) {
          continue;
        }

        const shortcut = getGlobalCommandShortcut(fullCommandId);

        if (!shortcut || shortcut.scope !== 'global') {
          continue;
        }

        seenCommandIds.add(fullCommandId);
        commandShortcuts.push(shortcut);
      }
    }

    return commandShortcuts;
  }

  function getSidebarPageKeybinding(pageId: string): CommandShortcutRegistration | undefined {
    const pageRegistration = sidebarPages.value.find(
      registration => registration.page.id === pageId,
    );

    if (!pageRegistration?.page.shortcutCommandId) {
      return undefined;
    }

    const fullCommandId = pageRegistration.page.shortcutCommandId.includes('.')
      ? pageRegistration.page.shortcutCommandId
      : `${pageRegistration.extensionId}.${pageRegistration.page.shortcutCommandId}`;

    return getGlobalCommandShortcut(fullCommandId);
  }

  function applyKeybindingOverride(commandId: string, keys: ShortcutKeys): void {
    const keybinding = keybindings.value.find(
      registration => registration.commandId === commandId,
    );

    if (keybinding) {
      keybinding.keys = keys;
    }
  }

  function resetKeybindingOverride(commandId: string): void {
    const registeredKeybinding = getKeybindingRegistrations().find(
      registration => registration.commandId === commandId,
    );
    const keybinding = keybindings.value.find(
      registration => registration.commandId === commandId,
    );

    if (keybinding && registeredKeybinding) {
      keybinding.keys = registeredKeybinding.keys;
      keybinding.when = registeredKeybinding.when;
    }
  }

  async function getCurrentAppVersion(): Promise<string> {
    if (!cachedAppVersion) {
      cachedAppVersion = await getVersion();
    }

    return cachedAppVersion;
  }

  async function assertManifestEngineCompatibility(manifest: ExtensionManifest): Promise<void> {
    const appVersion = await getCurrentAppVersion();
    const compatibility = checkEngineCompatibility(manifest, {
      appVersion,
      extensionApiVersion: EXTENSION_API_VERSION,
    });

    if (compatibility.isCompatible) {
      return;
    }

    const requirements: string[] = [];

    if (!compatibility.isAppCompatible) {
      requirements.push(
        `Sigma File Manager ${compatibility.appRequirement} (current: ${appVersion})`,
      );
    }

    if (!compatibility.isExtensionApiCompatible && compatibility.extensionApiRequirement) {
      requirements.push(
        `extension API ${compatibility.extensionApiRequirement} (current: ${EXTENSION_API_VERSION})`,
      );
    }

    throw new Error(
      `Extension "${manifest.id}" requires ${requirements.join(' and ')}`,
    );
  }

  const installingExtensions = ref<Set<string>>(new Set());
  const extensionActiveOperations = ref<Map<string, ExtensionActiveOperation>>(new Map());
  const uninstallingExtensions = ref<Set<string>>(new Set());
  const updatingExtensions = ref<Set<string>>(new Set());
  const queuedRequests = ref<Map<string, symbol>>(new Map());
  const queuedExtensions = computed(() => new Set(queuedRequests.value.keys()));
  const togglingExtensions = ref<Set<string>>(new Set());
  const extensionEnabledOverrides = ref<Map<string, boolean>>(new Map());
  const installQueueDepth = ref(0);
  let installQueueTail: Promise<void> = Promise.resolve();
  let initPromise: Promise<void> | null = null;

  function throwIfInstallAborted(signal: AbortSignal): void {
    if (signal.aborted) throw new DOMException('Aborted', 'AbortError');
  }

  async function rollbackInstallAfterCancel(extensionId: string): Promise<void> {
    toast.dismiss(`ext-ready-${extensionId}`);

    try {
      await unloadExtension(extensionId);
    }
    catch {
    }

    try {
      await invoke('cancel_all_extension_commands', { extensionId });
    }
    catch {
    }

    try {
      await invoke('delete_extension', { extensionId });
    }
    catch {
    }

    try {
      const orphanedBinaries = await storageStore.removeAllSharedBinaryUsages(extensionId);
      await cleanupOrphanedSharedBinaries(orphanedBinaries);
    }
    catch {
    }

    try {
      if (storageStore.extensionsData.installedExtensions[extensionId]) {
        await storageStore.removeInstalledExtension(extensionId);
      }
    }
    catch {
    }

    brokenExtensionIds.value = new Set([...brokenExtensionIds.value].filter(id => id !== extensionId));
  }

  function trackActiveOperation(extensionId: string, operation: ExtensionActiveOperation): void {
    extensionActiveOperations.value = setExtensionActiveOperation(
      extensionActiveOperations.value,
      extensionId,
      operation,
    );
  }

  function untrackActiveOperation(extensionId: string): void {
    extensionActiveOperations.value = clearExtensionActiveOperation(
      extensionActiveOperations.value,
      extensionId,
    );
  }

  async function cleanupCancelledInstall(
    extensionId: string,
    persistedInstall: boolean,
    prePersistStrategy: 'rollback' | 'delete-files',
  ): Promise<void> {
    if (persistedInstall || prePersistStrategy === 'rollback') {
      await rollbackInstallAfterCancel(extensionId);
      return;
    }

    await invoke('delete_extension', { extensionId }).catch(() => {});
  }

  async function finalizeExtensionActivation(
    extensionId: string,
    manifest: ExtensionManifest,
    activationEvent: ExtensionActivationEvent,
    options: { shouldLoadOnStartup?: boolean } = {},
  ): Promise<void> {
    brokenExtensionIds.value = new Set([...brokenExtensionIds.value].filter(id => id !== extensionId));

    clearBinaryDownloadCount(extensionId);
    clearBinaryReuseCount(extensionId);

    await syncManifestBinariesForExtension(extensionId, manifest);
    await loadExtensionForEvent(extensionId, manifest, activationEvent, { allowWhenDisabled: true });

    const shouldLoadOnStartup = options.shouldLoadOnStartup ?? shouldActivateOnStartup(manifest);

    if (shouldLoadOnStartup) {
      await loadExtension(extensionId, 'onStartup');
    }
  }

  async function completeNewExtensionInstall(
    extensionId: string,
    manifest: ExtensionManifest,
    version: string,
    storageOptions: Parameters<typeof storageStore.addInstalledExtension>[3],
  ): Promise<void> {
    await storageStore.addInstalledExtension(extensionId, version, manifest, storageOptions);
    clearInstalledIconThemeCache();
    await finalizeExtensionActivation(extensionId, manifest, 'onInstall');
    await storageStore.completeExtensionInstall(extensionId);
    showExtensionReadyToast(extensionId, getPrimaryCommand(extensionId, manifest));
    showThemesInstalledToast(extensionId, manifest);
  }

  function getPrimaryCommand(extensionId: string, manifest: ExtensionManifest): ExtensionReadyCommand | undefined {
    const manifestCommand = manifest.contributes?.commands?.[0];

    if (!manifestCommand) {
      return undefined;
    }

    const commandId = getFullCommandId(extensionId, manifestCommand.id);
    const registration = commands.value.find(
      entry => entry.extensionId === extensionId
        && getFullCommandId(extensionId, entry.command.id) === commandId,
    );

    return {
      title: registration?.command.title ?? manifestCommand.title,
      run: () => executeCommand(commandId),
    };
  }

  async function runInInstallQueue<T>(task: () => Promise<T>): Promise<T> {
    installQueueDepth.value += 1;
    const previous = installQueueTail;
    let resolveNext!: () => void;
    const next = new Promise<void>((resolve) => {
      resolveNext = resolve;
    });
    installQueueTail = next;

    try {
      await previous;
      return await task();
    }
    finally {
      installQueueDepth.value -= 1;
      resolveNext();
    }
  }

  /** Runs tasks one at a time. Canceling a waiting one removes its request, so it rejects on its turn. */
  async function runQueuedExtensionTask(
    extensionId: string,
    activeExtensions: Ref<Set<string>>,
    task: () => Promise<void>,
  ): Promise<void> {
    if (
      queuedRequests.value.has(extensionId)
      || installingExtensions.value.has(extensionId)
      || updatingExtensions.value.has(extensionId)
      || uninstallingExtensions.value.has(extensionId)
    ) {
      return;
    }

    const request = Symbol(extensionId);
    queuedRequests.value.set(extensionId, request);

    await runInInstallQueue(async () => {
      if (queuedRequests.value.get(extensionId) !== request) {
        throw new DOMException('Aborted', 'AbortError');
      }

      queuedRequests.value.delete(extensionId);
      activeExtensions.value.add(extensionId);

      try {
        await task();
      }
      finally {
        activeExtensions.value.delete(extensionId);
      }
    });
  }

  const isAnyInstallInProgress = computed(() => installQueueDepth.value > 0);
  const pendingFolderInstalls = computed(() => {
    const installedExtensionIds = new Set(Object.keys(storageStore.extensionsData.installedExtensions));
    return getPendingFolderInstalls(extensionActiveOperations.value, installedExtensionIds);
  });
  const pendingExtensionLoads = new Map<string, Promise<void>>();
  const extensionLoadGeneration = new Map<string, number>();

  async function cleanupOrphanedSharedBinaries(orphanedBinaries: SharedBinaryInfo[]): Promise<void> {
    for (const orphanedBinary of orphanedBinaries) {
      try {
        await invoke('remove_shared_binary', {
          binaryId: orphanedBinary.id,
          version: getBinaryLookupVersion(orphanedBinary) ?? null,
        });
      }
      catch (error) {
        console.warn(`Deferred cleanup for orphaned shared binary ${orphanedBinary.id}:`, error);
      }
    }
  }

  function createExtensionStorageSnapshot(extensionId: string): {
    installedExtension: InstalledExtensionData;
    sharedBinaries: Record<string, SharedBinaryInfo>;
  } {
    const installedExtension = storageStore.extensionsData.installedExtensions[extensionId];

    if (!installedExtension) {
      throw new Error(`Extension not installed: ${extensionId}`);
    }

    return {
      installedExtension: cloneSerializableValue(installedExtension),
      sharedBinaries: cloneSerializableValue(storageStore.extensionsData.sharedBinaries),
    };
  }

  const availableExtensions = computed(() => {
    if (!registry.value) return [];
    return registry.value.extensions;
  });

  const installedExtensions = computed((): InstalledExtension[] => {
    const installed: InstalledExtension[] = [];
    const storageData = storageStore.extensionsData;

    for (const [extensionId, data] of Object.entries(storageData.installedExtensions)) {
      const registryEntry = registry.value?.extensions.find(
        extension => extension.id === extensionId,
      );

      installed.push({
        id: extensionId,
        version: data.version,
        enabled: data.enabled,
        autoUpdate: data.autoUpdate ?? true,
        installedAt: data.installedAt,
        manifest: data.manifest,
        settings: data.settings,
        registryEntry,
        isLocal: data.isLocal,
        localSourcePath: data.localSourcePath,
        installPendingDependencies: data.installPendingDependencies,
      });
    }

    return installed;
  });

  const enabledExtensions = computed(() => {
    return installedExtensions.value.filter(
      extension => extension.enabled && !extension.installPendingDependencies,
    );
  });

  const enabledIconThemeContributorsSignature = computed(() => {
    return enabledExtensions.value
      .filter(extension => extension.manifest.contributes?.iconThemes?.length)
      .map((extension) => {
        const iconThemeManifest = JSON.stringify(extension.manifest.contributes?.iconThemes ?? []);
        return `${extension.id}:${extension.version}:${extension.installedAt}:${iconThemeManifest}`;
      })
      .sort()
      .join('|');
  });

  const featuredExtensions = computed(() => {
    return availableExtensions.value.filter(extension => extension.featured);
  });

  const officialExtensions = computed(() => {
    return availableExtensions.value.filter(extension => isOfficialExtension(extension.repository));
  });

  function isExtensionOfficial(extensionId: string): boolean {
    const extension = availableExtensions.value.find(
      ext => ext.id === extensionId,
    );
    if (!extension) return false;
    return isOfficialExtension(extension.repository);
  }

  async function fetchExtensionVersions(repository: string): Promise<string[]> {
    const cached = extensionVersionsCache.value.get(repository);

    if (cached && Date.now() - cached.fetchedAt < VERSIONS_CACHE_TTL_MS) {
      return cached.versions;
    }

    extensionRemoteMetadataFetchCount.value += 1;

    try {
      const tagNames = await fetchGitHubTagsWithRetry(repository);
      markGitHubRepositoryReachable();
      const versions: string[] = [];

      for (const tagName of tagNames) {
        const version = parseVersionFromTag(tagName);

        if (version) {
          versions.push(version);
        }
      }

      const sortedVersions = sortVersionsDescending(versions);

      extensionVersionsCache.value.set(repository, {
        versions: sortedVersions,
        fetchedAt: Date.now(),
      });

      return sortedVersions;
    }
    catch (error) {
      markGitHubRepositoryUnreachable(repository, error);
      console.warn(`Error fetching versions for ${repository}:`, error);
      return cached?.versions ?? [];
    }
    finally {
      extensionRemoteMetadataFetchCount.value -= 1;
    }
  }

  async function getLatestVersion(repository: string): Promise<string | null> {
    const versions = await fetchExtensionVersions(repository);
    return versions.length > 0 ? versions[0] : null;
  }

  function getCachedVersions(repository: string): string[] {
    return extensionVersionsCache.value.get(repository)?.versions ?? [];
  }

  function getCachedLatestVersion(repository: string): string | null {
    const versions = getCachedVersions(repository);
    return versions.length > 0 ? versions[0] : null;
  }

  const isRegistryCacheValid = computed(() => {
    if (!registry.value || !registryFetchedAt.value) return false;
    return Date.now() - registryFetchedAt.value < EXTENSION_REGISTRY_CACHE_TTL_MS;
  });

  async function fetchRegistry(forceRefresh = false): Promise<void> {
    if (isFetchingRegistry.value) return;

    if (!forceRefresh && isRegistryCacheValid.value) return;

    isFetchingRegistry.value = true;
    registryError.value = null;

    try {
      const response = await fetchUrlText(externalLinks.extensionsRegistryUrl);

      if (!response.ok) {
        throw new Error(`Failed to fetch registry: ${response.status}`);
      }

      markGitHubRepositoryReachable();

      const parsedData = JSON.parse(response.body) as unknown;
      assertValidRegistryData(parsedData);
      const data = parsedData as ExtensionRegistry;
      const reachableExtensions = await filterReachableRegistryEntries(data.extensions);
      const filteredRegistry = reachableExtensions.length === data.extensions.length
        ? data
        : {
            ...data,
            extensions: reachableExtensions,
          };
      registry.value = filteredRegistry;
      registryFetchedAt.value = Date.now();

      await storageStore.updateRegistryCache(filteredRegistry);
      await removeUnapprovedInstalledExtensions(filteredRegistry);
    }
    catch (error) {
      markGitHubRepositoryUnreachable('registry', error);
      registryError.value = error instanceof Error ? error.message : String(error);

      const cached = storageStore.extensionsData.registryCache;

      if (cached && !registry.value) {
        try {
          assertValidRegistryData(cached.data);
          registry.value = cached.data;
          registryFetchedAt.value = cached.fetchedAt;
          registryError.value = null;
        }
        catch {
        }
      }
    }
    finally {
      isFetchingRegistry.value = false;
    }
  }

  async function fetchExtensionManifest(
    source: Pick<ExtensionRegistryEntry, 'repository' | 'releaseMetadata'>,
    version?: string,
  ): Promise<ExtensionManifest> {
    let targetVersion = version;

    if (!targetVersion) {
      targetVersion = await getLatestVersion(source.repository) ?? undefined;
    }

    if (targetVersion) {
      const manifestUrl = source.releaseMetadata?.[targetVersion]?.manifest
        || getExtensionManifestUrl(source.repository, `v${targetVersion}`);
      const response = await fetchUrlText(manifestUrl);

      if (response.ok) {
        const parsedManifest = JSON.parse(response.body) as unknown;
        assertValidManifestData(parsedManifest);
        return parsedManifest as ExtensionManifest;
      }

      throw new Error(
        `Failed to fetch manifest for version ${targetVersion}: ${response.status}. `
        + `Manifest must match the installed code to avoid permission or compatibility mismatches.`,
      );
    }

    const mainBranchUrl = getExtensionManifestUrl(source.repository, 'main');
    const mainResponse = await fetchUrlText(mainBranchUrl);

    if (!mainResponse.ok) {
      throw new Error(`Failed to fetch manifest: ${mainResponse.status}`);
    }

    const parsedManifest = JSON.parse(mainResponse.body) as unknown;
    assertValidManifestData(parsedManifest);
    return parsedManifest as ExtensionManifest;
  }

  async function ensureBinarySetupConfirmed(
    extensionId: string,
    extensionName: string,
    manifest: ExtensionManifest,
  ): Promise<void> {
    const platformBinaries = await getPlatformBinaryDefinitions(manifest);

    if (platformBinaries.length === 0) {
      return;
    }

    const confirmed = await promptBinarySetup(extensionId, extensionName, manifest, 'install');

    if (!confirmed) {
      throw new BinarySetupCancelledError();
    }
  }

  async function runCustomBinaryHealthCheck(): Promise<void> {
    const invalidBinaries = await validateCustomBinaryPaths();
    showInvalidCustomBinaryToasts(invalidBinaries);
  }

  async function ensureExtensionBinariesHealthy(extensionId: string, manifest: ExtensionManifest): Promise<void> {
    const storageStore = useExtensionsStorageStore();
    const preferences = storageStore.extensionsData.customBinaryPreferences;
    const manifestBinaryIds = new Set((manifest.binaries ?? []).map(binaryDefinition => binaryDefinition.id));
    const hasCustomBinary = Object.entries(preferences).some(([binaryId, preference]) => {
      return manifestBinaryIds.has(binaryId) && preference.mode === 'custom';
    });

    if (!hasCustomBinary) {
      return;
    }

    const invalidBinaries = await validateCustomBinaryPaths();
    const relevantInvalidBinaries = invalidBinaries.filter(
      invalidBinary => invalidBinary.affectedExtensionIds.includes(extensionId),
    );

    if (relevantInvalidBinaries.length > 0) {
      showInvalidCustomBinaryToasts(relevantInvalidBinaries);
    }
  }

  async function installExtension(
    extensionId: string,
    version?: string,
  ): Promise<void> {
    return runQueuedExtensionTask(extensionId, installingExtensions, async () => {
      const registryEntry = availableExtensions.value.find(
        extension => extension.id === extensionId,
      );

      if (!registryEntry) {
        throw new Error(`Extension not found in registry: ${extensionId}`);
      }

      const { cancellationId, signal } = await beginExtensionInstall(extensionId);
      trackActiveOperation(extensionId, { kind: 'registry-install' });

      let persistedInstall = false;

      try {
        const wasAlreadyLoaded = loadedExtensions.value.has(extensionId);

        if (wasAlreadyLoaded) {
          await unloadExtension(extensionId);
          await invoke('cancel_all_extension_commands', { extensionId });
        }

        let targetVersion = version;

        if (!targetVersion) {
          targetVersion = await getLatestVersion(registryEntry.repository) ?? undefined;
        }

        if (!targetVersion) {
          throw new Error(`Could not determine version to install for: ${extensionId}`);
        }

        throwIfInstallAborted(signal);

        const manifest = await fetchExtensionManifest(registryEntry, targetVersion);
        await assertManifestEngineCompatibility(manifest);
        assertManifestPlatformCompatibility(manifest);

        throwIfInstallAborted(signal);

        await ensureBinarySetupConfirmed(
          extensionId,
          manifest.name || getExtensionDisplayName(extensionId),
          manifest,
        );

        throwIfInstallAborted(signal);

        const downloadUrl = getExtensionDownloadUrl(registryEntry.repository, targetVersion);

        await invoke('download_extension', {
          extensionId,
          downloadUrl,
          version: targetVersion,
          integrity: getRegistryIntegrity(registryEntry, targetVersion) ?? null,
          cancellationId,
        });

        throwIfInstallAborted(signal);

        try {
          await completeNewExtensionInstall(extensionId, manifest, targetVersion, {
            installPendingDependencies: true,
          });
          persistedInstall = true;
        }
        catch (storageError) {
          await invoke('delete_extension', { extensionId }).catch(() => {});
          throw storageError;
        }
      }
      catch (error) {
        if (signal.aborted || isUserCancelledError(error) || isBinarySetupCancelledError(error)) {
          await cleanupCancelledInstall(extensionId, persistedInstall, 'rollback');
          return;
        }

        if (persistedInstall) {
          await cleanupCancelledInstall(extensionId, true, 'rollback');
        }

        throw error;
      }
      finally {
        await endExtensionInstall(extensionId);
        untrackActiveOperation(extensionId);
      }
    });
  }

  async function cancelInstallExtension(extensionId: string): Promise<void> {
    if (queuedRequests.value.delete(extensionId)) {
      return;
    }

    await requestExtensionInstallCancel(extensionId);
  }

  type LocalExtensionInstallResult = {
    success: boolean;
    extension_id?: string;
    version?: string;
    error?: string;
  };

  type LocalExtensionManifestPreview = {
    extensionId: string;
    name?: string;
    version: string;
  };

  async function installLocalExtension(sourcePath: string): Promise<void> {
    return runInInstallQueue(async () => {
      const manifestPreview = await invoke<LocalExtensionManifestPreview>('read_local_extension_manifest', {
        sourcePath,
      });
      const extensionId = manifestPreview.extensionId;
      const folderInstallDisplayName = manifestPreview.name
        || extensionId.split('.').pop()
        || extensionId;

      const { signal } = await beginExtensionInstall(extensionId);
      installingExtensions.value.add(extensionId);
      trackActiveOperation(extensionId, {
        kind: 'folder-install',
        displayName: folderInstallDisplayName,
      });

      let persistedInstall = false;

      try {
        throwIfInstallAborted(signal);

        const result = await invoke<LocalExtensionInstallResult>('install_local_extension', {
          sourcePath,
          cancellationId: getExtensionInstallCancellationIdForExtension(extensionId),
        });

        if (!result.success || !result.extension_id) {
          throw new Error(result.error || 'Failed to install local extension');
        }

        if (result.extension_id !== extensionId) {
          throw new Error(`Local extension id changed from "${extensionId}" to "${result.extension_id}". Reinstall from folder instead.`);
        }

        const wasAlreadyLoaded = loadedExtensions.value.has(extensionId);

        if (wasAlreadyLoaded) {
          await unloadExtension(extensionId);
          await invoke('cancel_all_extension_commands', { extensionId });
        }

        throwIfInstallAborted(signal);

        const manifestJson = await invokeAsExtension<string>(extensionId, 'read_extension_manifest', {
          extensionId,
        });
        const parsedManifest = JSON.parse(manifestJson) as unknown;
        assertValidManifestData(parsedManifest);
        const manifest = parsedManifest as ExtensionManifest;
        await assertManifestEngineCompatibility(manifest);

        throwIfInstallAborted(signal);

        await ensureBinarySetupConfirmed(
          extensionId,
          manifest.name || folderInstallDisplayName,
          manifest,
        );

        throwIfInstallAborted(signal);

        await completeNewExtensionInstall(extensionId, manifest, manifest.version, {
          isLocal: true,
          localSourcePath: sourcePath,
          installPendingDependencies: true,
        });
        persistedInstall = true;
      }
      catch (error) {
        if (signal.aborted || isUserCancelledError(error) || isBinarySetupCancelledError(error)) {
          await cleanupCancelledInstall(extensionId, persistedInstall, 'delete-files');
          return;
        }

        if (persistedInstall) {
          await cleanupCancelledInstall(extensionId, true, 'delete-files');
        }

        throw error;
      }
      finally {
        await endExtensionInstall(extensionId);
        installingExtensions.value.delete(extensionId);
        untrackActiveOperation(extensionId);
      }
    });
  }

  async function refreshLocalExtension(extensionId: string): Promise<void> {
    return runInInstallQueue(async () => {
      const extensionData = storageStore.extensionsData.installedExtensions[extensionId];

      if (!extensionData?.isLocal || !extensionData.localSourcePath) {
        throw new Error('Extension is not a local extension or source path is missing');
      }

      const sourcePath = extensionData.localSourcePath;
      const rollbackSnapshot = createExtensionStorageSnapshot(extensionId);

      const { signal } = await beginExtensionInstall(extensionId);
      installingExtensions.value.add(extensionId);
      trackActiveOperation(extensionId, { kind: 'folder-refresh' });

      try {
        await unloadExtension(extensionId);
        await invoke('cancel_all_extension_commands', { extensionId });

        throwIfInstallAborted(signal);

        const result = await invoke<LocalExtensionInstallResult>('install_local_extension', {
          sourcePath,
          expectedExtensionId: extensionId,
          cancellationId: getExtensionInstallCancellationIdForExtension(extensionId),
        });

        if (!result.success || !result.extension_id) {
          throw new Error(result.error || 'Failed to refresh local extension');
        }

        if (result.extension_id !== extensionId) {
          throw new Error(`Local extension id changed from "${extensionId}" to "${result.extension_id}". Reinstall from folder instead.`);
        }

        throwIfInstallAborted(signal);

        const manifestJson = await invokeAsExtension<string>(extensionId, 'read_extension_manifest', {
          extensionId,
        });
        const parsedManifest = JSON.parse(manifestJson) as unknown;
        assertValidManifestData(parsedManifest);
        const manifest = parsedManifest as ExtensionManifest;
        await assertManifestEngineCompatibility(manifest);

        throwIfInstallAborted(signal);

        await storageStore.refreshLocalExtension(extensionId, manifest.version, manifest);
        clearInstalledIconThemeCache();

        const orphanedBinaries = await storageStore.removeAllSharedBinaryUsages(extensionId);
        await cleanupOrphanedSharedBinaries(orphanedBinaries);

        await storageStore.clearExtensionBinaryStorage(extensionId);

        await finalizeExtensionActivation(extensionId, manifest, 'onUpdate', {
          shouldLoadOnStartup: extensionData.enabled && shouldActivateOnStartup(manifest),
        });

        showThemesInstalledToast(extensionId, manifest);
      }
      catch (error) {
        await storageStore.restoreExtensionSnapshot(
          extensionId,
          rollbackSnapshot.installedExtension,
          rollbackSnapshot.sharedBinaries,
        );

        if (extensionData.enabled && shouldActivateOnStartup(extensionData.manifest)) {
          try {
            await loadExtension(extensionId, 'onStartup');
          }
          catch (reloadError) {
            console.error(`Failed to restore extension ${extensionId} after refresh failure:`, reloadError);
          }
        }

        if (!signal.aborted && !isUserCancelledError(error)) {
          throw error;
        }
      }
      finally {
        await endExtensionInstall(extensionId);
        installingExtensions.value.delete(extensionId);
        untrackActiveOperation(extensionId);
      }
    });
  }

  async function removeInstalledExtension(
    extensionId: string,
    options: { runUninstallHook?: boolean } = {},
  ): Promise<void> {
    if (uninstallingExtensions.value.has(extensionId)) return;

    queuedRequests.value.delete(extensionId);
    uninstallingExtensions.value.add(extensionId);

    try {
      await runInInstallQueue(async () => {
        const shouldRunUninstallHook = options.runUninstallHook ?? true;
        const installed = installedExtensions.value.find(
          extension => extension.id === extensionId,
        );

        if (shouldRunUninstallHook && installed) {
          await loadExtensionForEvent(
            extensionId,
            installed.manifest,
            'onUninstall',
            { allowWhenDisabled: true },
          );
        }

        await unloadExtension(extensionId);
        await invoke('cancel_all_extension_commands', { extensionId });

        await invoke('delete_extension', { extensionId });

        const orphanedBinaries = await storageStore.removeAllSharedBinaryUsages(extensionId);
        await cleanupOrphanedSharedBinaries(orphanedBinaries);

        await storageStore.removeInstalledExtension(extensionId);
        dismissThemesInstalledToast(extensionId);
        clearInstalledIconThemeCache();

        if (installed?.manifest.contributes?.iconThemes?.length) {
          await resetNavigatorIconThemesForExtension(extensionId);
        }

        brokenExtensionIds.value = new Set([...brokenExtensionIds.value].filter(id => id !== extensionId));

        filterRecentCommandsToExisting();
      });
    }
    finally {
      uninstallingExtensions.value.delete(extensionId);
    }
  }

  async function uninstallExtension(extensionId: string): Promise<void> {
    await removeInstalledExtension(extensionId);
  }

  async function updateExtension(
    extensionId: string,
    version?: string,
  ): Promise<void> {
    return runQueuedExtensionTask(extensionId, updatingExtensions, async () => {
      const installed = installedExtensions.value.find(
        extension => extension.id === extensionId,
      );

      if (!installed) {
        throw new Error(`Extension not installed: ${extensionId}`);
      }

      const rollbackSnapshot = createExtensionStorageSnapshot(extensionId);
      const { cancellationId, signal } = await beginExtensionInstall(extensionId);

      try {
        await unloadExtension(extensionId);
        await invoke('cancel_all_extension_commands', { extensionId });

        const registryEntry = availableExtensions.value.find(
          extension => extension.id === extensionId,
        );

        if (!registryEntry) {
          throw new Error(`Extension not found in registry: ${extensionId}`);
        }

        let targetVersion = version;

        if (!targetVersion) {
          targetVersion = await getLatestVersion(registryEntry.repository) ?? undefined;
        }

        if (!targetVersion) {
          throw new Error(`Could not determine version to update to for: ${extensionId}`);
        }

        throwIfInstallAborted(signal);

        const manifest = await fetchExtensionManifest(registryEntry, targetVersion);
        await assertManifestEngineCompatibility(manifest);
        assertManifestPlatformCompatibility(manifest);

        throwIfInstallAborted(signal);

        const platformBinaries = await getPlatformBinaryDefinitions(manifest);

        if (shouldPromptBinarySetupForUpdate(installed.manifest, manifest, platformBinaries)) {
          await ensureBinarySetupConfirmed(
            extensionId,
            manifest.name || getExtensionDisplayName(extensionId),
            manifest,
          );
        }

        throwIfInstallAborted(signal);

        const downloadUrl = getExtensionDownloadUrl(registryEntry.repository, targetVersion);

        await invoke('download_extension', {
          extensionId,
          downloadUrl,
          version: targetVersion,
          integrity: getRegistryIntegrity(registryEntry, targetVersion) ?? null,
          cancellationId,
        });

        throwIfInstallAborted(signal);

        await storageStore.updateInstalledExtension(extensionId, targetVersion, manifest);
        clearInstalledIconThemeCache();
        brokenExtensionIds.value = new Set([...brokenExtensionIds.value].filter(id => id !== extensionId));

        clearBinaryDownloadCount(extensionId);
        clearBinaryReuseCount(extensionId);

        const orphanedBinaries = await storageStore.removeAllSharedBinaryUsages(extensionId);
        await cleanupOrphanedSharedBinaries(orphanedBinaries);

        await storageStore.clearExtensionBinaryStorage(extensionId);
        await syncManifestBinariesForExtension(extensionId, manifest);

        await loadExtensionForEvent(
          extensionId,
          manifest,
          'onUpdate',
          { allowWhenDisabled: !installed.enabled },
        );

        if (installed.enabled && shouldActivateOnStartup(manifest)) {
          await loadExtension(extensionId, 'onStartup');
        }

        showDependenciesInstalledToast(extensionId);
        showThemesInstalledToast(extensionId, manifest);
      }
      catch (error) {
        await storageStore.restoreExtensionSnapshot(
          extensionId,
          rollbackSnapshot.installedExtension,
          rollbackSnapshot.sharedBinaries,
        );

        if (installed.enabled && shouldActivateOnStartup(installed.manifest)) {
          try {
            await loadExtension(extensionId, 'onStartup');
          }
          catch (reloadError) {
            console.error(`Failed to restore extension ${extensionId} after update failure:`, reloadError);
          }
        }

        if (!signal.aborted && !isUserCancelledError(error) && !isBinarySetupCancelledError(error)) {
          throw error;
        }
      }
      finally {
        await endExtensionInstall(extensionId);
      }
    });
  }

  async function enableExtension(extensionId: string): Promise<void> {
    await storageStore.setExtensionEnabled(extensionId, true);
    clearInstalledIconThemeCache();
    const installed = installedExtensions.value.find(
      extension => extension.id === extensionId,
    );

    if (!installed) return;

    await loadExtension(extensionId, 'onEnable');

    if (shouldActivateOnStartup(installed.manifest)) {
      await loadExtension(extensionId, 'onStartup');
    }
  }

  async function disableExtension(extensionId: string): Promise<void> {
    const installed = installedExtensions.value.find(
      extension => extension.id === extensionId,
    );

    if (installed) {
      await loadExtensionForEvent(extensionId, installed.manifest, 'onDisable', { allowWhenDisabled: true });
    }

    await unloadExtension(extensionId);
    await storageStore.setExtensionEnabled(extensionId, false);
    clearInstalledIconThemeCache();
  }

  function getExtensionEnabledForDisplay(extensionId: string): boolean {
    const optimisticEnabled = extensionEnabledOverrides.value.get(extensionId);

    if (optimisticEnabled !== undefined) {
      return optimisticEnabled;
    }

    const installed = installedExtensions.value.find(
      extension => extension.id === extensionId,
    );

    return installed?.enabled ?? false;
  }

  async function toggleExtensionEnabled(extensionId: string): Promise<void> {
    if (togglingExtensions.value.has(extensionId)) {
      return;
    }

    const installed = installedExtensions.value.find(
      extension => extension.id === extensionId && !extension.installPendingDependencies,
    );

    if (!installed) {
      return;
    }

    const currentEnabled = getExtensionEnabledForDisplay(extensionId);
    const nextEnabled = !currentEnabled;

    togglingExtensions.value.add(extensionId);
    extensionEnabledOverrides.value.set(extensionId, nextEnabled);

    try {
      if (currentEnabled) {
        await disableExtension(extensionId);
      }
      else {
        await enableExtension(extensionId);
      }
    }
    finally {
      togglingExtensions.value.delete(extensionId);
      extensionEnabledOverrides.value.delete(extensionId);
    }
  }

  async function loadExtensionForEvent(
    extensionId: string,
    manifest: ExtensionManifest,
    activationEvent: ExtensionActivationEvent,
    options?: { allowWhenDisabled?: boolean },
  ): Promise<void> {
    const installed = installedExtensions.value.find(
      extension => extension.id === extensionId,
    );

    if (!installed && !options?.allowWhenDisabled) {
      throw new Error(`Extension not installed: ${extensionId}`);
    }

    if (!options?.allowWhenDisabled && installed && !installed.enabled) return;

    if (!shouldActivateForEvent(manifest, extensionId, activationEvent)) return;

    await ensureExtensionBinariesHealthy(extensionId, manifest);

    const existing = loadedExtensions.value.get(extensionId);
    if (existing && existing.state === 'loaded') return;

    const pendingLoad = pendingExtensionLoads.get(extensionId);

    if (pendingLoad) {
      await pendingLoad;
      return;
    }

    const loadState: LoadedExtension = {
      id: extensionId,
      state: 'loading' as ExtensionLoadState,
      activationEvent,
    };

    loadedExtensions.value.set(extensionId, loadState);

    const generation = (extensionLoadGeneration.get(extensionId) ?? 0) + 1;
    extensionLoadGeneration.set(extensionId, generation);

    const loadPromise = (async () => {
      try {
        await loadExtensionCode(extensionId, manifest, activationEvent);

        if (extensionLoadGeneration.get(extensionId) !== generation) {
          await unloadExtensionRuntime(extensionId);
          return;
        }

        loadState.state = 'loaded';
        loadedExtensions.value.set(extensionId, loadState);
      }
      catch (error) {
        if (extensionLoadGeneration.get(extensionId) !== generation) return;

        loadState.state = 'error';
        loadState.error = error instanceof Error ? error.message : String(error);
        loadedExtensions.value.set(extensionId, loadState);
        throw error;
      }
      finally {
        pendingExtensionLoads.delete(extensionId);
      }
    })();

    pendingExtensionLoads.set(extensionId, loadPromise);
    await loadPromise;
  }

  async function loadExtension(
    extensionId: string,
    activationEvent: ExtensionActivationEvent = 'onStartup',
  ): Promise<void> {
    const installed = installedExtensions.value.find(
      extension => extension.id === extensionId,
    );

    if (!installed) {
      throw new Error(`Extension not installed: ${extensionId}`);
    }

    await assertManifestEngineCompatibility(installed.manifest);
    await loadExtensionForEvent(extensionId, installed.manifest, activationEvent);
  }

  async function loadExtensionCode(
    extensionId: string,
    manifest: ExtensionManifest,
    activationEvent: ExtensionActivationEvent,
  ): Promise<void> {
    await loadExtensionRuntime(extensionId, manifest, activationEvent);

    syncRegistrationsFromApi();
  }

  function syncRegistrationsFromApi(): void {
    const apiRegistrations = getContextMenuRegistrations();

    for (const registration of apiRegistrations) {
      const exists = contextMenuItems.value.some(
        item => item.extensionId === registration.extensionId && item.item.id === registration.item.id,
      );

      if (!exists) {
        contextMenuItems.value.push({
          extensionId: registration.extensionId,
          item: registration.item,
          handler: registration.handler,
        });
      }
    }

    const apiKeybindings = getKeybindingRegistrations();

    for (const keybinding of apiKeybindings) {
      const exists = keybindings.value.some(
        kb => kb.extensionId === keybinding.extensionId && kb.commandId === keybinding.commandId,
      );

      if (!exists) {
        const installedExtension = storageStore.extensionsData.installedExtensions[keybinding.extensionId];
        const override = installedExtension?.settings?.keybindingOverrides?.find((keybindingOverride) => {
          return keybindingOverride.commandId === keybinding.commandId
            && (keybindingOverride.scope ?? 'local') === 'local';
        });

        keybindings.value.push({
          extensionId: keybinding.extensionId,
          commandId: keybinding.commandId,
          keys: override?.keys || keybinding.keys,
          when: keybinding.when,
        });
      }
    }

    const apiCommands = getCommandRegistrations();

    for (const registration of apiCommands) {
      const exists = commands.value.some(
        cmd => cmd.extensionId === registration.extensionId && cmd.command.id === registration.command.id,
      );

      if (!exists) {
        commands.value.push({
          extensionId: registration.extensionId,
          command: registration.command,
          handler: registration.handler,
        });
      }
    }

    const apiSidebarPages = getSidebarRegistrations();

    for (const registration of apiSidebarPages) {
      const fullPageId = registration.page.id;
      const exists = sidebarPages.value.some(
        page => page.extensionId === registration.extensionId && page.page.id === fullPageId,
      );

      if (!exists) {
        sidebarPages.value.push({
          extensionId: registration.extensionId,
          page: registration.page,
        });
      }
    }

    const apiToolbarDropdowns = getToolbarRegistrations();

    for (const registration of apiToolbarDropdowns) {
      const exists = toolbarDropdowns.value.some(
        dropdown =>
          dropdown.extensionId === registration.extensionId
          && dropdown.dropdown.id === registration.dropdown.id,
      );

      if (!exists) {
        toolbarDropdowns.value.push({
          extensionId: registration.extensionId,
          dropdown: registration.dropdown,
          handlers: registration.handlers,
        });
      }
    }
  }

  async function unloadExtension(extensionId: string): Promise<void> {
    const loaded = loadedExtensions.value.get(extensionId);

    if (!loaded) return;

    extensionLoadGeneration.set(extensionId, (extensionLoadGeneration.get(extensionId) ?? 0) + 1);
    pendingExtensionLoads.delete(extensionId);

    await unloadExtensionRuntime(extensionId);

    clearExtensionRegistrations(extensionId);

    contextMenuItems.value = contextMenuItems.value.filter(
      item => item.extensionId !== extensionId,
    );

    sidebarPages.value = sidebarPages.value.filter(
      page => page.extensionId !== extensionId,
    );

    toolbarDropdowns.value = toolbarDropdowns.value.filter(
      dropdown => dropdown.extensionId !== extensionId,
    );

    commands.value = commands.value.filter(
      command => command.extensionId !== extensionId,
    );

    keybindings.value = keybindings.value.filter(
      keybinding => keybinding.extensionId !== extensionId,
    );

    loadedExtensions.value.delete(extensionId);
  }

  let localeReloadInProgress: Promise<void> | null = null;

  async function reloadExtensionsLocale(): Promise<void> {
    if (localeReloadInProgress) {
      await localeReloadInProgress;
    }

    let resolveReload!: () => void;
    localeReloadInProgress = new Promise<void>((resolve) => {
      resolveReload = resolve;
    });

    try {
      await reloadExtensionsLocaleUnsafe();
    }
    finally {
      localeReloadInProgress = null;
      resolveReload();
    }
  }

  async function reloadExtensionsLocaleUnsafe(): Promise<void> {
    const loadedIds = [...loadedExtensions.value.keys()];

    for (const extensionId of loadedIds) {
      const loaded = loadedExtensions.value.get(extensionId);

      if (!loaded || loaded.state !== 'loaded') continue;

      contextMenuItems.value = contextMenuItems.value.filter(
        item => item.extensionId !== extensionId,
      );
      sidebarPages.value = sidebarPages.value.filter(
        page => page.extensionId !== extensionId,
      );
      toolbarDropdowns.value = toolbarDropdowns.value.filter(
        dropdown => dropdown.extensionId !== extensionId,
      );
      commands.value = commands.value.filter(
        command => command.extensionId !== extensionId,
      );

      try {
        await reactivateExtensionRuntime(extensionId);
      }
      catch (error) {
        console.error(`Failed to reload locale for extension ${extensionId}:`, error);
        await unloadExtension(extensionId);
        continue;
      }

      syncRegistrationsFromApi();
    }
  }

  function isCommandOwnedByAnotherEnabledExtension(commandId: string, currentExtensionId: string): boolean {
    return isCommandOwnedByAnotherExtension(
      commandId,
      currentExtensionId,
      enabledExtensions.value.map(extension => extension.id),
    );
  }

  async function activateExtensionsForCommand(commandId: string): Promise<boolean> {
    let didActivate = false;

    for (const extension of enabledExtensions.value) {
      if (isCommandOwnedByAnotherEnabledExtension(commandId, extension.id)) {
        continue;
      }

      const { fullCommandId } = getCommandIdParts(extension.id, commandId);
      const activationEvent = `onCommand:${fullCommandId}` as ExtensionActivationEvent;

      if (!matchesCommandActivationEvent(getActivationEvents(extension.manifest), extension.id, fullCommandId)) {
        continue;
      }

      await loadExtensionForEvent(extension.id, extension.manifest, activationEvent);
      didActivate = true;
    }

    return didActivate;
  }

  function findInstalledExtensionForCommand(commandId: string): InstalledExtension | undefined {
    const registration = commands.value.find(
      cmd => `${cmd.extensionId}.${cmd.command.id}` === commandId
        || cmd.command.id === commandId,
    );

    if (registration) {
      return installedExtensions.value.find(
        extension => extension.id === registration.extensionId,
      );
    }

    for (const extension of enabledExtensions.value) {
      if (isCommandOwnedByAnotherEnabledExtension(commandId, extension.id)) {
        continue;
      }

      const { shortCommandId } = getCommandIdParts(extension.id, commandId);
      const manifestCommands = extension.manifest.contributes?.commands ?? [];
      const matchesManifestCommand = manifestCommands.some(
        command => command.id === shortCommandId,
      );

      if (matchesManifestCommand) {
        return extension;
      }
    }

    return undefined;
  }

  function isExtensionBusyForCommands(extensionId: string): boolean {
    if (installingExtensions.value.has(extensionId) || updatingExtensions.value.has(extensionId)) {
      return true;
    }

    const loaded = loadedExtensions.value.get(extensionId);
    return loaded?.state === 'loading' && shouldBlockCommandsForActivationEvent(loaded.activationEvent);
  }

  async function tryExecuteContextMenuCommand(commandId: string): Promise<boolean> {
    const contextMenuReg = contextMenuItems.value.find(
      item => item.item.id === commandId,
    );

    if (!contextMenuReg) {
      return false;
    }

    const selectedEntries = getSelectedEntries().map(entry => ({
      path: entry.path,
      name: entry.name,
      isDirectory: entry.isDirectory,
      size: entry.size ?? undefined,
      extension: entry.extension ?? undefined,
    }));

    await contextMenuReg.handler({
      currentPath: getCurrentPath() || '',
      selectedEntries,
    } as ContextMenuContext);

    return true;
  }

  function runRegisteredCommand(registration: CommandRegistration, ...args: unknown[]): Promise<unknown> | unknown {
    setPendingModalCommandTitle(registration.extensionId, registration.command.title);
    return registration.handler(...args);
  }

  async function executeCommand(commandId: string, ...args: unknown[]): Promise<unknown> {
    if (isBuiltinCommand(commandId)) {
      const handler = getBuiltinCommandHandler(commandId);

      if (handler) {
        addToRecentCommands(commandId);
        return handler(...args);
      }
    }

    const registration = commands.value.find(
      cmd => `${cmd.extensionId}.${cmd.command.id}` === commandId
        || cmd.command.id === commandId,
    );
    const owningExtension = findInstalledExtensionForCommand(commandId);

    if (owningExtension && isExtensionBusyForCommands(owningExtension.id)) {
      showExtensionBusyToast(owningExtension.id);
      return;
    }

    if (!registration) {
      const activated = await activateExtensionsForCommand(commandId);

      if (!activated) {
        if (await tryExecuteContextMenuCommand(commandId)) {
          addToRecentCommands(commandId);
          return;
        }

        throw new Error(`Command not found: ${commandId}`);
      }

      const activatedRegistration = commands.value.find(
        cmd => `${cmd.extensionId}.${cmd.command.id}` === commandId
          || cmd.command.id === commandId,
      );

      if (!activatedRegistration) {
        if (await tryExecuteContextMenuCommand(commandId)) {
          addToRecentCommands(commandId);
          return;
        }

        throw new Error(`Command not found: ${commandId}`);
      }

      addToRecentCommands(commandId);
      return runRegisteredCommand(activatedRegistration, ...args);
    }

    addToRecentCommands(commandId);
    return runRegisteredCommand(registration, ...args);
  }

  function addToRecentCommands(commandId: string): void {
    const filtered = recentCommandIds.value.filter(id => id !== commandId);
    recentCommandIds.value = [commandId, ...filtered].slice(0, MAX_RECENT_COMMANDS);
    storageStore.setRecentCommandIds(recentCommandIds.value).catch(() => {});
  }

  function filterRecentCommandsToExisting(): void {
    const validCommandIds = new Set<string>();

    for (const builtin of getBuiltinCommandDefinitions()) {
      validCommandIds.add(builtin.id);
    }

    for (const registration of commands.value) {
      validCommandIds.add(registration.command.id);
    }

    for (const extension of enabledExtensions.value) {
      const manifestCommands = extension.manifest.contributes?.commands ?? [];

      for (const command of manifestCommands) {
        validCommandIds.add(`${extension.id}.${command.id}`);
      }
    }

    const filteredIds = recentCommandIds.value.filter(id => validCommandIds.has(id));

    if (filteredIds.length !== recentCommandIds.value.length) {
      recentCommandIds.value = filteredIds;
      storageStore.setRecentCommandIds(filteredIds);
    }
  }

  function getExtensionLoadState(extensionId: string): ExtensionLoadState {
    const loaded = loadedExtensions.value.get(extensionId);
    return loaded?.state || 'unloaded';
  }

  function isExtensionInstalled(extensionId: string): boolean {
    return installedExtensions.value.some(
      extension => extension.id === extensionId && !extension.installPendingDependencies,
    );
  }

  function isExtensionBroken(extensionId: string): boolean {
    return brokenExtensionIds.value.has(extensionId);
  }

  async function reconcileInstalledExtensions(): Promise<void> {
    try {
      const diskExtensions = await invoke<Array<{ id: string }>>('get_installed_extensions');
      const diskIds = new Set(diskExtensions.map(ext => ext.id));
      const storageIds = Object.keys(storageStore.extensionsData.installedExtensions);
      const broken = new Set<string>();

      for (const storageId of storageIds) {
        if (!diskIds.has(storageId)) {
          broken.add(storageId);
        }
      }

      brokenExtensionIds.value = broken;
    }
    catch (error) {
      console.error('Failed to reconcile installed extensions:', error);
    }
  }

  async function cleanupOrphanedIncompleteExtensionInstalls(): Promise<void> {
    const pendingIds = Object.entries(storageStore.extensionsData.installedExtensions)
      .filter(([, data]) => data.installPendingDependencies)
      .map(([extensionId]) => extensionId);

    for (const extensionId of pendingIds) {
      try {
        await rollbackInstallAfterCancel(extensionId);
      }
      catch (error) {
        console.error(`Failed to clean up incomplete extension install for ${extensionId}:`, error);
      }
    }
  }

  async function removeUnapprovedInstalledExtensions(nextRegistry: ExtensionRegistry): Promise<void> {
    const approvedExtensionIds = new Set(nextRegistry.extensions.map(extension => extension.id));
    const removableExtensionIds = Object.entries(storageStore.extensionsData.installedExtensions)
      .filter(([extensionId, installedExtensionData]) => {
        if (installedExtensionData.isLocal) {
          return false;
        }

        if (approvedExtensionIds.has(extensionId)) {
          return false;
        }

        if (
          installingExtensions.value.has(extensionId)
          || updatingExtensions.value.has(extensionId)
          || uninstallingExtensions.value.has(extensionId)
        ) {
          return false;
        }

        return true;
      })
      .map(([extensionId]) => extensionId);

    for (const extensionId of removableExtensionIds) {
      const extensionName = getExtensionDisplayName(extensionId);

      try {
        await removeInstalledExtension(extensionId, { runUninstallHook: false });
        showExtensionNoLongerAvailableToast(extensionId, extensionName);
      }
      catch (error) {
        console.error(`Failed to remove unapproved extension ${extensionId}:`, error);
      }
    }
  }

  function isExtensionInstalling(extensionId: string): boolean {
    return installingExtensions.value.has(extensionId);
  }

  function isExtensionUpdating(extensionId: string): boolean {
    return updatingExtensions.value.has(extensionId);
  }

  function hasUpdate(extensionId: string): boolean {
    const installed = installedExtensions.value.find(
      extension => extension.id === extensionId,
    );

    if (!installed || installed.installPendingDependencies) return false;

    const registryEntry = availableExtensions.value.find(
      ext => ext.id === extensionId,
    );

    if (!registryEntry) return false;

    const latestVersion = getCachedLatestVersion(registryEntry.repository);

    if (!latestVersion) return false;

    return compareVersions(latestVersion, installed.version) > 0;
  }

  async function checkForUpdate(extensionId: string): Promise<boolean> {
    const installed = installedExtensions.value.find(
      extension => extension.id === extensionId,
    );

    if (!installed || installed.installPendingDependencies) return false;

    const registryEntry = availableExtensions.value.find(
      ext => ext.id === extensionId,
    );

    if (!registryEntry) return false;

    const latestVersion = await getLatestVersion(registryEntry.repository);

    if (!latestVersion) return false;

    return compareVersions(latestVersion, installed.version) > 0;
  }

  function getExtensionsWithUpdates(): InstalledExtension[] {
    return installedExtensions.value.filter(
      extension => hasUpdate(extension.id),
    );
  }

  function getAutoUpdateExtensions(): InstalledExtension[] {
    return installedExtensions.value.filter((extension) => {
      if (extension.installPendingDependencies) return false;
      const data = storageStore.extensionsData.installedExtensions[extension.id];
      return data?.autoUpdate !== false && hasUpdate(extension.id);
    });
  }

  async function setExtensionAutoUpdate(extensionId: string, autoUpdate: boolean): Promise<void> {
    await storageStore.setExtensionAutoUpdate(extensionId, autoUpdate);
  }

  async function autoUpdateAllExtensions(): Promise<{
    updated: string[];
    failed: string[];
  }> {
    const extensionsToUpdate = getAutoUpdateExtensions();
    const updated: string[] = [];
    const failed: string[] = [];

    for (const extension of extensionsToUpdate) {
      try {
        console.log(`Auto-updating extension: ${extension.id}`);
        await updateExtension(extension.id);
        updated.push(extension.id);
      }
      catch (error) {
        console.error(`Failed to auto-update extension ${extension.id}:`, error);
        failed.push(extension.id);
      }
    }

    if (updated.length > 0) {
      console.log(`Auto-updated ${updated.length} extension(s):`, updated);
    }

    return {
      updated,
      failed,
    };
  }

  function searchExtensions(query: string): ExtensionRegistryEntry[] {
    if (!query.trim()) return availableExtensions.value;

    const lowerQuery = query.toLowerCase();

    return availableExtensions.value.filter((extension) => {
      const installed = installedExtensions.value.find(
        inst => inst.id === extension.id,
      );

      const manifest = installed?.manifest;

      if (extension.id.toLowerCase().includes(lowerQuery)) return true;
      if (extension.description.toLowerCase().includes(lowerQuery)) return true;

      if (manifest) {
        if (manifest.name.toLowerCase().includes(lowerQuery)) return true;
        if (manifest.tags?.some(tag => tag.toLowerCase().includes(lowerQuery))) return true;
      }

      return false;
    });
  }

  async function init(): Promise<void> {
    if (isInitialized.value) return;

    if (!initPromise) {
      initPromise = runInit().finally(() => {
        initPromise = null;
      });
    }

    await initPromise;
  }

  async function runInit(): Promise<void> {
    await storageStore.init();
    await reconcileInstalledExtensions();
    await reconcileCustomBinaryPreferences();
    await cleanupOrphanedIncompleteExtensionInstalls();
    await runCustomBinaryHealthCheck();

    const cached = storageStore.extensionsData.registryCache;

    if (cached) {
      try {
        assertValidRegistryData(cached.data);
        registry.value = cached.data;
        registryFetchedAt.value = cached.fetchedAt;
      }
      catch {
      }
    }

    recentCommandIds.value = storageStore.getRecentCommandIds();

    await fetchRegistry();

    await prefetchAllVersions();

    try {
      await autoUpdateAllExtensions();
    }
    catch (error) {
      console.error('Failed to auto-update extensions:', error);
    }

    for (const extension of enabledExtensions.value) {
      if (!shouldActivateOnStartup(extension.manifest)) {
        continue;
      }

      try {
        await loadExtension(extension.id, 'onStartup');
      }
      catch (error) {
        const message = error instanceof Error ? error.message : String(error);
        console.error(`Failed to load extension ${extension.id}: ${message}`);
      }
    }

    filterRecentCommandsToExisting();

    watch(i18n.global.locale, () => {
      void reloadExtensionsLocale();
    });

    watch(enabledIconThemeContributorsSignature, () => {
      clearInstalledIconThemeCache();
    });

    isInitialized.value = true;
  }

  async function prefetchAllVersions(): Promise<void> {
    const extensions = availableExtensions.value;
    const fetchPromises = extensions.map(
      extension => fetchExtensionVersions(extension.repository).catch((error) => {
        console.warn(`Failed to prefetch versions for ${extension.id}:`, error);

        return [];
      }),
    );

    await Promise.all(fetchPromises);
  }

  return {
    registry,
    registryFetchedAt,
    isFetchingRegistry,
    isFetchingExtensionRemoteMetadata,
    registryError,
    loadedExtensions,
    isInitialized,

    contextMenuItems,
    sidebarPages,
    toolbarDropdowns,
    commands,
    keybindings,
    recentCommandIds,

    installingExtensions,
    extensionActiveOperations,
    pendingFolderInstalls,
    uninstallingExtensions,
    updatingExtensions,
    queuedExtensions,
    togglingExtensions,
    isAnyInstallInProgress,

    availableExtensions,
    installedExtensions,
    enabledExtensions,
    enabledIconThemeContributorsSignature,
    featuredExtensions,
    officialExtensions,
    isRegistryCacheValid,

    fetchRegistry,
    prefetchAllVersions,
    fetchExtensionManifest,
    fetchExtensionVersions,
    getLatestVersion,
    getCachedVersions,
    getCachedLatestVersion,
    isExtensionOfficial,
    installExtension,
    cancelInstallExtension,
    installLocalExtension,
    refreshLocalExtension,
    uninstallExtension,
    updateExtension,
    enableExtension,
    disableExtension,
    toggleExtensionEnabled,
    getExtensionEnabledForDisplay,
    loadExtension,
    unloadExtension,
    executeCommand,
    getCommandKeybinding,
    getGlobalCommandShortcut,
    getCommandShortcut,
    getGlobalCommandShortcuts,
    getSidebarPageKeybinding,
    applyKeybindingOverride,
    resetKeybindingOverride,
    getExtensionLoadState,
    isExtensionInstalled,
    isExtensionBroken,
    reconcileInstalledExtensions,
    isExtensionInstalling,
    isExtensionUpdating,
    hasUpdate,
    checkForUpdate,
    getExtensionsWithUpdates,
    getAutoUpdateExtensions,
    setExtensionAutoUpdate,
    autoUpdateAllExtensions,
    searchExtensions,
    isManifestCompatibleWithPlatform,
    init,
    filterRecentCommandsToExisting,
    reloadExtensionsLocale,
  };
});
