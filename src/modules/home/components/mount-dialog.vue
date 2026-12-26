<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, markRaw, ref, watch } from 'vue';
import { useRouter } from 'vue-router';
import { useI18n } from 'vue-i18n';
import { invoke } from '@tauri-apps/api/core';
import {
  HardDriveIcon,
  Loader2Icon,
  NetworkIcon,
  UsbIcon,
} from '@lucide/vue';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { Tabs, TabsList, TabsTrigger, TabsContent } from '@/components/ui/tabs';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { toast, ToastStatic } from '@/components/ui/toaster';
import { usePlatformStore } from '@/stores/runtime/platform';
import { openNavigatorPath } from '@/utils/open-navigator-directory';
import toReadableBytes from '@/utils/to-readable-bytes';
import type { MountableDevice } from '@/types/drive-info';
import {
  getNetworkProtocols,
  mountDevice,
  mountNetworkShare,
  parsePort,
  type NetworkProtocol,
  type NetworkShareForm,
} from '@/modules/home/utils/mount';

type TabId = 'devices' | 'network';

const props = defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  'update:open': [value: boolean];
}>();

const { t } = useI18n();
const router = useRouter();
const platformStore = usePlatformStore();

const protocolLabels: Record<NetworkProtocol, string> = {
  smb: 'SMB',
  sshfs: 'SSHFS',
  nfs: 'NFS',
};

const activeTab = ref<TabId>('devices');
const devices = ref<MountableDevice[]>([]);
const isScanning = ref(false);
const scanError = ref<string | null>(null);
const mountingDevicePath = ref<string | null>(null);
const deviceError = ref<string | null>(null);

const form = ref<NetworkShareForm>(createEmptyForm());
const isConnecting = ref(false);
const connectionError = ref<string | null>(null);

const canMountDevices = computed(() => platformStore.isLinux || platformStore.isMacOS);
const protocols = computed(() => getNetworkProtocols(platformStore.currentPlatform));
const showMountNameField = computed(() => !platformStore.isWindows && form.value.protocol !== 'smb');
const usesCredentials = computed(() => form.value.protocol !== 'nfs');
const showPortField = computed(() => form.value.protocol === 'sshfs');
const parsedPort = computed(() => parsePort(form.value.port));
const isPortInvalid = computed(() => showPortField.value && !parsedPort.value.isValid);
const isRemotePathOptional = computed(() => form.value.protocol === 'sshfs');

const dialogTitle = computed(() => (
  canMountDevices.value ? t('drives.mountDevice') : t('mountDialog.networkTitle')
));

const dialogDescription = computed(() => (
  canMountDevices.value ? t('mountDialog.devicesDescription') : t('mountDialog.networkDescription')
));

const remotePathLabel = computed(() => (
  form.value.protocol === 'smb' ? t('mountDialog.sharedFolder') : t('mountDialog.remotePath')
));

const remotePathPlaceholder = computed(() => {
  if (form.value.protocol === 'sshfs') {
    return '/home/user';
  }

  if (form.value.protocol === 'nfs') {
    return '/export/share';
  }

  return 'share';
});

const canConnect = computed(() => (
  form.value.host.trim() !== ''
  && !isPortInvalid.value
  && !isConnecting.value
));

function createEmptyForm(): NetworkShareForm {
  return {
    protocol: 'smb',
    host: '',
    port: '',
    username: '',
    password: '',
    remotePath: '',
    mountName: '',
  };
}

function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function selectProtocol(protocol: NetworkProtocol) {
  form.value.protocol = protocol;
  connectionError.value = null;
}

watch(() => props.open, (isOpen) => {
  if (isOpen) {
    activeTab.value = canMountDevices.value ? 'devices' : 'network';

    if (!protocols.value.includes(form.value.protocol)) {
      form.value.protocol = protocols.value[0];
    }

    if (canMountDevices.value) {
      void scanDevices();
    }

    return;
  }

  form.value.password = '';
  connectionError.value = null;
  deviceError.value = null;
});

watch(activeTab, (tab) => {
  if (tab === 'devices' && props.open && canMountDevices.value) {
    void scanDevices();
  }
});

async function scanDevices() {
  if (isScanning.value) {
    return;
  }

  isScanning.value = true;
  scanError.value = null;

  try {
    devices.value = await invoke<MountableDevice[]>('get_mountable_devices');
  }
  catch (error) {
    devices.value = [];
    scanError.value = errorText(error);
  }
  finally {
    isScanning.value = false;
  }
}

function showMountedToast(title: string, mountPoint: string) {
  const toastId = toast.custom(markRaw(ToastStatic), {
    componentProps: {
      data: {
        icon: HardDriveIcon,
        title,
        description: mountPoint,
        ...(mountPoint && {
          actionText: t('common.open'),
          onAction: () => {
            toast.dismiss(toastId);
            openNavigatorPath(router, mountPoint);
          },
        }),
      },
    },
    duration: 8000,
  });
}

function showErrorToast(title: string, description?: string) {
  toast.custom(markRaw(ToastStatic), {
    componentProps: {
      data: {
        type: 'error',
        title,
        description,
      },
    },
  });
}

function finishMount(title: string, mountPoint: string) {
  if (props.open && mountPoint) {
    emit('update:open', false);
    openNavigatorPath(router, mountPoint);
    return;
  }

  showMountedToast(title, mountPoint);
}

async function handleMountDevice(device: MountableDevice) {
  if (mountingDevicePath.value) {
    return;
  }

  mountingDevicePath.value = device.device_path;
  deviceError.value = null;

  try {
    const mountPoint = await mountDevice(device.device_path);
    devices.value = devices.value.filter(
      candidate => candidate.device_path !== device.device_path,
    );
    finishMount(t('mountDialog.mounted', { name: device.name }), mountPoint);
  }
  catch (error) {
    const message = t('mountDialog.mountFailed', {
      name: device.name,
      error: errorText(error),
    });

    if (props.open) {
      deviceError.value = message;
      return;
    }

    showErrorToast(message);
  }
  finally {
    mountingDevicePath.value = null;
  }
}

async function handleConnect() {
  if (!canConnect.value) {
    return;
  }

  isConnecting.value = true;
  connectionError.value = null;
  const host = form.value.host.trim();

  try {
    const mountPoint = await mountNetworkShare(form.value);
    form.value = {
      ...createEmptyForm(),
      protocol: form.value.protocol,
    };
    finishMount(t('mountDialog.connected', { name: host }), mountPoint);
  }
  catch (error) {
    if (props.open) {
      connectionError.value = errorText(error);
      return;
    }

    showErrorToast(t('mountDialog.connectFailed', { name: host }), errorText(error));
  }
  finally {
    isConnecting.value = false;
  }
}

function getDeviceDetails(device: MountableDevice): string {
  const details = [device.device_path, device.file_system, toReadableBytes(device.size, 1)];

  if (!device.is_removable) {
    details.unshift(t('mountDialog.internalDrive'));
  }

  return details.join(' · ');
}

function handleOpenChange(isOpen: boolean) {
  emit('update:open', isOpen);
}
</script>

<template>
  <Dialog
    :open="open"
    @update:open="handleOpenChange"
  >
    <DialogContent class="mount-dialog">
      <DialogHeader>
        <DialogTitle>
          {{ dialogTitle }}
        </DialogTitle>

        <DialogDescription>
          {{ dialogDescription }}
        </DialogDescription>
      </DialogHeader>

      <Tabs v-model="activeTab">
        <TabsList
          v-if="canMountDevices"
          class="mount-dialog__tabs-list"
        >
          <TabsTrigger
            value="devices"
            class="mount-dialog__tab-trigger"
          >
            <HardDriveIcon :size="14" />
            {{ t('mountDialog.devicesTab') }}
          </TabsTrigger>

          <TabsTrigger
            value="network"
            class="mount-dialog__tab-trigger"
          >
            <NetworkIcon :size="14" />
            {{ t('mountDialog.networkTab') }}
          </TabsTrigger>
        </TabsList>

        <TabsContent
          v-if="canMountDevices"
          value="devices"
          class="mount-dialog__body"
        >
          <div
            v-if="isScanning && devices.length === 0"
            class="mount-dialog__status"
          >
            <Loader2Icon
              :size="16"
              class="mount-dialog__spinner"
            />

            <span>{{ t('mountDialog.scanning') }}...</span>
          </div>

          <div
            v-else-if="scanError"
            class="mount-dialog__error"
          >
            {{ t('mountDialog.scanFailed', { error: scanError }) }}
          </div>

          <div
            v-else-if="devices.length === 0"
            class="mount-dialog__status"
          >
            {{ t('mountDialog.noDevicesFound') }}
          </div>

          <div
            v-else
            class="mount-dialog__list"
          >
            <button
              v-for="device in devices"
              :key="device.device_path"
              type="button"
              class="mount-dialog__device"
              :disabled="mountingDevicePath !== null"
              :aria-busy="mountingDevicePath === device.device_path"
              @click="handleMountDevice(device)"
            >
              <component
                :is="device.is_removable ? UsbIcon : HardDriveIcon"
                :size="18"
                class="mount-dialog__device-icon"
              />

              <div class="mount-dialog__device-info">
                <div class="mount-dialog__device-name">
                  {{ device.name }}
                </div>

                <div class="mount-dialog__device-details">
                  {{ getDeviceDetails(device) }}
                </div>
              </div>

              <span class="mount-dialog__mount-label">
                <Loader2Icon
                  v-if="mountingDevicePath === device.device_path"
                  :size="14"
                  class="mount-dialog__spinner"
                />

                <template v-else>
                  {{ t('mountDialog.mount') }}
                </template>
              </span>
            </button>
          </div>

          <div
            v-if="deviceError"
            class="mount-dialog__error"
          >
            {{ deviceError }}
          </div>

          <Button
            class="mount-dialog__rescan"
            variant="outline"
            :disabled="isScanning"
            @click="scanDevices"
          >
            <Loader2Icon
              v-if="isScanning"
              :size="14"
              class="mount-dialog__spinner"
            />
            {{ t('mountDialog.rescan') }}
          </Button>
        </TabsContent>

        <TabsContent
          value="network"
          class="mount-dialog__body"
        >
          <form
            class="mount-dialog__form"
            @submit.prevent="handleConnect"
          >
            <div
              v-if="protocols.length > 1"
              class="mount-dialog__protocol-selector"
              role="radiogroup"
            >
              <button
                v-for="protocol in protocols"
                :key="protocol"
                type="button"
                role="radio"
                class="mount-dialog__protocol"
                :class="{ 'mount-dialog__protocol--active': form.protocol === protocol }"
                :aria-checked="form.protocol === protocol"
                @click="selectProtocol(protocol)"
              >
                {{ protocolLabels[protocol] }}
              </button>
            </div>

            <div class="mount-dialog__field-row">
              <div class="mount-dialog__field mount-dialog__field--grow">
                <Label for="mount-dialog-host">{{ t('mountDialog.host') }}</Label>

                <Input
                  id="mount-dialog-host"
                  v-model="form.host"
                  placeholder="192.168.1.100"
                  spellcheck="false"
                />
              </div>

              <div
                v-if="showPortField"
                class="mount-dialog__field mount-dialog__field--port"
              >
                <Label for="mount-dialog-port">{{ t('mountDialog.port') }}</Label>

                <Input
                  id="mount-dialog-port"
                  v-model="form.port"
                  inputmode="numeric"
                  placeholder="22"
                  :aria-invalid="isPortInvalid"
                />
              </div>
            </div>

            <div
              v-if="isPortInvalid"
              class="mount-dialog__hint mount-dialog__hint--error"
            >
              {{ t('mountDialog.invalidPort') }}
            </div>

            <div class="mount-dialog__field">
              <Label for="mount-dialog-remote-path">
                {{ remotePathLabel }}
                <span
                  v-if="isRemotePathOptional"
                  class="mount-dialog__optional"
                >{{ t('mountDialog.optional') }}</span>
              </Label>

              <Input
                id="mount-dialog-remote-path"
                v-model="form.remotePath"
                :placeholder="remotePathPlaceholder"
                spellcheck="false"
              />
            </div>

            <div
              v-if="usesCredentials"
              class="mount-dialog__field-row"
            >
              <div class="mount-dialog__field mount-dialog__field--grow">
                <Label for="mount-dialog-username">
                  {{ t('mountDialog.username') }}
                  <span class="mount-dialog__optional">{{ t('mountDialog.optional') }}</span>
                </Label>

                <Input
                  id="mount-dialog-username"
                  v-model="form.username"
                  spellcheck="false"
                />
              </div>

              <div class="mount-dialog__field mount-dialog__field--grow">
                <Label for="mount-dialog-password">
                  {{ t('mountDialog.password') }}
                  <span class="mount-dialog__optional">{{ t('mountDialog.optional') }}</span>
                </Label>

                <Input
                  id="mount-dialog-password"
                  v-model="form.password"
                  type="password"
                />
              </div>
            </div>

            <div
              v-if="showMountNameField"
              class="mount-dialog__field"
            >
              <Label for="mount-dialog-mount-name">
                {{ t('mountDialog.mountName') }}
                <span class="mount-dialog__optional">{{ t('mountDialog.optional') }}</span>
              </Label>

              <Input
                id="mount-dialog-mount-name"
                v-model="form.mountName"
                :placeholder="t('mountDialog.mountNamePlaceholder')"
                spellcheck="false"
              />
            </div>

            <div
              v-if="connectionError"
              class="mount-dialog__error"
              role="alert"
            >
              {{ connectionError }}
            </div>

            <Button
              type="submit"
              class="mount-dialog__connect"
              :disabled="!canConnect"
            >
              <Loader2Icon
                v-if="isConnecting"
                :size="14"
                class="mount-dialog__spinner"
              />
              {{ t('mountDialog.connect') }}
            </Button>
          </form>
        </TabsContent>
      </Tabs>
    </DialogContent>
  </Dialog>
</template>

<style>
.mount-dialog {
  max-width: 440px;
}

.mount-dialog__tabs-list {
  width: 100%;
  margin-bottom: 4px;
}

.mount-dialog__body {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.mount-dialog__status {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px 0;
  color: hsl(var(--muted-foreground));
  font-size: 13px;
  gap: 8px;
  text-align: center;
}

.mount-dialog__spinner {
  animation: sigma-ui-spin 0.8s linear infinite;
}

.mount-dialog__list {
  display: flex;
  max-height: 320px;
  flex-direction: column;
  gap: 4px;
  overflow-y: auto;
}

.mount-dialog__device {
  display: flex;
  align-items: center;
  padding: 10px 12px;
  border: none;
  border-radius: var(--radius);
  background: transparent;
  color: hsl(var(--foreground));
  cursor: pointer;
  gap: 12px;
  text-align: start;
  transition: background-color var(--motion-quick) var(--motion-ease);
}

.mount-dialog__device:hover:not(:disabled) {
  background-color: hsl(var(--muted));
}

.mount-dialog__device:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: var(--ring-outline-offset);
}

.mount-dialog__device:disabled {
  cursor: default;
  opacity: 0.6;
}

.mount-dialog__device[aria-busy="true"] {
  cursor: wait;
  opacity: 1;
}

.mount-dialog__device-icon {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
}

.mount-dialog__device-info {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  gap: 2px;
}

.mount-dialog__device-name {
  overflow: hidden;
  font-size: 13px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mount-dialog__device-details {
  overflow: hidden;
  color: hsl(var(--muted-foreground));
  font-size: 11px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.mount-dialog__mount-label {
  flex-shrink: 0;
  color: hsl(var(--primary));
  font-size: 12px;
  font-weight: 500;
}

.mount-dialog__rescan {
  align-self: center;
  gap: 6px;
}

.mount-dialog__protocol-selector {
  display: flex;
  overflow: hidden;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius);
}

.mount-dialog__protocol {
  flex: 1;
  padding: 6px 8px;
  border: none;
  background: transparent;
  color: hsl(var(--muted-foreground));
  cursor: pointer;
  font-size: 12px;
  font-weight: 500;
  transition: background-color var(--motion-quick) var(--motion-ease), color var(--motion-quick) var(--motion-ease);
}

.mount-dialog__protocol:hover:not(.mount-dialog__protocol--active) {
  background-color: hsl(var(--muted));
  color: hsl(var(--foreground));
}

.mount-dialog__protocol:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
  outline-offset: -2px;
}

.mount-dialog__protocol--active {
  background-color: hsl(var(--primary));
  color: hsl(var(--primary-foreground));
}

.mount-dialog__form {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.mount-dialog__field-row {
  display: flex;
  gap: 8px;
}

.mount-dialog__field {
  display: flex;
  min-width: 0;
  flex-direction: column;
  gap: 6px;
}

.mount-dialog__field--grow {
  flex: 1;
}

.mount-dialog__field--port {
  width: 84px;
  flex-shrink: 0;
}

.mount-dialog__optional {
  color: hsl(var(--muted-foreground));
  font-weight: 400;
  margin-inline-start: 4px;
}

.mount-dialog__hint {
  margin-top: -6px;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
}

.mount-dialog__hint--error {
  color: hsl(var(--destructive));
}

.mount-dialog__error {
  padding: 8px 10px;
  border: 1px solid hsl(var(--destructive) / 30%);
  border-radius: var(--radius);
  background-color: hsl(var(--destructive) / 10%);
  color: hsl(var(--destructive));
  font-size: 12px;
  overflow-wrap: anywhere;
  white-space: pre-line;
}

.mount-dialog__connect {
  align-self: flex-end;
  gap: 8px;
}
</style>
