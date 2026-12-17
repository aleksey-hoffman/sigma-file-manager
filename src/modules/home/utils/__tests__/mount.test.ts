// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import {
  beforeEach, describe, expect, it, vi,
} from 'vitest';

const { invokeMock, refreshDrivesMock } = vi.hoisted(() => ({
  invokeMock: vi.fn(),
  refreshDrivesMock: vi.fn(),
}));

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
}));

vi.mock('@/modules/home/composables/use-drives', () => ({
  refreshDrives: refreshDrivesMock,
}));

import { mountNetworkShare, parsePort, type NetworkShareForm } from '../mount';

function createForm(overrides: Partial<NetworkShareForm> = {}): NetworkShareForm {
  return {
    protocol: 'smb',
    host: ' nas.local ',
    port: '',
    username: '',
    password: '',
    remotePath: ' media ',
    mountName: '',
    ...overrides,
  };
}

describe('parsePort', () => {
  it('accepts an empty port as the protocol default', () => {
    expect(parsePort('  ')).toEqual({
      port: null,
      isValid: true,
    });
  });

  it('accepts ports in range', () => {
    expect(parsePort('2222')).toEqual({
      port: 2222,
      isValid: true,
    });
  });

  it.each(['0', '65536', '22a', '-1', '2.5'])('rejects %s', (portText) => {
    expect(parsePort(portText).isValid).toBe(false);
  });
});

describe('mountNetworkShare', () => {
  beforeEach(() => {
    invokeMock.mockReset();
    refreshDrivesMock.mockReset();
    invokeMock.mockResolvedValue('Z:/');
    refreshDrivesMock.mockResolvedValue(undefined);
  });

  it('sends empty optional fields as null so the backend picks defaults', async () => {
    await mountNetworkShare(createForm());

    expect(invokeMock).toHaveBeenCalledWith('mount_network_share', {
      params: {
        protocol: 'smb',
        host: 'nas.local',
        port: null,
        username: null,
        password: null,
        remote_path: 'media',
        mount_name: null,
      },
    });
  });

  it('does not send credentials or a port that the protocol does not use', async () => {
    await mountNetworkShare(createForm({
      protocol: 'nfs',
      port: '2049',
      username: 'alice',
      password: 'secret',
    }));

    expect(invokeMock.mock.calls[0][1].params).toMatchObject({
      port: null,
      username: null,
      password: null,
    });
  });

  it('keeps spaces in the password', async () => {
    await mountNetworkShare(createForm({
      username: 'alice',
      password: ' pass word ',
    }));

    expect(invokeMock.mock.calls[0][1].params.password).toBe(' pass word ');
  });

  it('returns the mount point even if the drive list fails to refresh', async () => {
    refreshDrivesMock.mockRejectedValue(new Error('busy'));
    vi.spyOn(console, 'error').mockImplementation(() => {});

    await expect(mountNetworkShare(createForm())).resolves.toBe('Z:/');
  });
});
