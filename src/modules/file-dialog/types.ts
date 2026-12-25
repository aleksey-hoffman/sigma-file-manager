// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export type FileDialogMode = 'open' | 'save' | 'folder';

export interface FileTypeFilter {
  name: string;
  spec: string;
}

export type FileDialogControlKind
  = | 'text'
    | 'comboBox'
    | 'radioButtonList'
    | 'checkButton'
    | 'editBox'
    | 'separator'
    | 'visualGroup';

export interface FileDialogControlItem {
  id: number;
  label: string;
  enabled: boolean;
  visible: boolean;
}

export interface FileDialogControl {
  id: number;
  kind: FileDialogControlKind;
  label: string;
  items: FileDialogControlItem[];
  selectedItem: number | null;
  checked: boolean;
  text: string;
  enabled: boolean;
  visible: boolean;
  groupId: number | null;
}

export interface FileDialogControlValue {
  id: number;
  selectedItem: number | null;
  checked: boolean;
  text: string;
}

export interface FileDialogRequest {
  mode: FileDialogMode;
  allowMultiple: boolean;
  title: string;
  okLabel: string;
  fileNameLabel: string;
  folder: string | null;
  defaultFolder: string | null;
  fileName: string;
  filters: FileTypeFilter[];
  filterIndex: number;
  defaultExtension: string;
  overwritePrompt: boolean;
  fileMustExist: boolean;
  strictFileTypes: boolean;
  showHidden: boolean;
  appExecutable: string;
  folderLabel: string;
  controls: FileDialogControl[];
}

export interface FileDialogSession {
  id: number;
  request: FileDialogRequest;
  startFolder: string | null;
  recentFolders: string[];
  appPath: string | null;
}

export type FileDialogOutcome = 'picked' | 'cancelled' | 'useWindowsDialog';

export interface FileDialogResponse {
  outcome: FileDialogOutcome;
  paths: string[];
  filterIndex: number;
  controls: FileDialogControlValue[];
}

export type FileDialogUnavailableReason
  = | 'unsupportedPlatform'
    | 'microsoftStore'
    | 'portable'
    | 'isolated'
    | 'architecture';

export interface FileDialogIntegrationStatus {
  unavailableReason: FileDialogUnavailableReason | null;
  enabled: boolean;
  conflictingDialogPath: string | null;
}
