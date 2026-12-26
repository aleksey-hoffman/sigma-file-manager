<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { CloudIcon } from '@lucide/vue';
import { useI18n } from 'vue-i18n';

const { t } = useI18n();
</script>

<template>
  <span
    class="file-browser-online-only-icon"
    role="img"
    :aria-label="t('fileBrowser.onlineOnly')"
    :title="t('fileBrowser.onlineOnly')"
  >
    <CloudIcon :size="12" />
  </span>
</template>

<style scoped>
.file-browser-online-only-icon {
  display: inline-flex;
  flex-shrink: 0;
  align-self: center;
  opacity: 0.6;
}
</style>
