// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { invoke } from '@tauri-apps/api/core';
import type {
  FileDialogIntegrationStatus,
  FileDialogResponse,
  FileDialogSession,
} from './types';

export const FILE_DIALOG_SESSION_EVENT = 'file-dialog:session';
export const FILE_DIALOG_SESSION_ENDED_EVENT = 'file-dialog:session-ended';

export function isFileDialogWindowLabel(label: string): boolean {
  return label === 'file-dialog' || label.startsWith('file-dialog-');
}

export async function getFileDialogIntegrationStatus(): Promise<FileDialogIntegrationStatus> {
  return await invoke<FileDialogIntegrationStatus>('file_dialog_integration_status');
}

export async function setFileDialogIntegration(enabled: boolean): Promise<FileDialogIntegrationStatus> {
  return await invoke<FileDialogIntegrationStatus>('set_file_dialog_integration', { enabled });
}

export async function prelaunchFileDialogWindow(): Promise<void> {
  await invoke('file_dialog_prelaunch');
}

export async function getFileDialogSession(): Promise<FileDialogSession | null> {
  return await invoke<FileDialogSession | null>('file_dialog_get_session');
}

export async function showFileDialogWindow(): Promise<void> {
  await invoke('file_dialog_show_window');
}

export async function getFreePath(path: string): Promise<string> {
  return await invoke<string>('file_dialog_free_path', { path });
}

export async function openInMainWindow(path: string): Promise<void> {
  await invoke('file_dialog_open_in_main_window', { path });
}

export async function getImageDimensions(path: string): Promise<[number, number] | null> {
  try {
    return await invoke<[number, number]>('get_image_dimensions', { path });
  }
  catch {
    return null;
  }
}

export async function pathExists(path: string): Promise<boolean> {
  return await invoke<boolean>('path_exists', { path });
}

export async function isDirectory(path: string): Promise<boolean> {
  const [result] = await invoke<boolean[]>('paths_are_directories', { paths: [path] });
  return result === true;
}

export async function answerFileDialog(sessionId: number, response: FileDialogResponse): Promise<void> {
  await invoke('file_dialog_answer', {
    sessionId,
    response,
  });
}
