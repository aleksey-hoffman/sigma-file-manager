<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectItemText,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { MEDIA_FITS } from '@/modules/navigator/composables/use-media-fit';
import type { MediaFit } from '@/types/user-settings';

const mediaFit = defineModel<MediaFit>({ required: true });

const { t } = useI18n();
</script>

<template>
  <Select v-model="mediaFit">
    <SelectTrigger class="media-fit-select__trigger">
      <SelectValue>
        {{ t(`settings.infoPanel.mediaFitOptions.${mediaFit}`) }}
      </SelectValue>
    </SelectTrigger>
    <SelectContent>
      <SelectItem
        v-for="mediaFitOption in MEDIA_FITS"
        :key="mediaFitOption"
        :value="mediaFitOption"
      >
        <SelectItemText>
          {{ t(`settings.infoPanel.mediaFitOptions.${mediaFitOption}`) }}
        </SelectItemText>
      </SelectItem>
    </SelectContent>
  </Select>
</template>

<style scoped>
.media-fit-select__trigger {
  width: 220px;
}
</style>
