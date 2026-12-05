// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export const UI_CONSTANTS = {
  SMALL_SCREEN_BREAKPOINT: 800,
  FILE_BROWSER_TOOLBAR_ADDRESS_BAR_WRAP_WIDTH: 400,
  FILE_BROWSER_TOOLBAR_NAV_COLLAPSE_WIDTH: 600,
  DOUBLE_CLICK_DELAY: 300,
  WORKSPACE_MAX_PANE_COUNT: 2,
  WORKSPACE_SAVE_DEBOUNCE_MS: 500,
  DRAG_ACTIVATION_THRESHOLD: 8,
  DRAG_OVERLAY_OFFSET_X: 16,
  DRAG_OVERLAY_OFFSET_Y: 16,
} as const;

export const DIR_SIZE_CONSTANTS = {
  BATCH_LIMIT: 50,
} as const;

export const SEARCH_CONSTANTS = {
  DEFAULT_RESULT_LIMIT: 50,
  MIN_RESULT_LIMIT: 10,
  MAX_RESULT_LIMIT: 500,
} as const;

export const RAW_IMAGE_EXTENSIONS: readonly string[] = [
  '3fr', 'arw', 'cr2', 'cr3', 'dng', 'erf', 'kdc', 'mef', 'mos', 'nef', 'nrw', 'orf', 'raf',
  'rw2', 'rwl', 'sr2', 'srf', 'srw',
];

export const FILE_EXTENSIONS: Record<string, readonly string[]> = {
  IMAGE: ['jpg', 'jpeg', 'png', 'gif', 'bmp', 'webp', 'svg', 'ico', 'tiff', 'tif', ...RAW_IMAGE_EXTENSIONS],
  VIDEO: ['mp4', 'mkv', 'avi', 'mov', 'wmv', 'flv', 'webm', 'm4v', 'mpeg', 'mpg'],
  AUDIO: ['mp3', 'wav', 'flac', 'aac', 'ogg', 'wma', 'm4a', 'opus'],
  CODE: ['js', 'ts', 'jsx', 'tsx', 'vue', 'py', 'java', 'cpp', 'c', 'h', 'rs', 'go', 'rb', 'php', 'swift', 'kt', 'cs', 'html', 'css', 'scss', 'sass', 'less', 'json', 'xml', 'yaml', 'yml', 'toml', 'md', 'sh', 'bash', 'ps1', 'sql'],
  ARCHIVE: ['zip', 'rar', '7z', 'tar', 'gz', 'bz2', 'xz', 'iso'],
  TEXT: ['txt', 'log', 'ini', 'cfg', 'conf', 'env'],
  DOCUMENT: ['pdf', 'doc', 'docx', 'odt', 'rtf', 'txt', 'md', 'xls', 'xlsx', 'ods', 'csv', 'ppt', 'pptx', 'odp', 'epub', 'pages', 'numbers', 'key'],
};
