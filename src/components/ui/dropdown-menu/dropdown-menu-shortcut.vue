<!-- SPDX-License-Identifier: GPL-3.0-or-later
License: GNU GPLv3 or later. See the license file in the project root for more information.
Copyright © 2021 - present Aleksey Hoffman. All rights reserved.
-->

<script setup lang="ts">

</script>

<template>
  <span
    class="sigma-ui-dropdown-menu-shortcut"
    :class="$attrs.class"
  >
    <slot />
  </span>
</template>

<style>
.sigma-ui-dropdown-menu-shortcut {
  color: hsl(var(--muted-foreground));
  font-size: 0.75rem;
  letter-spacing: 0.1em;
  line-height: 1rem;
  margin-inline-start: auto;
}
</style>
