<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { computed, nextTick, ref, useId } from 'vue';
import { useI18n } from 'vue-i18n';
import {
  ArrowDownIcon,
  ArrowUpIcon,
  CaseSensitiveIcon,
  RegexIcon,
  XIcon,
} from '@lucide/vue';
import dayjs from 'dayjs';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import type { RenameRule } from '../types';
import { ITEM_ORDERS, type ItemOrder } from '../composables/use-bulk-rename';
import { RULE_ICONS } from '../rule-icons';
import {
  DATE_FORMATS,
  hasToken,
  PATTERN_TOKENS,
  type PatternToken,
  type RuleError,
} from '../utils/rename-rules';

const props = defineProps<{
  error?: RuleError;
  isFirst: boolean;
  isLast: boolean;
}>();

const emit = defineEmits<{
  move: [distance: -1 | 1];
  remove: [];
}>();

const rule = defineModel<RenameRule>('rule', { required: true });
const order = defineModel<ItemOrder>('order', { required: true });

const TARGETS = ['name', 'extension', 'both'] as const;
const SIDES = ['start', 'end'] as const;
const LETTER_CASES = ['lower', 'upper', 'title', 'sentence'] as const;

const { t } = useI18n();
const fieldId = useId();
const patternInputRef = ref<InstanceType<typeof Input> | null>(null);
const exampleDate = dayjs();

const title = computed(() => t(`bulkRename.rules.${rule.value.type}`));
const errorText = computed(() => {
  if (!props.error) {
    return '';
  }

  return props.error.kind === 'slowRegex'
    ? t('bulkRename.slowRegex')
    : t('bulkRename.invalidRegex', { reason: props.error.detail });
});

async function insertToken(token: PatternToken) {
  if (rule.value.type !== 'pattern') {
    return;
  }

  const input = patternInputRef.value?.$el as HTMLInputElement | undefined;
  const { pattern } = rule.value;
  const start = input?.selectionStart ?? pattern.length;
  const end = input?.selectionEnd ?? start;
  const text = `{${token}}`;
  rule.value.pattern = pattern.slice(0, start) + text + pattern.slice(end);
  await nextTick();
  input?.focus();
  input?.setSelectionRange(start + text.length, start + text.length);
}
</script>

<template>
  <section
    class="bulk-rename-rule"
    :aria-label="title"
  >
    <header class="bulk-rename-rule__header">
      <component
        :is="RULE_ICONS[rule.type]"
        :size="14"
        class="bulk-rename-rule__icon"
      />
      <h3 class="bulk-rename-rule__title">
        {{ title }}
      </h3>
      <template v-if="!isFirst || !isLast">
        <Button
          variant="ghost"
          size="icon"
          class="bulk-rename-rule__action"
          :disabled="isFirst"
          :title="t('bulkRename.moveUp')"
          :aria-label="t('bulkRename.moveUp')"
          @click="emit('move', -1)"
        >
          <ArrowUpIcon :size="14" />
        </Button>
        <Button
          variant="ghost"
          size="icon"
          class="bulk-rename-rule__action"
          :disabled="isLast"
          :title="t('bulkRename.moveDown')"
          :aria-label="t('bulkRename.moveDown')"
          @click="emit('move', 1)"
        >
          <ArrowDownIcon :size="14" />
        </Button>
      </template>
      <Button
        variant="ghost"
        size="icon"
        class="bulk-rename-rule__action"
        :title="t('bulkRename.removeRule')"
        :aria-label="t('bulkRename.removeRule')"
        @click="emit('remove')"
      >
        <XIcon :size="14" />
      </Button>
    </header>

    <template v-if="rule.type === 'replace'">
      <div class="bulk-rename-rule__find">
        <Input
          v-model="rule.find"
          dir="auto"
          spellcheck="false"
          class="bulk-rename-rule__find-input"
          :placeholder="t('bulkRename.find')"
          :aria-label="t('bulkRename.find')"
          :aria-invalid="!!error"
          :aria-describedby="error ? `${fieldId}-error` : undefined"
        />
        <Tooltip>
          <TooltipTrigger as-child>
            <button
              type="button"
              class="bulk-rename-rule__toggle"
              :aria-label="t('bulkRename.matchCase')"
              :aria-pressed="rule.matchCase"
              @click="rule.matchCase = !rule.matchCase"
            >
              <CaseSensitiveIcon :size="16" />
            </button>
          </TooltipTrigger>
          <TooltipContent>{{ t('bulkRename.matchCase') }}</TooltipContent>
        </Tooltip>
        <Tooltip>
          <TooltipTrigger as-child>
            <button
              type="button"
              class="bulk-rename-rule__toggle"
              :aria-label="t('bulkRename.regex')"
              :aria-pressed="rule.isRegex"
              @click="rule.isRegex = !rule.isRegex"
            >
              <RegexIcon :size="14" />
            </button>
          </TooltipTrigger>
          <TooltipContent>{{ t('bulkRename.regex') }}</TooltipContent>
        </Tooltip>
      </div>
      <p
        v-if="error"
        :id="`${fieldId}-error`"
        class="bulk-rename-rule__error"
        role="alert"
      >
        {{ errorText }}
      </p>
      <Input
        v-model="rule.replacement"
        dir="auto"
        spellcheck="false"
        :placeholder="t('bulkRename.replaceWith')"
        :aria-label="t('bulkRename.replaceWith')"
      />
      <p
        v-if="rule.isRegex && !error"
        class="bulk-rename-rule__hint"
      >
        {{ t('bulkRename.regexHint', { first: '$1', named: '$<name>' }) }}
      </p>
    </template>

    <template v-else-if="rule.type === 'pattern'">
      <Input
        ref="patternInputRef"
        v-model="rule.pattern"
        dir="ltr"
        spellcheck="false"
        :aria-label="t('bulkRename.rules.pattern')"
      />
      <div class="bulk-rename-rule__tokens">
        <button
          v-for="token in PATTERN_TOKENS"
          :key="token"
          type="button"
          class="bulk-rename-rule__token"
          :title="`{${token}}`"
          @click="insertToken(token)"
        >
          {{ t(`bulkRename.tokens.${token}`) }}
        </button>
      </div>
      <template v-if="hasToken(rule.pattern, 'counter')">
        <div class="bulk-rename-rule__fields">
          <label class="bulk-rename-rule__field">
            <span>{{ t('bulkRename.counterStart') }}</span>
            <Input
              v-model="rule.counterStart"
              type="number"
            />
          </label>
          <label class="bulk-rename-rule__field">
            <span>{{ t('bulkRename.counterStep') }}</span>
            <Input
              v-model="rule.counterStep"
              type="number"
            />
          </label>
          <label class="bulk-rename-rule__field">
            <span>{{ t('bulkRename.counterDigits') }}</span>
            <Input
              v-model="rule.counterDigits"
              type="number"
              min="1"
              max="20"
            />
          </label>
        </div>
        <div class="bulk-rename-rule__option">
          <span :id="`${fieldId}-order`">{{ t('bulkRename.order') }}</span>
          <Select v-model="order">
            <SelectTrigger :aria-labelledby="`${fieldId}-order`">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="itemOrder in ITEM_ORDERS"
                :key="itemOrder"
                :value="itemOrder"
              >
                {{ t(`bulkRename.orders.${itemOrder}`) }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>
      </template>
      <div
        v-if="hasToken(rule.pattern, 'date')"
        class="bulk-rename-rule__option"
      >
        <span :id="`${fieldId}-date`">{{ t('bulkRename.tokens.date') }}</span>
        <Select v-model="rule.dateFormat">
          <SelectTrigger :aria-labelledby="`${fieldId}-date`">
            <SelectValue />
          </SelectTrigger>
          <SelectContent>
            <SelectItem
              v-for="format in DATE_FORMATS"
              :key="format"
              :value="format"
            >
              {{ exampleDate.format(format) }}
            </SelectItem>
          </SelectContent>
        </Select>
      </div>
    </template>

    <template v-else-if="rule.type === 'case'">
      <Select v-model="rule.letterCase">
        <SelectTrigger :aria-label="title">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="letterCase in LETTER_CASES"
            :key="letterCase"
            :value="letterCase"
          >
            {{ t(`bulkRename.letterCases.${letterCase}`) }}
          </SelectItem>
        </SelectContent>
      </Select>
    </template>

    <template v-else>
      <Input
        v-if="rule.type === 'insert'"
        v-model="rule.text"
        dir="auto"
        spellcheck="false"
        :placeholder="t('bulkRename.text')"
        :aria-label="t('bulkRename.text')"
      />
      <div class="bulk-rename-rule__fields">
        <label
          v-if="rule.type === 'remove'"
          class="bulk-rename-rule__field"
        >
          <span>{{ t('bulkRename.removeCount') }}</span>
          <Input
            v-model="rule.count"
            type="number"
            min="0"
          />
        </label>
        <label class="bulk-rename-rule__field">
          <span>{{ t('bulkRename.offset') }}</span>
          <Input
            v-model="rule.offset"
            type="number"
            min="0"
          />
        </label>
        <div class="bulk-rename-rule__field bulk-rename-rule__field--wide">
          <span :id="`${fieldId}-side`">{{ t('bulkRename.side') }}</span>
          <Select v-model="rule.side">
            <SelectTrigger :aria-labelledby="`${fieldId}-side`">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem
                v-for="side in SIDES"
                :key="side"
                :value="side"
              >
                {{ t(`bulkRename.sides.${side}`) }}
              </SelectItem>
            </SelectContent>
          </Select>
        </div>
      </div>
    </template>

    <div class="bulk-rename-rule__option">
      <span :id="`${fieldId}-target`">{{ t('bulkRename.applyTo') }}</span>
      <Select v-model="rule.target">
        <SelectTrigger :aria-labelledby="`${fieldId}-target`">
          <SelectValue />
        </SelectTrigger>
        <SelectContent>
          <SelectItem
            v-for="target in TARGETS"
            :key="target"
            :value="target"
          >
            {{ t(`bulkRename.targets.${target}`) }}
          </SelectItem>
        </SelectContent>
      </Select>
    </div>
  </section>
</template>

<style>
.bulk-rename-rule {
  display: flex;
  flex-direction: column;
  padding: 8px 12px 12px;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-md);
  background-color: hsl(var(--foreground) / 3%);
  gap: 8px;
}

.bulk-rename-rule__header {
  display: flex;
  min-height: 28px;
  align-items: center;
  gap: 2px;
}

.bulk-rename-rule__icon {
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
}

.bulk-rename-rule__title {
  overflow: hidden;
  flex: 1;
  margin: 0;
  font-size: 13px;
  font-weight: 500;
  margin-inline-start: 6px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.bulk-rename-rule__action.sigma-ui-button {
  width: 26px;
  height: 26px;
  flex-shrink: 0;
  color: hsl(var(--muted-foreground));
}

.bulk-rename-rule__find {
  position: relative;
  display: flex;
  align-items: center;
}

/* The input has the direction of its text, but the buttons stay on the side that the app reads towards. */
.bulk-rename-rule__find-input.sigma-ui-input {
  padding-right: 62px;
  padding-left: 0.75rem;
}

[dir="rtl"] .bulk-rename-rule__find-input.sigma-ui-input {
  padding-right: 0.75rem;
  padding-left: 62px;
}

.bulk-rename-rule__find-input[aria-invalid="true"] {
  border-color: hsl(var(--destructive));
}

.bulk-rename-rule__toggle {
  position: absolute;
  display: flex;
  width: 26px;
  height: 24px;
  align-items: center;
  justify-content: center;
  border-radius: var(--radius-xs);
  color: hsl(var(--muted-foreground));
  inset-inline-end: 4px;
}

.bulk-rename-rule__toggle:first-of-type {
  inset-inline-end: 32px;
}

.bulk-rename-rule__toggle:hover {
  background-color: hsl(var(--foreground) / 8%);
}

.bulk-rename-rule__toggle[aria-pressed="true"] {
  background-color: hsl(var(--primary));
  color: hsl(var(--primary-foreground));
}

.bulk-rename-rule__toggle:focus-visible,
.bulk-rename-rule__token:focus-visible {
  outline: 2px solid hsl(var(--ring) / 50%);
}

.bulk-rename-rule__error,
.bulk-rename-rule__hint {
  margin: 0;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  overflow-wrap: anywhere;
}

.bulk-rename-rule__error {
  color: hsl(var(--destructive));
}

.bulk-rename-rule__tokens {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.bulk-rename-rule__token {
  padding: 3px 8px;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius-sm);
  background-color: hsl(var(--foreground) / 5%);
  font-size: 12px;
}

.bulk-rename-rule__token:hover {
  background-color: hsl(var(--foreground) / 12%);
}

.bulk-rename-rule__fields {
  display: flex;
  align-items: flex-end;
  gap: 8px;
}

.bulk-rename-rule__field {
  display: flex;
  min-width: 0;
  flex: 1;
  flex-direction: column;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  gap: 4px;
}

.bulk-rename-rule__field--wide {
  flex: 1.6;
}

.bulk-rename-rule__field .sigma-ui-input {
  min-width: 0;
  color: hsl(var(--foreground));
  padding-inline: 8px;
}

.bulk-rename-rule__option {
  display: grid;
  align-items: center;
  color: hsl(var(--muted-foreground));
  font-size: 12px;
  gap: 8px;
  grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
}

.bulk-rename-rule .sigma-ui-select-trigger {
  min-width: 0;
  color: hsl(var(--foreground));
  font-size: 13px;
  font-weight: 400;
  text-align: start;
}
</style>
