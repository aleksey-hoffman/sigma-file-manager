// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import type { Platform } from '@tauri-apps/plugin-os';
import { refreshDrives } from '@/modules/home/composables/use-drives';

export type NetworkProtocol = 'smb' | 'sshfs' | 'nfs';

export type NetworkShareForm = {
  protocol: NetworkProtocol;
  host: string;
  port: string;
  username: string;
  password: string;
  remotePath: string;
  mountName: string;
};

export function getNetworkProtocols(platform: Platform | null): NetworkProtocol[] {
  if (platform === 'windows') {
    return ['smb'];
  }

  return ['smb', 'sshfs', 'nfs'];
}

export type ParsedPort = {
  port: number | null;
  isValid: boolean;
};

export function parsePort(portText: string): ParsedPort {
  const trimmed = portText.trim();

  if (trimmed === '') {
    return {
      port: null,
      isValid: true,
    };
  }

  if (!/^\d+$/.test(trimmed)) {
    return {
      port: null,
      isValid: false,
    };
  }

  const port = Number(trimmed);
  const isValid = port >= 1 && port <= 65535;

  return {
    port: isValid ? port : null,
    isValid,
  };
}

async function refreshDrivesQuietly() {
  try {
    await refreshDrives();
  }
  catch (refreshError) {
    console.error('Failed to refresh drives:', refreshError);
  }
}

export async function mountDevice(devicePath: string): Promise<string> {
  const mountPoint = await invoke<string>('mount_drive', { devicePath });
  await refreshDrivesQuietly();
  return mountPoint;
}

export async function mountNetworkShare(form: NetworkShareForm): Promise<string> {
  const usesCredentials = form.protocol !== 'nfs';
  const mountPoint = await invoke<string>('mount_network_share', {
    params: {
      protocol: form.protocol,
      host: form.host.trim(),
      port: form.protocol === 'sshfs' ? parsePort(form.port).port : null,
      username: usesCredentials ? form.username.trim() || null : null,
      password: usesCredentials ? form.password || null : null,
      remote_path: form.remotePath.trim(),
      mount_name: form.mountName.trim() || null,
    },
  });
  await refreshDrivesQuietly();
  return mountPoint;
}
