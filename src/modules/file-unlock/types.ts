// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

export type LockKind = 'handle' | 'mapped' | 'working-directory' | 'in-use';

export interface LockedItem {
  path: string;
  kind: LockKind;
}

export interface LockingProcess {
  pid: number;
  startTime: number;
  name: string;
  executablePath: string | null;
  userName: string | null;
  isCurrentApp: boolean;
  isProtected: boolean;
  canEnd: boolean;
  canCloseHandles: boolean;
  items: LockedItem[];
  itemCount: number;
}

export interface LockScanResult {
  processes: LockingProcess[];
  isComplete: boolean;
  isElevated: boolean;
  canElevate: boolean;
  canCloseHandles: boolean;
}

export interface ProcessRef {
  pid: number;
  startTime: number;
}

export type ActionStatus = 'done' | 'exited' | 'needs-elevation' | 'protected' | 'nothing-to-close' | 'cancelled' | 'failed';

export interface ProcessActionOutcome {
  pid: number;
  status: ActionStatus;
  message: string | null;
}
