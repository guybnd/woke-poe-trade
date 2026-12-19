<template>
  <!-- A footer cue: a mouse glyph or key caps, then a word (tr-hints, ts-live).
       The sentence it stands for is its hover. -->
  <span :class="$style.cue" :title="title" :data-cue="act || 'key'">
    <!-- Our own constant markup (mouse-glyph.ts), never data. -->
    <span v-if="act" :class="$style.glyph" aria-hidden="true" v-html="MOUSE_GLYPHS[act]" />
    <WKbd v-else-if="keys" :keys="keys" />
    <span><slot /></span>
  </span>
</template>

<script setup lang="ts">
import { WKbd } from '../ui'
import { MOUSE_GLYPHS } from '../ui/mouse-glyph'
import type { MouseAct } from '../ui/mouse-glyph'

defineProps<{ act?: MouseAct, keys?: string | null, title?: string }>()
</script>

<style module>
.cue { display: inline-flex; align-items: center; gap: 4px; white-space: nowrap; color: var(--w-dim); font-size: var(--w-fs-xs); }
.glyph { display: inline-flex; color: var(--w-dim); }
</style>
