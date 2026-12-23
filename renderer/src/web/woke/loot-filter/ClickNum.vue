<template>
  <!-- A number to click and type over (Guy 2026-11-30: the app's dotted
       underline, not a box): Enter or leaving saves, Esc puts it back. Once
       clicked into, the wheel steps it and saves on its own; over a number
       not clicked into, the wheel scrolls the page. -->
  <span :class="[$style.wrap, { [$style.plus]: signed && value > 0 }]"><input ref="el" :value="shown()" :placeholder="mixed ? 'mixed' : undefined" type="number" :min="signed ? undefined : min" :step="step" :aria-label="label" :title="title" :class="[$style.num, { [$style.left]: signed }]" :style="{ width: `${mixed ? 5.5 : Math.max(2, String(value).length) + 0.8}ch` }" v-bind="$attrs"
    @input="typed" @wheel="wheel" @keydown.enter.prevent="el?.blur()" @keydown.esc.prevent.stop="cancel" @blur="commit">{{ unit }}</span>
</template>

<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref } from 'vue'
import { scrollPast, wheelNext, wheelNotches, wheelSaver } from './click-num-wheel'

defineOptions({ inheritAttrs: false })
const props = withDefaults(defineProps<{
  value: number
  label: string
  unit?: string
  min?: number
  step?: number | 'any'
  title?: string
  // Points: any number, zero and negatives too.
  signed?: boolean
  // An emptied box sends clear (ordered rows: back to the step before).
  clearable?: boolean
  // Stands for several numbers that differ: empty until typed in.
  mixed?: boolean
  // Typing the number it already shows sends it too (it also sets others).
  always?: boolean
}>(), { unit: '', min: 0.01, step: 'any', title: undefined, signed: false, clearable: false, mixed: false, always: false })
const emit = defineEmits<{ set: [n: number], clear: [] }>()
const el = ref<HTMLInputElement | null>(null)
let cancelled = false
const shown = () => props.mixed ? '' : String(props.value)
// Wheel steps save once the wheel rests (a burst is one change), without Enter.
const saver = wheelSaver(n => {
  if (n !== props.value && Number.isFinite(n) && (props.signed || n > 0)) emit('set', n)
  // A box left before the save gets no blur to tidy it: show what was kept
  // (the page may round or refuse the number).
  nextTick(() => { const box = el.value; if (box && !saver.pending && document.activeElement !== box) box.value = shown() }).catch(() => {})
})
onBeforeUnmount(() => saver.flush())
const notch = wheelNotches()
function wheel (e: WheelEvent) {
  const box = el.value
  if (!box) return
  e.preventDefault()
  // Only a clicked-into number takes the wheel (#1565): over one you haven't
  // clicked into, the page scrolls as usual (the browser would step it).
  if (document.activeElement !== box) { scrollPast(box, e.deltaY, e.deltaMode); return }
  // One step a notch: a touchpad's small deltas add up to one.
  const dir = notch(e.deltaY, e.deltaMode, e.timeStamp)
  if (!dir) return
  const next = wheelNext(Number(box.value.trim() || props.value), dir, { step: props.step, min: props.min, signed: props.signed })
  if (next == null) return
  box.value = String(next)
  saver.schedule(next)
}
function typed () {
  // Typing takes over from the wheel: it saves on Enter or leaving.
  saver.cancel()
  if (el.value) el.value.dataset.touched = '1'
}
function cancel () {
  saver.cancel()
  cancelled = true
  if (el.value) { el.value.value = shown(); el.value.blur() }
}
function commit () {
  const box = el.value
  if (!box) return
  // A wheel step still waiting saves now, as what the box shows.
  saver.cancel()
  const typed = box.value.trim()
  const n = Number(typed)
  const keep = cancelled
  cancelled = false
  box.value = shown()
  const again = (props.mixed || props.always) && !!box.dataset.touched
  if (!keep && props.clearable && typed === '' && box.dataset.touched) { delete box.dataset.touched; emit('clear'); return }
  delete box.dataset.touched
  // Only what was typed over: a click away leaves it as it was.
  if (!keep && typed && (again || typed !== String(props.value)) && Number.isFinite(n) && (props.signed || n > 0)) emit('set', n)
}
</script>

<style module>
.plus::before { content: '+'; }
/* Points: the sign hugs the number. */
.num.left { text-align: left; }
.wrap { display: inline-flex; align-items: baseline; white-space: nowrap; font-variant-numeric: tabular-nums; }
.num {
  background: none; border: 0; padding: 0; margin: 0; color: inherit; font: inherit; text-align: right; cursor: text;
  text-decoration: underline dotted; text-underline-offset: 3px; -moz-appearance: textfield; appearance: textfield;
}
.num::-webkit-inner-spin-button, .num::-webkit-outer-spin-button { -webkit-appearance: none; margin: 0; }
.num:hover { color: var(--w-gold-hi, #e6c98a); }
.num:focus { outline: 1px solid var(--w-line); outline-offset: 1px; text-decoration: none; background: #000; color: var(--w-fg); }
</style>
