<template>
  <!-- What each part of a label says (Guy 2026-11-29, idea 9): one chip per
       part, its colour first. A pop-up, shown only while the card's header
       (the label and its answer) is hovered or keyboard-focused: put it in an
       element with data-parts-hover (Guy 2026-11-30: never always shown). -->
  <span :class="$style.row" role="tooltip" data-label-parts>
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
.row { display: none; position: absolute; left: 0; top: calc(100% + 4px); z-index: 5; flex-wrap: wrap; gap: 4px 6px; width: max-content; max-width: 22rem; padding: 6px 8px; background: #15120e; border: 1px solid var(--w-border); border-radius: var(--w-r-sm); box-shadow: 0 4px 12px rgb(0 0 0 / 60%); font-size: var(--w-fs-xs); color: var(--w-dim); }
:global([data-parts-hover]):hover > .row, :global([data-parts-hover]):focus-visible > .row { display: flex; }
.part { display: inline-flex; align-items: center; gap: 4px; padding: 0 6px; border: 1px solid var(--w-border); border-radius: var(--w-r-sm); background: rgb(0 0 0 / 25%); white-space: nowrap; }
.sw { width: 10px; height: 10px; border-radius: 2px; display: inline-block; background: var(--c); }
.sw_edge { background: transparent; border: 2px solid var(--c); }
.sw_text { background: transparent; border-radius: 0; width: auto; height: auto; }
.sw_text::before { content: 'A'; color: var(--c); font-style: normal; font-weight: 700; }
.glyph { font-style: normal; }
</style>
