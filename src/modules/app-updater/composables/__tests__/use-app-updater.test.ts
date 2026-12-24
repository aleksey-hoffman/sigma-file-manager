// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  afterEach, beforeEach, describe, expect, it, vi,
} from 'vitest';
import { reactive, nextTick } from 'vue';

const { invoke, toast } = vi.hoisted(() => ({
  invoke: vi.fn(),
  toast: {
    custom: vi.fn(),
    dismiss: vi.fn(),
    error: vi.fn(),
  },
}));

vi.mock('@tauri-apps/api/app', () => ({ getVersion: async () => '2.0.0' }));
vi.mock('@tauri-apps/api/core', () => ({
  invoke,
  Channel: class {
    constructor(public onmessage: (value: number) => void) {}
  },
}));
vi.mock('@tauri-apps/plugin-opener', () => ({ openUrl: vi.fn() }));
vi.mock('vue-i18n', () => ({
  useI18n: () => ({ t: (key: string) => key }),
}));
vi.mock('@/components/ui/toaster', () => ({
  toast,
  ToastProgress: {},
  ToastStatic: {},
}));

const available = {
  latestVersion: '2.1.0',
  releaseUrl: 'https://example.com/release',
  installerFileName: 'Sigma-File-Manager-2.1.0-windows-setup.exe',
  downloadedFileName: null,
};
const ready = {
  ...available,
  downloadedFileName: available.installerFileName,
};
const interval = 6 * 60 * 60 * 1000;

async function setup(options: {
  managed?: boolean;
  portable?: boolean;
  autoCheck?: boolean;
  autoDownload?: boolean;
  lastCheckTimestamp?: number;
} = {}) {
  const settings = reactive({
    autoCheck: options.autoCheck ?? true,
    autoDownload: options.autoDownload ?? true,
    lastCheckTimestamp: options.lastCheckTimestamp ?? 0,
  });

  vi.doMock('@/stores/runtime/platform', () => ({
    usePlatformStore: () => ({
      appUpdatesManagedExternally: options.managed ?? false,
      isPortable: options.portable ?? false,
    }),
  }));
  vi.doMock('@/stores/storage/user-settings', () => ({
    useUserSettingsStore: () => ({
      userSettings: { appUpdates: settings },
      set: async (_key: string, value: number) => {
        settings.lastCheckTimestamp = value;
      },
    }),
  }));

  const { useAppUpdater } = await import('../use-app-updater');
  return {
    ...useAppUpdater(),
    settings,
  };
}

function lastToast() {
  return toast.custom.mock.calls.at(-1)?.[1].componentProps.data;
}

function createDeferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((done) => {
    resolve = done;
  });
  return {
    promise,
    resolve,
  };
}

describe('app updater', () => {
  beforeEach(() => {
    vi.resetModules();
    vi.clearAllMocks();
    vi.useFakeTimers();
    invoke.mockReset().mockResolvedValue(null);
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it('keeps managed builds out of startup, scheduled and manual updates', async () => {
    const updater = await setup({ managed: true });
    await updater.initAutoCheck();
    await updater.checkForUpdates();
    await vi.advanceTimersByTimeAsync(interval);
    expect(invoke).not.toHaveBeenCalled();
  });

  it('downloads silently, ignores overlapping requests and notifies once after completion', async () => {
    const updater = await setup();
    const download = createDeferred<typeof ready>();
    invoke.mockResolvedValueOnce(available).mockReturnValueOnce(download.promise).mockResolvedValue(ready);
    const startup = updater.initAutoCheck();
    await vi.advanceTimersByTimeAsync(0);
    invoke.mock.calls[1][1].onProgress.onmessage(53);
    expect(updater.downloadProgress.value).toBe(53);
    expect(toast.custom).not.toHaveBeenCalled();
    await updater.checkForUpdates();
    await updater.acquireUpdate(available);
    expect(invoke).toHaveBeenCalledTimes(2);

    download.resolve(ready);
    await startup;
    expect(updater.downloadProgress.value).toBeNull();
    expect(lastToast().actionText).toBe('common.open');
    expect(lastToast().description).not.toContain('notifications.portableUpdateSavedNextToApp');
    await vi.advanceTimersByTimeAsync(interval);
    expect(invoke).toHaveBeenCalledTimes(3);
    expect(toast.custom).toHaveBeenCalledTimes(1);
  });

  it('keeps notify-only mode and manual download progress for portable builds', async () => {
    const updater = await setup({
      autoDownload: false,
      portable: true,
    });
    const portable = {
      ...available,
      installerFileName: 'Sigma-File-Manager-2.1.0-windows-portable.zip',
    };
    invoke.mockResolvedValueOnce(portable).mockResolvedValueOnce({
      ...portable,
      downloadedFileName: portable.installerFileName,
    });
    await updater.initAutoCheck();
    expect(invoke).toHaveBeenCalledTimes(1);
    expect(lastToast().actionText).toBe('common.download');
    await lastToast().onAction();
    expect(toast.custom.mock.calls[1][1].componentProps.data.progress).toBe(0);
    expect(lastToast().description).toContain('notifications.portableUpdateSavedNextToApp');
    expect(lastToast().actionText).toBe('common.open');
  });

  it('keeps a late result quiet while disabled and announces it once after re-enabling checks', async () => {
    const updater = await setup();
    const check = createDeferred<typeof available>();
    invoke.mockReturnValueOnce(check.promise);
    const startup = updater.initAutoCheck();
    await vi.advanceTimersByTimeAsync(0);
    updater.settings.autoCheck = false;
    await nextTick();
    check.resolve(available);
    await startup;
    await vi.advanceTimersByTimeAsync(interval);
    expect(invoke).toHaveBeenCalledTimes(1);
    expect(toast.custom).not.toHaveBeenCalled();
    expect(toast.dismiss).toHaveBeenCalled();

    updater.settings.autoDownload = false;
    await nextTick();
    invoke.mockResolvedValue(available);
    updater.settings.autoCheck = true;
    await vi.advanceTimersByTimeAsync(0);
    expect(toast.custom).toHaveBeenCalledTimes(1);
    expect(lastToast().actionText).toBe('common.download');

    await vi.advanceTimersByTimeAsync(interval);
    expect(invoke).toHaveBeenCalledTimes(3);
    expect(toast.custom).toHaveBeenCalledTimes(1);
  });

  it('allows a manual check when disabled and starts downloading when enabled', async () => {
    const updater = await setup({ autoCheck: false });
    invoke.mockResolvedValueOnce(available).mockResolvedValueOnce(available).mockResolvedValueOnce(ready);
    await updater.initAutoCheck();
    await vi.advanceTimersByTimeAsync(interval);
    expect(invoke).not.toHaveBeenCalled();
    await updater.checkForUpdates();
    expect(lastToast().actionText).toBe('common.download');
    updater.settings.autoCheck = true;
    await vi.advanceTimersByTimeAsync(0);
    expect(lastToast().actionText).toBe('common.open');
  });

  it('resumes when the startup cooldown expires and keeps checking periodically', async () => {
    const updater = await setup({ lastCheckTimestamp: Date.now() - 9 * 60 * 1000 });
    await updater.initAutoCheck();
    expect(invoke).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(60 * 1000);
    expect(invoke).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(interval);
    expect(invoke).toHaveBeenCalledTimes(2);
  });

  it('does a real manual check during cooldown and lets the user retry a failed check', async () => {
    const updater = await setup({ lastCheckTimestamp: Date.now() });
    invoke.mockRejectedValueOnce('offline').mockResolvedValueOnce(null);
    await updater.initAutoCheck();
    await updater.checkForUpdates();
    expect(updater.lastError.value).toBe('offline');
    expect(updater.hasChecked.value).toBe(false);
    await updater.checkForUpdates();
    expect(updater.lastError.value).toBeNull();
    expect(updater.hasChecked.value).toBe(true);
  });

  it('keeps a failed background download retryable without announcing it as ready', async () => {
    const updater = await setup();
    invoke.mockResolvedValueOnce(available).mockRejectedValueOnce('disk full').mockResolvedValueOnce(ready);
    await updater.initAutoCheck();
    expect(updater.lastError.value).toContain('disk full');
    expect(toast.custom).not.toHaveBeenCalled();
    expect(updater.isBusy.value).toBe(false);
    await updater.acquireUpdate(available);
    expect(updater.lastError.value).toBeNull();
    expect(lastToast().actionText).toBe('common.open');
  });

  it('offers to download again if the verified installer disappears before opening', async () => {
    const updater = await setup();
    invoke.mockResolvedValueOnce(ready).mockResolvedValueOnce(false);
    await updater.initAutoCheck();
    expect(invoke).toHaveBeenCalledTimes(1);
    await lastToast().onAction();
    expect(updater.updateInfo.value?.downloadedFileName).toBeNull();
    expect(lastToast().actionText).toBe('common.download');
    expect(lastToast().description).toBe('notifications.updateFileChanged');
    expect(toast.error).not.toHaveBeenCalled();
  });
});
