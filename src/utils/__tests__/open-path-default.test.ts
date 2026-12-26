// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { describe, expect, it, vi } from 'vitest';

const invokeMock = vi.hoisted(() => vi.fn());

vi.mock('@tauri-apps/api/core', () => ({
  invoke: invokeMock,
}));

import { openFileWithNeighbors, openPathDefault, openPathsDefault } from '@/utils/open-path-default';

describe('openPathDefault', () => {
  it('opens several files with a single backend call', async () => {
    invokeMock.mockResolvedValue({ success: true });

    await openPathsDefault(['C:/Videos/episode-1.mp4', 'C:/Videos/episode-2.mp4']);

    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock).toHaveBeenCalledWith('open_with_default', {
      filePaths: ['C:/Videos/episode-1.mp4', 'C:/Videos/episode-2.mp4'],
    });
  });

  it('throws when the backend reports failure', async () => {
    invokeMock.mockResolvedValue({
      success: false,
      error: 'Path not found',
    });

    await expect(openPathDefault('C:/missing.exe')).rejects.toThrow('Path not found');
  });
});

describe('openFileWithNeighbors', () => {
  const order = {
    column: 'modified',
    isAscending: false,
  } as const;

  it('does not open the file a second time after the viewer got its neighbors', async () => {
    invokeMock.mockReset().mockResolvedValue(true);

    await openFileWithNeighbors('C:/Pictures/1.jpg', order);

    expect(invokeMock).toHaveBeenCalledTimes(1);
  });

  it.each([
    ['declines', () => Promise.resolve(false)],
    ['fails', () => Promise.reject(new Error('no viewer'))],
  ])('opens the file the normal way when passing the neighbors %s', async (_, result) => {
    invokeMock.mockReset().mockImplementationOnce(result).mockResolvedValue({ success: true });

    await openFileWithNeighbors('C:/Pictures/1.jpg', order);

    expect(invokeMock).toHaveBeenLastCalledWith('open_with_default', { filePaths: ['C:/Pictures/1.jpg'] });
  });
});
