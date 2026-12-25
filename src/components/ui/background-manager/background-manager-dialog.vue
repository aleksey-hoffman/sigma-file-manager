<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import {
  computed, ref, watch, onMounted, onUnmounted,
} from 'vue';
import { useI18n } from 'vue-i18n';
import { useEventListener } from '@vueuse/core';
import {
  GlobeIcon, ImageOffIcon, LoaderCircleIcon, PlusIcon, Trash2Icon,
} from '@lucide/vue';
import { getCurrentWebview } from '@tauri-apps/api/webview';
import {
  Drawer,
  DrawerContent,
  DrawerHeader,
  DrawerTitle,
} from '@/components/ui/drawer';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Skeleton } from '@/components/ui/skeleton';
import { toast } from '@/components/ui/toaster';
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip';
import {
  useBackgroundMedia,
  type BackgroundMediaTarget,
  type MediaItem,
} from '@/modules/home/composables/use-background-media';
import { useBackgroundMediaStore } from '@/stores/runtime/background-media';
import { useDeleteItems } from '@/composables/use-delete-items';
import { useVirtualFilesDrag } from '@/composables/use-virtual-files-drag';
import DeleteConfirmDialog from '@/modules/navigator/components/file-browser/delete-confirm-dialog.vue';
import { useWorkspacesStore } from '@/stores/storage/workspaces';

const props = defineProps<{
  open: boolean;
  target?: BackgroundMediaTarget;
}>();

const emit = defineEmits<{
  'update:open': [value: boolean];
}>();

const { t } = useI18n();
const backgroundMediaStore = useBackgroundMediaStore();
const {
  allMediaItems,
  currentItem,
  pendingMediaId,
  getMediaAvailability,
  getMediaPreview,
  getMediaSelectionId,
  getItemDisplayName,
  getMediaType,
  selectMedia,
  openFilePicker,
  addFilesFromPaths,
  addMediaUrl,
  handleCustomMediaDeleted,
} = useBackgroundMedia(props.target);

type CustomMediaItem = Extract<MediaItem, { kind: 'custom' }>;
type BuiltinMediaItem = Extract<MediaItem, { kind: 'builtin' }>;

const customMediaItems = computed(() => {
  return allMediaItems.value.filter((item): item is CustomMediaItem => item.kind === 'custom');
});
const builtinMediaItems = computed(() => {
  return allMediaItems.value.filter((item): item is BuiltinMediaItem => item.kind === 'builtin');
});
const currentMediaId = computed(() => (currentItem.value ? getMediaSelectionId(currentItem.value) : null));
const offeredBuiltinItems = computed(() => {
  return builtinMediaItems.value.filter(item => (
    getMediaAvailability(item) !== 'unavailable' || getMediaSelectionId(item) === currentMediaId.value
  ));
});
const hasUnavailableBuiltinItems = computed(() => {
  return offeredBuiltinItems.value.length < builtinMediaItems.value.length;
});

const workspacesStore = useWorkspacesStore();
const {
  deleteConfirm: {
    isOpen: isDeleteConfirmOpen,
    pendingPaths: deletePendingPaths,
    isProtected: isDeleteProtected,
    isTrashUnavailable,
    handleConfirm: handleDeleteConfirm,
    handleOpenChange: handleDeleteOpenChange,
  },
  deleteItems,
} = useDeleteItems();
const { getVirtualFileCount, claimVirtualFileDrop } = useVirtualFilesDrag();
const isAddingFiles = ref(false);
const isAddingUrl = ref(false);
const isContentReady = ref(false);
const urlInput = ref('');
const isDraggingOver = ref(false);

watch(
  () => props.open,
  async (isOpen) => {
    if (isOpen) {
      await backgroundMediaStore.refreshBackgrounds();
      backgroundMediaStore.retryCustomBackgrounds();
      isContentReady.value = props.open;
      void backgroundMediaStore.checkRemoteBackgrounds();
    }
    else {
      isContentReady.value = false;
    }
  },
  { immediate: true },
);

useEventListener(window, 'online', () => {
  if (props.open) {
    void backgroundMediaStore.checkRemoteBackgrounds();
  }
});

watch(() => workspacesStore.lastModifiedDirectoryPaths, () => {
  if (props.open) {
    void backgroundMediaStore.refreshCustomBackgrounds();
  }
});

async function deleteCustomMedia(path: string) {
  if (await deleteItems([{ path }])) {
    await handleCustomMediaDeleted(path);
  }
}

async function handleSelect(item: MediaItem) {
  if (getMediaAvailability(item) !== 'available') {
    return;
  }

  if (await selectMedia(item) === 'failed') {
    toast.error(t('backgroundManager.downloadFailed'));
  }
}

function handlePreviewError(item: CustomMediaItem) {
  backgroundMediaStore.markMediaUnusable(getMediaPreview(item).url);
}

function showAddError(error: unknown) {
  toast.error(t('backgroundManager.addFailed'), {
    description: error instanceof Error ? error.message : String(error),
  });
}

async function handleAddUrl() {
  const url = urlInput.value.trim();

  if (!url || isAddingUrl.value) {
    return;
  }

  try {
    isAddingUrl.value = true;
    await addMediaUrl(url);
    urlInput.value = '';
  }
  catch (error) {
    showAddError(error);
  }
  finally {
    isAddingUrl.value = false;
  }
}

async function handleDroppedFiles(paths: string[], mediaPaths: string[]) {
  try {
    if (getVirtualFileCount() > 0) {
      await claimVirtualFileDrop(paths, () => addFilesFromPaths(mediaPaths));
    }
    else {
      await addFilesFromPaths(mediaPaths);
    }
  }
  catch (error) {
    showAddError(error);
  }
}

async function handleDropZoneClick() {
  try {
    isAddingFiles.value = true;
    await openFilePicker();
  }
  catch (error) {
    showAddError(error);
  }
  finally {
    isAddingFiles.value = false;
  }
}

let unlistenDrop: (() => void) | null = null;

onMounted(() => {
  const imageExts = new Set(['jpg', 'jpeg', 'png', 'gif', 'webp']);
  const videoExts = new Set(['mp4', 'webm', 'ogg', 'mov', 'avi', 'mkv']);

  getCurrentWebview()
    .onDragDropEvent(async (event) => {
      if (!props.open) {
        return;
      }

      if (event.payload.type === 'enter' || event.payload.type === 'over') {
        isDraggingOver.value = true;
      }
      else if (event.payload.type === 'leave') {
        isDraggingOver.value = false;
      }
      else if (event.payload.type === 'drop') {
        isDraggingOver.value = false;

        const paths = (event.payload.paths as string[]) ?? [];
        const filtered = paths.filter((path) => {
          const ext = path.split('.').pop()?.toLowerCase() ?? '';
          return imageExts.has(ext) || videoExts.has(ext);
        });

        if (filtered.length === 0) {
          return;
        }

        await handleDroppedFiles(paths, filtered);
      }
    })
    .then((unlisten) => {
      unlistenDrop = unlisten;
    });
});

onUnmounted(() => {
  if (unlistenDrop) {
    unlistenDrop();
  }
});
</script>

<template>
  <Drawer
    :open="open"
    @update:open="emit('update:open', $event)"
  >
    <DrawerContent class="background-manager-dialog">
      <DrawerHeader>
        <DrawerTitle>
          {{ t('backgroundManager.title') }}
        </DrawerTitle>
      </DrawerHeader>

      <ScrollArea class="background-manager__scroll-area">
        <div
          v-if="!isContentReady"
          class="background-manager__loader"
        >
          <LoaderCircleIcon
            :size="28"
            class="background-manager__loader-icon"
          />
        </div>

        <div
          v-else
          class="background-manager__body animate-fade-in"
        >
          <div class="background-manager__section">
            <h3 class="background-manager__section-title">
              {{ t('backgroundManager.customBackgrounds') }}
            </h3>
            <div class="background-manager__url-input-row">
              <GlobeIcon
                :size="16"
                class="background-manager__url-input-icon"
              />
              <Input
                v-model="urlInput"
                class="background-manager__url-input"
                :placeholder="t('backgroundManager.addMediaUrlPlaceholder')"
                @keydown.enter="handleAddUrl"
              />
              <Button
                variant="secondary"
                size="sm"
                :disabled="!urlInput.trim() || isAddingUrl"
                @click="handleAddUrl"
              >
                <LoaderCircleIcon
                  v-if="isAddingUrl"
                  :size="14"
                  class="animate-sigma-ui-spin"
                />
                {{ t('common.add') }}
              </Button>
            </div>
            <div class="background-manager__grid">
              <button
                type="button"
                class="background-manager__drop-zone"
                :class="{
                  'background-manager__drop-zone--loading': isAddingFiles,
                  'background-manager__drop-zone--drag-over': isDraggingOver,
                }"
                @click="handleDropZoneClick"
              >
                <PlusIcon
                  :size="32"
                  class="background-manager__drop-zone-icon"
                />
                <span class="background-manager__drop-zone-title">
                  {{ t('backgroundManager.dropZoneClickToBrowse') }}
                </span>
                <span class="background-manager__drop-zone-hint">
                  {{ t('backgroundManager.dropZoneOrDropFiles') }}
                </span>
              </button>

              <div
                v-for="item in customMediaItems"
                :key="item.id"
                class="background-manager__item"
                :class="{
                  'background-manager__item--selected': getMediaSelectionId(item) === currentMediaId,
                  'background-manager__item--unusable': getMediaAvailability(item) === 'unavailable',
                }"
                @click="handleSelect(item)"
              >
                <div class="background-manager__item-thumb">
                  <div
                    v-if="getMediaAvailability(item) === 'unavailable'"
                    class="background-manager__item-placeholder"
                  >
                    <ImageOffIcon :size="24" />
                  </div>
                  <img
                    v-else-if="item.type === 'image'"
                    :src="getMediaPreview(item).url"
                    :alt="getItemDisplayName(item)"
                    class="background-manager__item-media"
                    loading="lazy"
                    @error="handlePreviewError(item)"
                  >
                  <video
                    v-else
                    :src="getMediaPreview(item).url + '#t=0.5'"
                    class="background-manager__item-media"
                    muted
                    preload="metadata"
                    @error="handlePreviewError(item)"
                  />
                </div>

                <div class="background-manager__item-overlay">
                  <div class="background-manager__item-overlay-text">
                    <span class="background-manager__item-name">{{ getItemDisplayName(item) }}</span>
                    <span class="background-manager__item-type">
                      <template v-if="getMediaAvailability(item) === 'unavailable'">
                        {{ t('backgroundManager.cannotDisplay') }}
                      </template>
                      <template v-else>
                        {{ t(item.type === 'image' ? 'common.image' : 'common.video') }}
                      </template>
                    </span>
                  </div>
                </div>

                <div class="background-manager__item-actions">
                  <Tooltip>
                    <TooltipTrigger as-child>
                      <Button
                        variant="ghost"
                        size="icon"
                        class="background-manager__item-delete"
                        @click.stop="deleteCustomMedia(item.path)"
                      >
                        <Trash2Icon :size="16" />
                      </Button>
                    </TooltipTrigger>
                    <TooltipContent>
                      {{ t('fileBrowser.actions.delete') }}
                    </TooltipContent>
                  </Tooltip>
                </div>
              </div>
            </div>
          </div>

          <div class="background-manager__section">
            <h3 class="background-manager__section-title">
              {{ t('backgroundManager.defaultBackgrounds') }}
            </h3>

            <p
              v-if="hasUnavailableBuiltinItems"
              class="background-manager__hint"
            >
              {{ t('backgroundManager.defaultsUnavailable') }}
            </p>

            <div class="background-manager__grid">
              <template
                v-for="item in offeredBuiltinItems"
                :key="item.data.fileName"
              >
                <Skeleton
                  v-if="getMediaAvailability(item) === 'checking'"
                  class="background-manager__item-skeleton"
                />
                <div
                  v-else
                  class="background-manager__item animate-fade-in"
                  :class="{
                    'background-manager__item--selected': getMediaSelectionId(item) === currentMediaId,
                    'background-manager__item--unusable': getMediaAvailability(item) === 'unavailable',
                  }"
                  @click="handleSelect(item)"
                >
                  <div class="background-manager__item-thumb">
                    <div
                      v-if="getMediaAvailability(item) === 'unavailable'"
                      class="background-manager__item-placeholder"
                    >
                      <ImageOffIcon :size="24" />
                    </div>
                    <img
                      v-else-if="getMediaPreview(item).type === 'image'"
                      :src="getMediaPreview(item).url"
                      :alt="getItemDisplayName(item)"
                      class="background-manager__item-media"
                      loading="lazy"
                    >
                    <video
                      v-else
                      :src="getMediaPreview(item).url + '#t=0.5'"
                      class="background-manager__item-media"
                      muted
                      preload="metadata"
                    />
                  </div>

                  <div class="background-manager__item-overlay">
                    <div class="background-manager__item-overlay-text">
                      <span class="background-manager__item-name">{{ getItemDisplayName(item) }}</span>
                      <span class="background-manager__item-type">
                        <template v-if="getMediaAvailability(item) === 'unavailable'">
                          {{ t('backgroundManager.notAvailableNow') }}
                        </template>
                        <template v-else>
                          {{ item.data.author }} · {{ t(getMediaType(item) === 'image' ? 'common.image' : 'common.video') }}
                        </template>
                      </span>
                    </div>
                  </div>

                  <div
                    v-if="getMediaSelectionId(item) === pendingMediaId"
                    class="background-manager__item-pending animate-fade-in-fast"
                  >
                    <LoaderCircleIcon
                      :size="24"
                      class="animate-sigma-ui-spin"
                    />
                  </div>
                </div>
              </template>
            </div>
          </div>
        </div>
      </ScrollArea>
    </DrawerContent>
  </Drawer>

  <DeleteConfirmDialog
    :open="isDeleteConfirmOpen"
    :paths="deletePendingPaths"
    :protected-items="isDeleteProtected"
    :trash-unavailable="isTrashUnavailable"
    @update:open="handleDeleteOpenChange"
    @confirm="handleDeleteConfirm"
  />
</template>

<style>
.background-manager-dialog {
  display: flex;
  overflow: hidden;
  height: min(500px, 80vh);
  min-height: 0;
  flex-direction: column;
}

.background-manager__scroll-area {
  overflow: hidden;
  min-height: 0;
  flex: 1;
}

.background-manager__loader {
  display: flex;
  flex: 1;
  align-items: center;
  justify-content: center;
  padding: 48px 0;
}

.background-manager__loader-icon {
  animation: spin 1s linear infinite;
  color: hsl(var(--muted-foreground));
}

@keyframes spin {
  from {
    transform: rotate(0deg);
  }

  to {
    transform: rotate(360deg);
  }
}

.background-manager__body {
  padding: 8px 24px 24px;
}

.background-manager__section {
  margin-bottom: 32px;
}

.background-manager__section:last-child {
  margin-bottom: 0;
}

.background-manager__section-title {
  margin: 0 0 8px;
  color: hsl(var(--foreground));
  font-size: 15px;
  font-weight: 600;
}

.background-manager__grid {
  display: grid;
  gap: 16px;
  grid-auto-rows: 1fr;
  grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
}

.background-manager__drop-zone {
  display: flex;
  min-height: 0;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 12px;
  border: 2px dashed hsl(var(--border));
  border-radius: var(--radius-md);
  aspect-ratio: 4 / 3;
  background: hsl(var(--muted) / 30%);
  cursor: pointer;
  transition:
    background-color var(--motion-quick) var(--motion-ease),
    border-color var(--motion-quick) var(--motion-ease),
    opacity var(--motion-quick) var(--motion-ease);
}

.background-manager__drop-zone:hover {
  border-color: hsl(var(--primary));
  background: hsl(var(--primary) / 8%);
}

.background-manager__drop-zone--loading {
  cursor: wait;
  opacity: 0.7;
}

.background-manager__drop-zone--drag-over {
  border-color: hsl(var(--primary));
  background: hsl(var(--primary) / 12%);
}

.background-manager__drop-zone--drag-over .background-manager__drop-zone-icon {
  color: hsl(var(--primary));
}

.background-manager__drop-zone-icon {
  width: 24px;
  height: 24px;
  flex-shrink: 0;
  margin-bottom: 8px;
  color: hsl(var(--muted-foreground));
}

.background-manager__drop-zone:hover .background-manager__drop-zone-icon {
  color: hsl(var(--primary));
}

.background-manager__drop-zone-title {
  color: hsl(var(--foreground));
  font-size: 14px;
  font-weight: 500;
}

.background-manager__drop-zone-hint {
  margin-top: 4px;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
}

.background-manager__url-input-row {
  display: flex;
  align-items: center;
  margin-bottom: 12px;
  gap: 8px;
}

.background-manager__url-input-icon {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
}

.background-manager__url-input {
  height: 2rem;
  flex: 1;
  font-size: 13px;
}

.background-manager__item {
  position: relative;
  overflow: hidden;
  min-height: 0;
  border-radius: var(--radius-md);
  aspect-ratio: 4 / 3;
  cursor: pointer;
  -webkit-mask-image: radial-gradient(white, black);
  transition: box-shadow var(--motion-quick) var(--motion-ease);
}

.background-manager__item--unusable {
  cursor: default;
}

.background-manager__item-skeleton {
  aspect-ratio: 4 / 3;
  background-color: hsl(var(--foreground) / 8%);
}

.background-manager__item-placeholder {
  display: flex;
  width: 100%;
  height: 100%;
  align-items: center;
  justify-content: center;
  padding-bottom: 32px;
  background: hsl(var(--muted));
  color: hsl(var(--muted-foreground));
}

.background-manager__item-pending {
  position: absolute;
  z-index: 4;
  display: flex;
  align-items: center;
  justify-content: center;
  background: hsl(0deg 0% 0% / 40%);
  color: #ffffff;
  inset: 0;
}

.background-manager__hint {
  margin: 0 0 12px;
  color: hsl(var(--muted-foreground));
  font-size: 13px;
}

.background-manager__item:hover {
  box-shadow: 0 4px 12px hsl(0deg 0% 0% / 25%);
}

.background-manager__item--selected::before {
  position: absolute;
  z-index: 5;
  border: 2px solid hsl(var(--primary));
  border-radius: var(--radius-md);
  content: '';
  inset: 0;
  pointer-events: none;
}

.background-manager__item-thumb {
  position: absolute;
  inset: 0;
}

.background-manager__item-media {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.background-manager__item-overlay {
  position: absolute;
  z-index: 1;
  right: -1px;
  bottom: -1px;
  left: -1px;
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  padding: 12px;
  backdrop-filter: blur(8px);
  background: linear-gradient(to top, hsl(0deg 0% 0% / 70%), hsl(0deg 0% 0% / 20%));
  gap: 8px;
}

.background-manager__item:hover .background-manager__item-overlay {
  background: linear-gradient(to top, hsl(0deg 0% 0% / 79%), hsl(0deg 0% 0% / 25%));
}

.background-manager__item-overlay-text {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  justify-content: center;
}

.background-manager__item-name {
  display: block;
  overflow: hidden;
  color: #ffffff;
  font-size: 12px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.background-manager__item-type {
  color: hsl(0deg 0% 100% / 80%);
  font-size: 11px;
}

.background-manager__item-actions {
  position: absolute;
  z-index: 6;
  top: 8px;
  right: 8px;
  display: flex;
  align-items: center;
  gap: 4px;
}

.background-manager__item-delete {
  background: hsl(0deg 0% 0% / 50%) !important;
  color: #ffffff !important;
  opacity: 0;
}

.background-manager__item:hover .background-manager__item-delete {
  opacity: 1;
}

.background-manager__item--selected .background-manager__item-delete {
  opacity: 1;
}
</style>
