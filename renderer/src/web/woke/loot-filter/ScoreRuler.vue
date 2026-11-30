<template>
  <!-- The score card's ruler: the one ruler (Guy's R1, 2026-11-30), Gear's
       steps by points as a label bar, each start under its join, and a
       needle at the score with its points over it. -->
  <div data-score-ruler>
    <LootRuler ref="rulerEl" :segs="segs" :joins="joins" :needles="[{ x: at, label: pointsText(pts) }]" :drag="drag" :min-name="11"
      :bar-attrs="{ title: drag ? 'Drag the needle to change the base rank' : undefined, 'data-score-bar': '', onPointerdown: down, onPointermove: move, onPointerup: up, onPointercancel: cancel }" />
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import { pointsText } from './weight-samples'
import { STEP_CSS, STEP_SHORT } from './score-steps'
import LootRuler from './LootRuler.vue'
import type { RulerJoin } from './LootRuler.vue'
import type { RulerSeg } from './price-scale'

const props = defineProps<{
  // The score, the line and where Normal, Big and Beam start, in points.
  pts: number
  line: number
  loud: readonly number[]
  step: number
  // The needle can be dragged (it emits the points it's over).
  drag?: boolean
}>()
const emit = defineEmits<{ (e: 'drag', pts: number): void, (e: 'drop', pts: number | null): void }>()

const live = computed(() => {
  const p = Number.isFinite(props.pts) ? props.pts : props.line - 30
  return { lo: Math.min(p, props.line) - 15, hi: Math.max(p, props.loud[2], props.line) + 12 }
})
// Kept while the needle is dragged, so the scale doesn't move under it.
const held = ref<{ lo: number, hi: number } | null>(null)
const range = computed(() => held.value ?? live.value)
const rulerEl = ref<{ barEl: HTMLElement | null } | null>(null)
function ptsAt (e: PointerEvent): number {
  const b = rulerEl.value!.barEl!.getBoundingClientRect()
  const f = Math.min(1, Math.max(0, (e.clientX - b.left) / b.width))
  return range.value.lo + f * (range.value.hi - range.value.lo)
}
function down (e: PointerEvent) {
  const bar = rulerEl.value?.barEl
  if (!props.drag || !bar) return
  held.value = { ...live.value }
  bar.setPointerCapture(e.pointerId)
  emit('drag', ptsAt(e))
}
function move (e: PointerEvent) { if (held.value) emit('drag', ptsAt(e)) }
function up (e: PointerEvent) {
  if (!held.value) return
  const p = ptsAt(e)
  held.value = null
  emit('drop', p)
}
function cancel () {
  if (!held.value) return
  held.value = null
  emit('drop', null)
}
const x = (p: number) => Math.max(0, Math.min(100, 100 * (p - range.value.lo) / (range.value.hi - range.value.lo)))
const at = computed(() => x(Number.isFinite(props.pts) ? props.pts : range.value.lo))
const zones = computed(() => {
  const l = props.line
  const starts = [range.value.lo, l, ...props.loud.map(v => Math.max(v, l)), range.value.hi]
  return [0, 1, 2, 3, 4].map(s => ({ step: s, start: starts[s], from: x(starts[s]), w: x(starts[s + 1]) - x(starts[s]) })).filter(z => z.w > 0)
})
// Gear's steps in their colours (step-css.ts), Hidden dark.
const segs = computed<RulerSeg[]>(() => zones.value.map(z => ({ key: z.step, a: z.from, b: z.from + z.w, name: STEP_SHORT[z.step], cur: z.step === props.step, css: { background: STEP_CSS[z.step], color: z.step ? '#111' : '#ddd' } })))
const joins = computed<RulerJoin[]>(() => zones.value.filter(z => z.step > 0).map(z => ({ x: z.from, text: pointsText(z.start), cur: z.step === props.step })))
</script>
