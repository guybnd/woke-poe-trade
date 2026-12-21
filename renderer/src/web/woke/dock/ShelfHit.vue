<template>
  <!-- Takes the mouse only over the shelf's buttons, so the strip itself never
       catches a click meant for the game (moving, attacking). -->
  <span ref="el" :class="$style.hit"><slot /></span>
</template>

<script setup lang="ts">
import { shallowRef } from 'vue'
import { useHoverZone } from '../shared/hover'

const el = shallowRef<HTMLElement | null>(null)
useHoverZone(el, { enabled: () => el.value != null, activate: () => true })
</script>

<style module>
.hit { display: inline-flex; align-items: center; gap: 4px; flex: none; }
</style>
