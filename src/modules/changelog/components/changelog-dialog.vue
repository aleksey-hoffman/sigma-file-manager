<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">
import { ref, computed, watch, nextTick } from 'vue';
import { useEventListener, useResizeObserver } from '@vueuse/core';
import { useI18n } from 'vue-i18n';
import {
  SparklesIcon,
  CalendarIcon,
  ChevronDownIcon,
  XIcon,
} from '@lucide/vue';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Switch } from '@/components/ui/switch';
import { Button } from '@/components/ui/button';
import { useUserSettingsStore } from '@/stores/storage/user-settings';
import ChangelogText, { type ChangelogBlock } from '@/modules/changelog/components/changelog-text.vue';
import { releasesEn, useChangelog } from '@/modules/changelog/composables/use-changelog';
import { useChangelogMedia } from '@/modules/changelog/composables/use-changelog-media';
import {
  getBundledMediaDirectories,
  getMediaDirectory,
  parseMediaLine,
} from '@/modules/changelog/utils/changelog-media';
import type { Release } from '@/modules/changelog/utils/parse-changelog';
import { escapeHtml, sanitizeHtml } from '@/utils/safe-html';

const { t } = useI18n();
const userSettingsStore = useUserSettingsStore();
const { releases, appVersion, isOpen, markAsSeen } = useChangelog();

const selectedVersion = ref<string>(releases.value[0]?.version || '');
const isMobileNavOpen = ref(false);
const contentElementRef = ref<HTMLElement | null>(null);
const releaseElementRef = ref<HTMLElement | null>(null);
const bundledMediaDirectories = getBundledMediaDirectories(releasesEn);
let pinnedAnchorElement: HTMLElement | null = null;

const selectedRelease = computed<Release | undefined>(() => {
  return releases.value.find(release => release.version === selectedVersion.value);
});

const showOnUpdate = computed({
  get: () => userSettingsStore.userSettings.changelog.showOnUpdate,
  set: async (value: boolean) => {
    await userSettingsStore.set('changelog.showOnUpdate', value);
  },
});

watch(isOpen, (newValue) => {
  if (newValue) {
    const currentVersionRelease = releases.value.find(release => release.version === appVersion.value);
    selectedVersion.value = currentVersionRelease?.version || releases.value[0]?.version || '';
    isMobileNavOpen.value = false;
    markAsSeen();
  }
});

watch(releases, () => {
  const currentVersionRelease = releases.value.find(release => release.version === appVersion.value);
  selectedVersion.value = currentVersionRelease?.version || releases.value[0]?.version || '';
});

const { hasUnavailableMedia, loadMissingMedia, resolveMedia } = useChangelogMedia({
  isOpen,
  release: selectedRelease,
  appVersion,
  isBundled: mediaPath => import.meta.env.DEV || bundledMediaDirectories.has(getMediaDirectory(mediaPath)),
});

function selectVersion(version: string) {
  if (isSelected(version)) {
    loadMissingMedia();
  }

  selectedVersion.value = version;
  isMobileNavOpen.value = false;
}

function pinClickedAnchor(event: MouseEvent) {
  const link = (event.target as HTMLElement).closest('a[href^="#"]');

  if (link) {
    pinnedAnchorElement = document.getElementById(link.getAttribute('href')!.slice(1));
  }
}

function unpinAnchor() {
  pinnedAnchorElement = null;
}

useEventListener(contentElementRef, ['wheel', 'pointerdown', 'keydown'], unpinAnchor, { passive: true });
useResizeObserver(releaseElementRef, () => pinnedAnchorElement?.scrollIntoView());

async function scrollContentToTop() {
  await nextTick();

  const viewportElement = contentElementRef.value?.querySelector<HTMLElement>('.sigma-ui-scroll-area__viewport');

  if (viewportElement) {
    viewportElement.scrollTop = 0;
  }
}

watch(selectedVersion, () => {
  unpinAnchor();
  scrollContentToTop();
});

function isSelected(version: string) {
  return selectedVersion.value === version;
}

function isCurrentVersion(version: string) {
  return appVersion.value === version;
}

function toggleMobileNav() {
  isMobileNavOpen.value = !isMobileNavOpen.value;
}

function closeMobileNav() {
  isMobileNavOpen.value = false;
}

function renderInlineFormatting(text: string): string {
  let result = text;
  result = result.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
  result = result.replace(/`([^`]*)`/g, (matchedCode) => {
    const code = matchedCode.slice(1, -1);
    return `<code class="changelog-dialog__inline-code" dir="auto">${escapeHtml(code)}</code>`;
  });
  // Heading ids drop combining marks, so links need the same treatment to match in languages such as Hindi and Turkish.
  result = result.replace(/\[([^\]]+)\]\(#([^)]+)\)/g, (_match, label, anchor) => {
    return `<a class="changelog-dialog__content-link" href="#${createAnchorId(anchor)}">${label}</a>`;
  });
  // Right-to-left text would otherwise show "7-Zip" as "Zip-7" and "@name" as "name@".
  result = result.replace(/(?<![\w#-])(?:@|\d+-)[A-Za-z][\w-]*/g, '<bdi>$&</bdi>');
  return result;
}

function createAnchorId(text: string): string {
  return text
    .toLowerCase()
    .trim()
    .replace(/\s/g, '-')
    .replace(/[^\p{L}\p{N}-]/gu, '');
}

function getListIndent(line: string): number {
  const match = line.match(/^(\s*)- /);
  return match ? match[1].length : -1;
}

function renderMarkdown(text: string): ChangelogBlock[] {
  const blocks: ChangelogBlock[] = [];
  const lines = text.split('\n');
  let result: string[] = [];
  let lastListLevel = -1;

  function endList() {
    for (let level = lastListLevel; level >= 0; level--) {
      result.push('</li></ul>');
    }

    lastListLevel = -1;
  }

  function closeToLevel(targetLevel: number) {
    while (lastListLevel > targetLevel) {
      result.push('</li></ul>');
      lastListLevel--;
    }

    if (lastListLevel >= 0 && targetLevel >= 0) {
      result.push('</li>');
    }

    lastListLevel = targetLevel;
  }

  function endHtmlBlock() {
    endList();

    if (result.length > 0) {
      blocks.push({
        type: 'html',
        html: sanitizeHtml(result.join(''), { ADD_ATTR: ['class', 'href', 'id'] }),
      });
      result = [];
    }
  }

  for (const line of lines) {
    const trimmedLine = line.trim();
    const media = parseMediaLine(line);

    if (media) {
      endHtmlBlock();
      blocks.push({
        type: 'media',
        media,
      });
    }
    else if (trimmedLine.startsWith('#### ')) {
      endList();
      const headingText = trimmedLine.slice(5);
      result.push(`<h4 id="${createAnchorId(headingText)}" class="changelog-dialog__feature-subheading">${renderInlineFormatting(headingText)}</h4>`);
    }
    else {
      const listIndent = getListIndent(line);

      if (listIndent >= 0) {
        const listLevel = Math.floor(listIndent / 2);
        const listContent = trimmedLine.slice(2);

        if (lastListLevel < 0) {
          result.push('<ul class="changelog-dialog__feature-list">');
        }
        else if (listLevel < lastListLevel) {
          closeToLevel(listLevel);
        }
        else if (listLevel === lastListLevel) {
          result.push('</li>');
        }
        else {
          for (let level = lastListLevel; level < listLevel; level++) {
            result.push('<ul class="changelog-dialog__feature-list changelog-dialog__feature-list--nested">');
          }
        }

        result.push(`<li>${renderInlineFormatting(listContent)}`);
        lastListLevel = listLevel;
      }
      else if (trimmedLine && lastListLevel >= 0 && /^\s/.test(line)) {
        result.push(`<br>${renderInlineFormatting(trimmedLine)}`);
      }
      else if (trimmedLine) {
        endList();
        result.push(`<p>${renderInlineFormatting(trimmedLine)}</p>`);
      }
    }
  }

  endHtmlBlock();

  return blocks;
}
</script>

<template>
  <Dialog v-model:open="isOpen">
    <DialogContent class="changelog-dialog">
      <DialogHeader class="changelog-dialog__header">
        <DialogTitle class="changelog-dialog__title">
          <SparklesIcon
            :size="20"
            class="changelog-dialog__title-icon"
          />
          {{ t('changelog.title') }}
        </DialogTitle>
      </DialogHeader>

      <div class="changelog-dialog__mobile-bar">
        <Button
          variant="outline"
          class="changelog-dialog__mobile-version-btn"
          @click="toggleMobileNav"
        >
          <span>{{ selectedRelease?.version || t('changelog.selectVersion') }}</span>
          <ChevronDownIcon
            :size="16"
            class="changelog-dialog__mobile-version-icon"
            :class="{ 'changelog-dialog__mobile-version-icon--open': isMobileNavOpen }"
          />
        </Button>

        <div class="changelog-dialog__mobile-toggle">
          <label
            for="changelog-show-on-update-mobile"
            class="changelog-dialog__mobile-toggle-label"
          >
            {{ t('changelog.showOnUpdate') }}
          </label>
          <Switch
            id="changelog-show-on-update-mobile"
            :model-value="showOnUpdate"
            @update:model-value="showOnUpdate = $event"
          />
        </div>
      </div>

      <div class="changelog-dialog__body">
        <aside
          class="changelog-dialog__sidebar"
          :class="{ 'changelog-dialog__sidebar--open': isMobileNavOpen }"
        >
          <div class="changelog-dialog__sidebar-header">
            <span class="changelog-dialog__sidebar-header-title">{{ t('changelog.selectVersion') }}</span>
            <Button
              variant="ghost"
              size="icon"
              class="changelog-dialog__sidebar-close"
              @click="closeMobileNav"
            >
              <XIcon :size="18" />
            </Button>
          </div>

          <div class="changelog-dialog__sidebar-toggle">
            <label
              for="changelog-show-on-update"
              class="changelog-dialog__sidebar-toggle-label"
            >
              {{ t('changelog.showOnUpdate') }}
            </label>
            <Switch
              id="changelog-show-on-update"
              :model-value="showOnUpdate"
              @update:model-value="showOnUpdate = $event"
            />
          </div>

          <ScrollArea class="changelog-dialog__sidebar-scroll">
            <nav class="changelog-dialog__nav">
              <button
                v-for="release in releases"
                :key="release.version"
                type="button"
                class="changelog-dialog__nav-item"
                :class="{
                  'changelog-dialog__nav-item--selected': isSelected(release.version),
                  'changelog-dialog__nav-item--current': isCurrentVersion(release.version),
                }"
                @click="selectVersion(release.version)"
              >
                <div>
                  <div class="changelog-dialog__nav-item-version">
                    <bdi>{{ release.version }}</bdi>
                  </div>
                  <div class="changelog-dialog__nav-item-date">
                    {{ release.date }}
                  </div>
                </div>
                <div
                  v-if="isCurrentVersion(release.version)"
                  class="changelog-dialog__nav-item-badge"
                >
                  {{ t('changelog.current') }}
                </div>
              </button>
            </nav>
          </ScrollArea>
        </aside>

        <div
          v-if="isMobileNavOpen"
          class="changelog-dialog__overlay"
          @click="closeMobileNav"
        />

        <main
          ref="contentElementRef"
          class="changelog-dialog__content"
        >
          <ScrollArea class="changelog-dialog__content-scroll">
            <div
              v-if="selectedRelease"
              ref="releaseElementRef"
              :key="selectedRelease.version"
              class="changelog-dialog__release"
              @click="pinClickedAnchor"
            >
              <header class="changelog-dialog__release-header">
                <span class="changelog-dialog__release-label">{{ t('extensions.tabs.changelog') }}</span>
                <div class="changelog-dialog__release-title-row">
                  <h2 class="changelog-dialog__release-title">
                    <bdi>{{ selectedRelease.version }}</bdi>
                  </h2>
                  <span class="changelog-dialog__release-date">
                    <CalendarIcon :size="14" />
                    {{ selectedRelease.date }}
                  </span>
                </div>
              </header>

              <p
                class="changelog-dialog__release-summary"
                v-html="sanitizeHtml(renderInlineFormatting(selectedRelease.summary))"
              />

              <p
                v-if="hasUnavailableMedia"
                class="changelog-dialog__media-unavailable"
              >
                {{ t('changelog.mediaUnavailable') }}
              </p>

              <ChangelogText
                v-if="selectedRelease.contents"
                class="changelog-dialog__release-contents"
                :blocks="renderMarkdown(selectedRelease.contents)"
                :resolve-media="resolveMedia"
              />

              <div class="changelog-dialog__features">
                <article
                  v-for="(feature, featureIndex) in selectedRelease.features"
                  :key="featureIndex"
                  class="changelog-dialog__feature"
                >
                  <h3
                    :id="createAnchorId(feature.title)"
                    class="changelog-dialog__feature-title"
                  >
                    {{ feature.title }}
                  </h3>
                  <ChangelogText
                    class="changelog-dialog__feature-description"
                    :blocks="renderMarkdown(feature.description)"
                    :resolve-media="resolveMedia"
                  />
                </article>
              </div>
            </div>
          </ScrollArea>
        </main>
      </div>
    </DialogContent>
  </Dialog>
</template>

<style>
.changelog-dialog.sigma-ui-dialog-content {
  display: flex;
  overflow: hidden;
  width: 80vw;
  max-width: 1200px;
  height: 80vh;
  max-height: 800px;
  flex-direction: column;
  padding: 0;
  gap: 0;
}

.changelog-dialog__header {
  flex-shrink: 0;
  padding: 1.25rem 1.5rem;
  border-bottom: 1px solid hsl(var(--border));
}

.changelog-dialog__title {
  display: flex;
  align-items: center;
  font-size: 1.125rem;
  font-weight: 600;
  gap: 0.5rem;
}

.changelog-dialog__title-icon {
  color: hsl(var(--primary));
}

.changelog-dialog__mobile-bar {
  display: none;
}

.changelog-dialog__body {
  position: relative;
  display: flex;
  min-height: 0;
  flex: 1;
}

.changelog-dialog__sidebar {
  display: flex;
  width: 240px;
  min-width: 240px;
  flex-direction: column;
  background-color: hsl(var(--muted) / 30%);
  border-inline-end: 1px solid hsl(var(--border));
}

.changelog-dialog__sidebar-header {
  display: none;
}

.changelog-dialog__sidebar-toggle {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: space-between;
  padding: 0.75rem 1rem;
  border-bottom: 1px solid hsl(var(--border));
  gap: 0.5rem;
}

.changelog-dialog__sidebar-toggle-label {
  color: hsl(var(--muted-foreground));
  font-size: 0.75rem;
}

.changelog-dialog__sidebar-scroll {
  min-height: 0;
  flex: 1;
}

.changelog-dialog__nav {
  display: flex;
  flex-direction: column;
  padding: 0.75rem;
  gap: 0.25rem;
}

.changelog-dialog__nav-item {
  display: flex;
  justify-content: space-between;
  padding: 0.75rem 1rem;
  border: 1px solid transparent;
  border-radius: var(--radius);
  background: transparent;
  cursor: pointer;
  gap: 0.25rem;
  text-align: start;
  transition:
    background-color var(--motion-quick) var(--motion-ease),
    border-color var(--motion-quick) var(--motion-ease);
}

.changelog-dialog__nav-item:hover {
  background-color: hsl(var(--muted));
}

.changelog-dialog__nav-item--selected {
  border-color: hsl(var(--primary) / 50%);
  background-color: hsl(var(--primary) / 10%);
}

.changelog-dialog__nav-item--selected:hover {
  background-color: hsl(var(--primary) / 15%);
}

.changelog-dialog__nav-item-badge {
  align-self: flex-start;
  padding: 0.125rem 0.375rem;
  border-radius: var(--radius-sm);
  margin-bottom: 0.25rem;
  background-color: hsl(var(--primary));
  color: hsl(var(--primary-foreground));
  font-size: 0.625rem;
  font-weight: 600;
  text-transform: uppercase;
}

.changelog-dialog__nav-item-version {
  color: hsl(var(--foreground));
  font-family: monospace;
  font-size: 0.85rem;
  font-weight: 500;
}

.changelog-dialog__nav-item-date {
  color: hsl(var(--muted-foreground));
  font-size: 0.75rem;
}

.changelog-dialog__overlay {
  display: none;
}

.changelog-dialog__content {
  display: flex;
  min-width: 0;
  min-height: 0;
  flex: 1;
  flex-direction: column;
}

.changelog-dialog__content-scroll {
  min-height: 0;
  flex: 1;
}

.changelog-dialog__release {
  padding: 1.5rem 2rem 2rem;
}

.changelog-dialog__release-header {
  display: flex;
  flex-direction: column;
  margin-bottom: 1rem;
  gap: 0.25rem;
}

.changelog-dialog__release-label {
  color: hsl(var(--muted-foreground));
  font-size: 0.75rem;
  font-weight: 500;
  letter-spacing: 0.05em;
  text-transform: uppercase;
}

.changelog-dialog__release-title-row {
  display: flex;
  align-items: baseline;
  gap: 1rem;
}

.changelog-dialog__release-title {
  margin-bottom: 0;
  color: hsl(var(--foreground));
  font-size: 1.5rem;
  font-weight: 700;
}

.changelog-dialog__release-date {
  display: flex;
  align-items: center;
  color: hsl(var(--muted-foreground));
  font-size: 0.875rem;
  gap: 0.375rem;
}

.changelog-dialog__release-summary {
  padding: 1rem;
  border-radius: var(--radius);
  margin-bottom: 2rem;
  background-color: hsl(var(--muted) / 50%);
  color: hsl(var(--muted-foreground));
  font-size: 0.9375rem;
  line-height: 1.6;
}

.changelog-dialog__release-summary strong {
  color: hsl(var(--foreground));
  font-weight: 500;
}

.changelog-dialog__media-unavailable {
  margin: -1rem 0 1rem;
  color: hsl(var(--muted-foreground));
  font-size: 0.8125rem;
}

.changelog-dialog__release-contents {
  padding: 1rem 1.25rem;
  border: 1px solid hsl(var(--border));
  border-radius: var(--radius);
  margin-bottom: 2rem;
  background-color: hsl(var(--muted) / 20%);
  color: hsl(var(--muted-foreground));
  font-size: 0.9375rem;
  line-height: 1.6;
}

.changelog-dialog__release-contents .changelog-dialog__feature-list {
  margin: 0;
}

.changelog-dialog__features {
  display: flex;
  flex-direction: column;
  gap: 2rem;
}

.changelog-dialog__feature {
  padding-bottom: 2rem;
  border-bottom: 1px solid hsl(var(--border));
}

.changelog-dialog__feature:last-child {
  padding-bottom: 0;
  border-bottom: none;
}

.changelog-dialog__feature-title {
  margin-bottom: 0.5rem;
  color: hsl(var(--foreground));
  font-size: 1.125rem;
  font-weight: 600;
}

.changelog-dialog__feature-description {
  margin-bottom: 1rem;
  color: hsl(var(--muted-foreground));
  font-size: 0.9375rem;
  line-height: 1.6;
}

.changelog-dialog__feature-description p {
  margin: 0 0 0.5rem;
}

.changelog-dialog__feature-description > :last-child > p:last-child {
  margin-bottom: 0;
}

.changelog-dialog__feature-subheading {
  margin: 1rem 0 0.5rem;
  color: hsl(var(--foreground));
  font-size: 0.875rem;
  font-weight: 600;
}

.changelog-dialog__feature-list {
  margin: 0.5rem 0;
  list-style-type: disc;
  padding-inline-start: 32px;
}

.changelog-dialog__feature-list--nested {
  margin: 0.25rem 0;
  list-style-type: circle;
  margin-inline-start: 1rem;
}

.changelog-dialog__feature-list li {
  margin-bottom: 0.25rem;
}

.changelog-dialog__content-link {
  color: hsl(var(--primary));
  text-decoration: none;
}

.changelog-dialog__content-link:hover {
  text-decoration: underline;
}

.changelog-dialog__inline-code {
  padding: 0.125rem 0.375rem;
  border-radius: var(--radius-sm);
  background-color: hsl(var(--muted));
  font-family: ui-monospace, monospace;
  font-size: 0.875em;
}

@media (width <= 768px) {
  .changelog-dialog.sigma-ui-dialog-content {
    width: 95vw;
    height: 90vh;
    max-height: none;
  }

  .changelog-dialog__header {
    padding: 1rem;
  }

  .changelog-dialog__mobile-bar {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    justify-content: space-between;
    padding: 0.75rem 1rem;
    border-bottom: 1px solid hsl(var(--border));
    background-color: hsl(var(--muted) / 30%);
    gap: 0.75rem;
  }

  .changelog-dialog__mobile-version-btn {
    flex-shrink: 0;
    gap: 0.5rem;
  }

  .changelog-dialog__mobile-version-icon {
    transition: transform var(--motion-standard) var(--motion-ease);
  }

  .changelog-dialog__mobile-version-icon--open {
    transform: rotate(180deg);
  }

  .changelog-dialog__mobile-toggle {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .changelog-dialog__mobile-toggle-label {
    color: hsl(var(--muted-foreground));
    font-size: 0.75rem;
    white-space: nowrap;
  }

  .changelog-dialog__sidebar {
    position: absolute;
    z-index: 10;
    top: 0;
    left: 0;
    width: 280px;
    height: 100%;
    border-right: 1px solid hsl(var(--border));
    background-color: hsl(var(--background));
    box-shadow: var(--shadow-lg);
    opacity: 0;
    transform: translateX(-100%);
    transition:
      transform var(--motion-standard) var(--motion-ease),
      opacity var(--motion-standard) var(--motion-ease);
  }

  .changelog-dialog__sidebar--open {
    opacity: 1;
    transform: translateX(0);
  }

  .changelog-dialog__sidebar-header {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    justify-content: space-between;
    padding: 0.75rem 1rem;
    border-bottom: 1px solid hsl(var(--border));
  }

  .changelog-dialog__sidebar-header-title {
    color: hsl(var(--foreground));
    font-size: 0.875rem;
    font-weight: 500;
  }

  .changelog-dialog__sidebar-close {
    width: 32px;
    height: 32px;
  }

  .changelog-dialog__sidebar-toggle {
    display: none;
  }

  .changelog-dialog__overlay {
    position: absolute;
    z-index: 5;
    display: block;
    backdrop-filter: blur(2px);
    background-color: hsl(var(--background) / 50%);
    inset: 0;
  }

  .changelog-dialog__release {
    padding: 1rem;
  }

  .changelog-dialog__release-title {
    font-size: 1.25rem;
  }

  .changelog-dialog__release-summary {
    padding: 0.75rem;
    margin-bottom: 1.5rem;
    font-size: 0.875rem;
  }

  .changelog-dialog__feature-title {
    font-size: 1rem;
  }

  .changelog-dialog__feature-description {
    font-size: 0.875rem;
  }
}
</style>
