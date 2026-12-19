<template>
  <!-- woke: where a cluster notable sits (Guy's pick A, WOKEPOET-367): a ring of the
       jewel's places, its entry grey at the bottom and the notable's lit. -->
  <span v-if="spot" class="w-cspot" :class="spot.side ?? ''" data-cluster-spot
    :data-side="spot.side ?? undefined" :title="hover" :aria-label="spot.side ? `${spot.side}, ${spot.points} points` : `${spot.points} points`"><svg class="w-cspot-ring" width="16" height="16"
      viewBox="0 0 16 16" aria-hidden="true" data-cluster-ring :data-lit="lit"><circle v-for="d in dots" :key="d.i"
        :cx="d.x" :cy="d.y" :r="d.r" :class="d.cls" /></svg>{{ spot.points }} pts</span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { ClusterSpot } from './spots'

const props = defineProps<{ spot?: ClusterSpot | null }>()

// The notable's real place on the ring. A spot without one (made from only a
// side) puts front next to the entry and back opposite it.
const slots = computed(() => props.spot?.slots ?? 12)
const lit = computed(() => {
  const s = props.spot
  if (!s) return 0
  if (s.index != null) return s.index
  const n = slots.value
  return s.side === 'back' ? n / 2 : s.side === 'middle' ? n / 4 : 2
})

const dots = computed(() => Array.from({ length: slots.value }, (_, i) => {
  // Index 0 at the bottom, going round clockwise.
  const a = Math.PI / 2 + i * 2 * Math.PI / slots.value
  const entry = i === 0
  const on = !entry && i === lit.value
  return {
    i,
    x: (8 + 6 * Math.cos(a)).toFixed(2),
    y: (8 + 6 * Math.sin(a)).toFixed(2),
    r: entry ? 1.6 : on ? 1.9 : 1,
    cls: entry ? 'entry' : on ? 'lit' : 'off'
  }
}))

const SIDE = {
  front: 'Front: the nearest notable. ',
  middle: 'Middle: between the nearest and the farthest notable. ',
  back: 'Back: the farthest notable. '
}
const hover = computed(() => {
  const s = props.spot!
  return `${s.side ? SIDE[s.side] : ''}${s.points} passives to reach it in PoB, entry included. Grey dot: the entry.`
})
</script>

<style>
.w-cspot {
  flex: none; align-self: center;
  display: inline-flex; align-items: center; gap: 3px;
  margin-left: 6px; padding: 0 5px 0 3px;
  border: 1px solid var(--w-line);
  font-size: calc(11px * var(--w-text-scale, 1));
  line-height: 1.5;
  color: var(--w-dim);
  white-space: nowrap;
  font-family: var(--w-font-ui, inherit);
  text-transform: none;
}
.w-cspot-ring { flex: none; display: block; }
.w-cspot-ring .entry { fill: var(--w-dim); }
.w-cspot-ring .lit { fill: var(--w-fg); }
.w-cspot.front .w-cspot-ring .lit, .w-cspot.back .w-cspot-ring .lit { fill: currentColor; }
.w-cspot-ring .off { fill: var(--w-line-strong); }
.w-cspot.front { color: var(--w-up, #8fbf6a); border-color: color-mix(in srgb, var(--w-up, #8fbf6a) 40%, transparent); }
.w-cspot.middle { color: var(--w-fg); }
.w-cspot.back { color: #e0a060; border-color: rgba(224, 160, 96, .4); }
</style>
