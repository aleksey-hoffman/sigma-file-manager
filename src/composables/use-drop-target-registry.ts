// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { ref, type Ref } from 'vue';
import type { DirEntry } from '@/types/dir-entry';

export interface DropTargetContainer {
  id: number;
  componentRef: Ref<Element | null>;
  entriesContainerRef: Ref<Element | null>;
  currentPath: Ref<string>;
  disableBackgroundDrop: boolean;
}

/** A drop target that takes the dragged items itself instead of copying or moving them to a folder. */
export interface ItemDropTarget {
  getElements: () => (Element | null | undefined)[];
  canDrop: (items: DirEntry[]) => boolean;
  getLabel: (itemCount: number) => string;
  onDrop: (items: DirEntry[]) => void;
}

const ITEM_DROP_TARGET_MARGIN = 8;

const itemDropTargets = new Set<ItemDropTarget>();
const registry: DropTargetContainer[] = [];
const crossPaneDropTargetPaneId = ref<number | null>(null);
let nextId = 0;

export function getDropTargetRegistry(): DropTargetContainer[] {
  return registry;
}

export function registerItemDropTarget(target: ItemDropTarget): () => void {
  itemDropTargets.add(target);
  return () => itemDropTargets.delete(target);
}

export function isPointInItemDropTarget(target: ItemDropTarget, clientX: number, clientY: number): boolean {
  return target.getElements().some((element) => {
    if (!element) {
      return false;
    }

    const rect = element.getBoundingClientRect();

    // The margin keeps a target next to the window edge reachable when the cursor is on the edge itself.
    return clientX >= rect.left - ITEM_DROP_TARGET_MARGIN
      && clientX <= rect.right + ITEM_DROP_TARGET_MARGIN
      && clientY >= rect.top
      && clientY <= rect.bottom;
  });
}

export function isPointInAnyItemDropTarget(clientX: number, clientY: number): boolean {
  return [...itemDropTargets].some(target => isPointInItemDropTarget(target, clientX, clientY));
}

export function findItemDropTarget(items: DirEntry[], clientX: number, clientY: number): ItemDropTarget | null {
  for (const target of itemDropTargets) {
    if (isPointInItemDropTarget(target, clientX, clientY) && target.canDrop(items)) {
      return target;
    }
  }

  return null;
}

export function getCrossPaneDropTargetPaneId(): Ref<number | null> {
  return crossPaneDropTargetPaneId;
}

export function registerDropContainer(info: {
  componentRef: Ref<Element | null>;
  entriesContainerRef: Ref<Element | null>;
  currentPath?: Ref<string>;
  disableBackgroundDrop?: boolean;
}): number {
  const id = nextId++;

  registry.push({
    id,
    componentRef: info.componentRef,
    entriesContainerRef: info.entriesContainerRef,
    currentPath: info.currentPath ?? ref(''),
    disableBackgroundDrop: info.disableBackgroundDrop ?? true,
  });

  return id;
}

export function unregisterDropContainer(id: number): void {
  const index = registry.findIndex(entry => entry.id === id);

  if (index !== -1) {
    registry.splice(index, 1);
  }
}
