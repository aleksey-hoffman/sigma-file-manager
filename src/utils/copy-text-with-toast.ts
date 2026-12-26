// SPDX-License-Identifier: GPL-3.0-or-later
// License: GNU GPLv3 or later. See the license file in the project root for more information.
// Copyright © 2021 - present Aleksey Hoffman. All rights reserved.

import { markRaw } from 'vue';
import { CopyCheckIcon } from '@lucide/vue';
import { toast, ToastStatic } from '@/components/ui/toaster';

export async function copyTextWithToast(
  text: string,
  title: string,
  description: string = text,
): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
  }
  catch (error) {
    console.error('Failed to copy text:', error);
    return false;
  }

  toast.custom(markRaw(ToastStatic), {
    componentProps: {
      data: {
        icon: CopyCheckIcon,
        title,
        description,
      },
    },
    duration: 2000,
  });

  return true;
}
