<template>
  <!-- What each part of a label says (Guy 2026-11-29, idea 9): one chip per
       part, its colour first, always shown under the card's label. -->
  <span :class="$style.row" data-label-parts>
    <span v-for="p in parts" :key="p.key" :class="$style.part" :title="p.tip ?? p.text" :data-label-part="p.key">
      <i v-if="p.glyph" :class="$style.glyph" :style="{ color: p.colour }" aria-hidden="true">{{ p.glyph }}</i>
      <i v-else :class="[$style.sw, $style[`sw_${p.key}`]]" :style="{ '--c': p.colour ?? 'transparent' }" aria-hidden="true" />
      {{ p.text }}
    </span>
  </span>
</template>

<script setup lang="ts">
export interface LabelPart {
  // ground, edge, text, icon or size: picks the swatch's shape.
  key: string
  text: string
  // A CSS colour for the swatch, or the map icon's colour.
  colour?: string
  // The map icon's glyph, in place of a swatch.
  glyph?: string
  tip?: string
}
defineProps<{ parts: readonly LabelPart[] }>()
</script>

<style module>
.row { display: flex; flex-wrap: wrap; gap: 4px 6px; font-size: var(--w-fs-xs); color: var(--w-dim); }
.part { display: inline-flex; align-items: center; gap: 4px; padding: 0 6px; border: 1px solid var(--w-border); border-radius: var(--w-r-sm); background: rgb(0 0 0 / 25%); white-space: nowrap; }
.sw { width: 10px; height: 10px; border-radius: 2px; display: inline-block; background: var(--c); }
.sw_edge { background: transparent; border: 2px solid var(--c); }
.sw_text { background: transparent; border-radius: 0; width: auto; height: auto; }
.sw_text::before { content: 'A'; color: var(--c); font-style: normal; font-weight: 700; }
.glyph { font-style: normal; }
</style>
