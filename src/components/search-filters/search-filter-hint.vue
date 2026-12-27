<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { InfoIcon } from '@lucide/vue';
import { Button } from '@/components/ui/button';
import { getSearchKindAliases } from '@/utils/search-filter-labels';
import {
  getSearchFilterIssue,
  parseSearchQuery,
  quoteSearchFilter,
  SEARCH_KINDS,
} from '@/utils/search-filters';

const props = defineProps<{
  query: string;
}>();

const emit = defineEmits<{
  'update:query': [query: string];
}>();

const { t } = useI18n();

const issue = computed(() => {
  const aliases = getSearchKindAliases();
  return getSearchFilterIssue(parseSearchQuery(props.query, aliases).filters, aliases);
});

const message = computed(() => {
  if (!issue.value) return '';

  const { filter, state, raw } = issue.value;
  const isUnknown = state === 'unknown';

  if (filter.key === 'ext') {
    return isUnknown
      ? t('searchFilters.unknownExtension', { value: raw })
      : t('searchFilters.missingExtension', { example: 'ext:pdf' });
  }

  const kinds = SEARCH_KINDS.join(', ');
  return isUnknown
    ? t('searchFilters.unknownKind', {
        value: raw,
        kinds,
      })
    : t('searchFilters.missingKind', { kinds });
});

function searchAsText() {
  if (issue.value) {
    emit('update:query', quoteSearchFilter(props.query, issue.value.filter));
  }
}
</script>

<template>
  <div
    class="search-filter-hint"
    role="status"
  >
    <div
      v-if="issue"
      class="search-filter-hint__content"
    >
      <InfoIcon
        :size="14"
        class="search-filter-hint__icon"
        aria-hidden="true"
      />
      <span class="search-filter-hint__message">
        {{ message }}
        <Button
          v-if="issue.state === 'unknown'"
          variant="link"
          size="xs"
          class="search-filter-hint__action"
          @click="searchAsText"
        >
          {{ t('searchFilters.searchAsText') }}
        </Button>
      </span>
    </div>
  </div>
</template>

<style scoped>
.search-filter-hint__content {
  display: flex;
  align-items: flex-start;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  gap: 6px;
  line-height: 1.4;
}

.search-filter-hint__icon {
  flex-shrink: 0;
  margin-top: 1px;
  color: hsl(var(--warning));
}

.search-filter-hint__message {
  min-width: 0;
  overflow-wrap: anywhere;
}

.search-filter-hint__action {
  height: auto;
  padding: 0;
  font-size: 12px;
}
</style>
