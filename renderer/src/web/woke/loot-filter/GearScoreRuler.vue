<template>
  <!-- The Gear score ruler on the one ruler (LootRuler, Guy's pick A "Track
       and tags", 2026-11-30): Hidden, Small, Normal, Big and Beam as
       stretches by points, a gold handle on each join (the line, then where
       Normal, Big and Beam start), its points under it to click and type. A
       drag only moves the ruler; the setting changes once, on release. -->
  <div :class="$style.ruler" role="group" aria-label="Where each gear step starts" data-gear-ruler>
    <LootRuler ref="lr" :segs="segs" :joins="joins">
      <button v-for="h in handles" :key="h.key" type="button" role="slider" :class="[$style.handle, { [$style.drag]: drag?.key === h.key }]" :style="{ left: `${x(h.p)}%` }"
        :aria-label="`${h.name}: ${pointsText(h.p)}`" :aria-valuenow="Math.round(h.p)" :aria-valuemin="range.lo" :aria-valuemax="range.hi" :title="h.title" :data-gear-handle="h.key"
        @pointerdown="start(h.key, $event)" @pointermove="move" @pointerup="end" @pointercancel="cancel" @lostpointercapture="cancel"
        @keydown.left.prevent="emit('set', h.key, Math.round(h.p) - 1)" @keydown.right.prevent="emit('set', h.key, Math.round(h.p) + 1)" />
      <template #join="{ join }">
        <ClickNum :value="Math.round(handles[join.key ?? 0].p)" signed :step="1" :label="`${handles[join.key ?? 0].name} starts at this many points`" @set="n => emit('set', join.key ?? 0, n)" />
      </template>
    </LootRuler>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import LootRuler from './LootRuler.vue'
import type { RulerJoin } from './LootRuler.vue'
import type { RulerSeg } from './price-scale'
import ClickNum from './ClickNum.vue'
import { pointsText } from './weight-samples'

const props = defineProps<{
  // In points: the line, then where Normal, Big and Beam start (as they show).
  starts: readonly number[]
  names: readonly string[]
  colours: readonly string[]
  // Of the drops in the pile, the share each step gets (hover on its tag).
  shares?: readonly string[]
  titles?: readonly string[]
}>()
// key 0 is the line, 1..3 Normal, Big, Beam; p in points.
const emit = defineEmits<{ set: [key: number, p: number], preview: [key: number | null, p: number] }>()

// `from`: where the handle was when the drag began (starts follow the drag).
const drag = ref<{ key: number, p: number, from: number } | null>(null)
const lr = ref<{ barEl: HTMLElement | null } | null>(null)
// The parent passes the clamped spots while a handle is dragged (Normal held
// over the line and so on), so the ruler and its shares always agree.
const pts = computed(() => props.starts)
// The scale: room under the line and over Beam, held while dragging.
const held = ref<{ lo: number, hi: number } | null>(null)
const live = computed(() => {
  const ps = props.starts
  return { lo: Math.min(-40, Math.floor(Math.min(...ps) / 10) * 10 - 20), hi: Math.max(110, Math.ceil(Math.max(...ps) / 10) * 10 + 20) }
})
const range = computed(() => held.value ?? live.value)
const x = (p: number) => 100 * (Math.min(range.value.hi, Math.max(range.value.lo, p)) - range.value.lo) / (range.value.hi - range.value.lo)

const handles = computed(() => pts.value.map((p, key) => ({ key, p, name: key ? props.names[key + 1] : 'Line', title: props.titles?.[key] })))
const segs = computed<RulerSeg[]>(() => {
  const s = [range.value.lo, ...pts.value, range.value.hi]
  return [0, 1, 2, 3, 4].map(k => ({
    key: k,
    a: x(s[k]),
    b: x(s[k + 1]),
    name: props.names[k],
    off: k === 0,
    title: props.shares ? `${props.names[k]}: ${props.shares[k]} of map drops` : props.names[k],
    css: k ? { background: props.colours[k], color: '#111', borderColor: props.colours[k] } : { background: '#2a251e', color: '#9a8f80', borderColor: '#4a4036' }
  }))
})
const joins = computed<RulerJoin[]>(() => pts.value.map((p, key) => ({ x: x(p), text: pointsText(p), key })))

function at (e: PointerEvent): number {
  const b = lr.value?.barEl?.getBoundingClientRect()
  if (!b) return 0
  const f = Math.min(1, Math.max(0, (e.clientX - b.left) / b.width))
  return Math.round(range.value.lo + f * (range.value.hi - range.value.lo))
}
function start (key: number, e: PointerEvent) {
  (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
  held.value = { ...live.value }
  drag.value = { key, p: props.starts[key], from: props.starts[key] }
  emit('preview', key, props.starts[key])
}
function move (e: PointerEvent) {
  if (!drag.value) return
  drag.value = { ...drag.value, p: at(e) }
  emit('preview', drag.value.key, drag.value.p)
}
function cancel () {
  if (!drag.value) return
  drag.value = null
  held.value = null
  emit('preview', null, 0)
}
function end () {
  const d = drag.value
  drag.value = null
  held.value = null
  emit('preview', null, 0)
  if (d && Math.round(d.p) !== Math.round(d.from)) emit('set', d.key, d.p)
}
</script>

<style module>
.ruler { display: flex; flex-direction: column; padding: 0 10px 2px; font-size: var(--w-fs-xs); }
.handle {
  position: absolute; top: 2px; width: 10px; height: 14px; margin-left: -5px; padding: 0; z-index: 3;
  background: linear-gradient(#e8c27a, #9a6a2a); border: 1px solid #000; border-radius: 2px; cursor: ew-resize; touch-action: none;
}
.handle:hover, .handle:focus-visible, .drag { background: linear-gradient(#ffe0a0, #c08a3a); box-shadow: 0 0 0 1px var(--w-accent, #c8a565); outline: none; }
</style>
