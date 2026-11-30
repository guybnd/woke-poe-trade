<template>
  <!-- The one ruler (Guy's R1, 2026-11-30): the steps as a label bar, each in
       its section's real label look and as wide as its price range, its name
       inside; the prices under the joins. Needles (Alt+F, the row editor)
       mark items over it, a dashed mark keeps the spot at 100% price bias,
       and handles (All loot, page, section) go in the slot. -->
  <div :class="$style.ruler">
    <div v-if="needles.length" :class="$style.tags" aria-hidden="true">
      <span v-for="(n, i) in needles" :key="i" :class="[$style.tag, { [$style.dim]: n.dim }, $style[edge(n.x)]]" :style="{ left: `${n.x}%` }" :data-ruler-needle-tag="n.dim ? 'dim' : 'main'">{{ n.label }}</span>
    </div>
    <div ref="barEl" :class="[$style.bar, { [$style.drag]: drag }]" v-bind="barAttrs">
      <span v-for="s in segs" :key="s.key" :class="[$style.seg, { [$style.off]: s.off, [$style.cur]: s.cur }]"
        :style="{ left: `${s.a}%`, width: `${Math.max(0, s.b - s.a)}%`, ...s.css }" :title="s.title" :data-ruler-step="s.key">{{ s.b - s.a >= minName ? s.name : '' }}</span>
      <i v-if="ghost != null" :class="$style.ghost" :style="{ left: `${ghost}%` }" aria-hidden="true" data-ruler-ghost />
      <i v-for="(n, i) in needles" :key="i" :class="[$style.needle, { [$style.dim]: n.dim, [$style.grab]: drag && !n.dim }]" :style="{ left: `${n.x}%` }" aria-hidden="true" :data-ruler-needle="n.dim ? 'dim' : 'main'" />
      <slot />
    </div>
    <div v-if="joins.length" :class="$style.joins">
      <span v-for="(j, i) in joins" :key="i" :class="[$style.join, { [$style.struck]: j.struck, [$style.cur]: j.cur }, $style[edge(j.x)]]" :style="{ left: `${j.x}%` }" :title="j.title">
        {{ j.text }}<small v-if="j.sub">{{ j.sub }}</small>
      </span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import type { RulerSeg } from './price-scale'

export interface RulerNeedle { x: number, label: string, dim?: boolean }
export interface RulerJoin { x: number, text: string, sub?: string, struck?: boolean, cur?: boolean, title?: string }

withDefaults(defineProps<{
  segs: RulerSeg[]
  joins?: RulerJoin[]
  needles?: RulerNeedle[]
  // The dashed spot an item would sit at with no price bias.
  ghost?: number | null
  drag?: boolean
  // Narrower than this (in %), a step's name doesn't fit and is left out.
  minName?: number
  barAttrs?: Record<string, unknown>
}>(), { joins: () => [], needles: () => [], ghost: null, drag: false, minName: 9, barAttrs: () => ({}) })

const barEl = ref<HTMLElement | null>(null)
defineExpose({ barEl })
// A tag near an edge hangs inward, so it never runs off the bar.
const edge = (x: number) => x < 12 ? 'left' : x > 88 ? 'right' : 'mid'
</script>

<style module>
.ruler { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.tags, .joins { position: relative; height: 16px; font-size: var(--w-fs-xs); font-variant-numeric: tabular-nums; }
.tag, .join { position: absolute; transform: translateX(-50%); white-space: nowrap; transition: left .12s; }
.tag { bottom: 0; color: var(--w-fg); }
.join { top: 0; color: var(--w-dim); display: inline-flex; gap: 4px; align-items: baseline; }
.join small { color: var(--w-faint); }
.tag.left, .join.left { transform: translateX(-2px); }
.tag.right, .join.right { transform: translateX(calc(-100% + 2px)); }
.bar { position: relative; height: 24px; }
.seg {
  position: absolute; top: 0; bottom: 0; display: flex; align-items: center; justify-content: center;
  border: 1px solid transparent; box-sizing: border-box; overflow: hidden; white-space: nowrap;
  font-family: var(--w-head); font-size: var(--w-fs-sm); letter-spacing: .02em;
  /* Drawn in its step's look: the panel's dark lip smears dark text on a light fill. */
  text-shadow: none;
}
.seg.off { opacity: .3; background-image: repeating-linear-gradient(135deg, transparent 0 4px, rgba(0, 0, 0, .45) 4px 6px); }
.seg.cur { box-shadow: 0 0 0 1px var(--w-fg); z-index: 1; }
.needle { position: absolute; top: -4px; bottom: -4px; width: 2px; margin-left: -1px; background: var(--w-fg); box-shadow: 0 0 0 1px rgba(0, 0, 0, .6); transition: left .12s; pointer-events: none; z-index: 2; }
.needle.dim { background: none; width: 0; margin-left: 0; border-left: 2px solid rgba(255, 255, 255, .45); box-shadow: none; }
.tag.dim { color: var(--w-dim); }
.grab { width: 4px; margin-left: -2px; }
.ghost { position: absolute; top: -2px; bottom: -2px; width: 0; border-left: 2px dashed rgba(255, 255, 255, .5); pointer-events: none; z-index: 2; }
.drag { cursor: ew-resize; touch-action: none; user-select: none; }
.struck { text-decoration: line-through; color: var(--w-faint); }
.join.cur { color: var(--w-fg); }
</style>
