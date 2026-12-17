// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { motion, motionEase } from '@/utils/motion';
import { ref, type Ref } from 'vue';

export interface CardRect {
  top: number;
  left: number;
  width: number;
  height: number;
}

export interface ExtensionAnimationState {
  isAnimating: Ref<boolean>;
  isClosing: Ref<boolean>;
  isMorphClose: Ref<boolean>;
  sourceRect: Ref<CardRect | null>;
  sourceElement: Ref<HTMLElement | null>;
  captureSourceRect: (element: HTMLElement) => void;
  hideSourceElement: () => void;
  showSourceElement: () => void;
  animateOpen: (
    sharedCard: HTMLElement,
    contentElements: HTMLElement[],
    overlay: HTMLElement,
  ) => Promise<void>;
  animateClose: (
    sharedCard: HTMLElement,
    contentElements: HTMLElement[],
    overlay: HTMLElement,
  ) => Promise<void>;
}

function animateElement(
  element: HTMLElement,
  keyframes: Keyframe[] | PropertyIndexedKeyframes,
  options: KeyframeAnimationOptions,
) {
  return element.animate(keyframes, {
    easing: motionEase,
    fill: 'both',
    ...options,
  });
}

const SOURCE_VISIBILITY_KEY = 'data-extension-animation-source';

export function useExtensionAnimation(): ExtensionAnimationState {
  const isAnimating = ref(false);
  const isClosing = ref(false);
  const isMorphClose = ref(false);
  const sourceRect = ref<CardRect | null>(null);
  const sourceElement = ref<HTMLElement | null>(null);

  function captureSourceRect(element: HTMLElement): void {
    sourceElement.value = element;
    const rect = element.getBoundingClientRect();
    sourceRect.value = {
      top: rect.top,
      left: rect.left,
      width: rect.width,
      height: rect.height,
    };
  }

  function hideSourceElement(): void {
    const el = sourceElement.value;

    if (el && el.isConnected) {
      el.setAttribute(SOURCE_VISIBILITY_KEY, el.style.visibility || '');
      el.style.visibility = 'hidden';
    }
  }

  function showSourceElement(): void {
    const el = sourceElement.value;

    if (el && el.isConnected) {
      const saved = el.getAttribute(SOURCE_VISIBILITY_KEY);
      el.style.visibility = saved !== null ? saved : '';
      el.removeAttribute(SOURCE_VISIBILITY_KEY);
    }

    sourceElement.value = null;
    sourceRect.value = null;
  }

  async function animateOpen(
    sharedCard: HTMLElement,
    contentElements: HTMLElement[],
    overlay: HTMLElement,
  ): Promise<void> {
    const duration = motion.value.layout;
    if (isAnimating.value || !duration) return;

    isAnimating.value = true;

    animateElement(overlay, { opacity: [0, 1] }, { duration });

    for (const element of contentElements) {
      animateElement(
        element,
        {
          opacity: [0, 1],
          transform: ['translateY(4px)', 'translateY(0)'],
        },
        {
          duration: motion.value.standard,
          delay: duration - motion.value.standard,
        },
      );
    }

    if (sourceRect.value) {
      const sourceRectValue = sourceRect.value;
      const targetRect = sharedCard.getBoundingClientRect();

      const scaleX = sourceRectValue.width / targetRect.width;
      const scaleY = sourceRectValue.height / targetRect.height;

      const sourceCenter = {
        x: sourceRectValue.left + sourceRectValue.width / 2,
        y: sourceRectValue.top + sourceRectValue.height / 2,
      };
      const targetCenter = {
        x: targetRect.left + targetRect.width / 2,
        y: targetRect.top + targetRect.height / 2,
      };

      const translateX = sourceCenter.x - targetCenter.x;
      const translateY = sourceCenter.y - targetCenter.y;

      const scaleUp = `${scaleX}, ${scaleY}`;
      await animateElement(
        sharedCard,
        {
          transform: [
            `translate(${translateX}px, ${translateY}px) scale(${scaleUp})`,
            'translate(0, 0) scale(1, 1)',
          ],
          opacity: [1, 1],
        },
        { duration },
      ).finished;
    }
    else {
      await animateElement(
        sharedCard,
        {
          opacity: [0, 1],
          transform: ['scale(0.98)', 'scale(1)'],
        },
        { duration: motion.value.standard },
      ).finished;
    }

    isAnimating.value = false;
  }

  async function animateClose(
    sharedCard: HTMLElement,
    contentElements: HTMLElement[],
    overlay: HTMLElement,
  ): Promise<void> {
    const duration = motion.value.layout;
    if (isAnimating.value || !duration) return;

    isAnimating.value = true;
    isClosing.value = true;

    if (sourceRect.value) {
      isMorphClose.value = true;
    }

    animateElement(overlay, { opacity: [1, 0] }, { duration });

    for (const element of contentElements) {
      animateElement(
        element,
        {
          opacity: [1, 0],
          transform: ['translateY(0)', 'translateY(4px)'],
        },
        { duration: motion.value.quick },
      );
    }

    if (sourceRect.value) {
      const sourceRectValue = sourceRect.value;
      const currentRect = sharedCard.getBoundingClientRect();

      const scaleX = sourceRectValue.width / currentRect.width;
      const scaleY = sourceRectValue.height / currentRect.height;

      const currentCenter = {
        x: currentRect.left + currentRect.width / 2,
        y: currentRect.top + currentRect.height / 2,
      };
      const targetCenter = {
        x: sourceRectValue.left + sourceRectValue.width / 2,
        y: sourceRectValue.top + sourceRectValue.height / 2,
      };

      const translateX = targetCenter.x - currentCenter.x;
      const translateY = targetCenter.y - currentCenter.y;

      const scaleDown = `${scaleX}, ${scaleY}`;
      const sharedCardContent = sharedCard.querySelector<HTMLElement>('[data-animate="shared-card-content"]');

      if (sharedCardContent) {
        animateElement(
          sharedCardContent,
          {
            opacity: [1, 0],
          },
          { duration },
        );
      }

      const transformAnimation = animateElement(
        sharedCard,
        {
          transform: [
            'translate(0, 0) scale(1, 1)',
            `translate(${translateX}px, ${translateY}px) scale(${scaleDown})`,
          ],
        },
        { duration },
      );
      await transformAnimation.finished;
      sharedCard.style.opacity = '0';
    }
    else {
      await animateElement(
        sharedCard,
        {
          opacity: [1, 0],
          transform: ['scale(1)', 'scale(0.98)'],
        },
        { duration: motion.value.standard },
      ).finished;
    }

    isAnimating.value = false;
    isClosing.value = false;
    isMorphClose.value = false;
  }

  return {
    isAnimating,
    isClosing,
    isMorphClose,
    sourceRect,
    sourceElement,
    captureSourceRect,
    hideSourceElement,
    showSourceElement,
    animateOpen,
    animateClose,
  };
}
