<template>
  <!-- The steps as one price ruler (Guy's pick B): a log bar coloured by step,
       a handle where each step starts, its name in its look over it. Hover a
       name for the pencil; click it for that step's look and switch. -->
  <div :class="$style.ruler" role="group" :aria-label="gold ? 'Gold pile size where each step starts' : `${pfx}Where each step starts`" :data-currency-ruler="gold ? undefined : ''" :data-gold-ruler="gold ? '' : undefined">
    <!-- The label bar (Guy's R1, 2026-11-30): each step in its real label
         look, as wide as its price range, its name inside (click for its look
         and sound); the handles at the joins, the prices under them. -->
    <div ref="bar" :class="$style.bar">
      <!-- Every step in exactly one tile, left to right, no gaps (Guy
           2026-11-30): Faint, the steps Strictness squeezes out side by side
           in the zone under the line, then the steps that show. -->
      <template v-for="t in tiled.tiles" :key="`${t.ghost ? 'g' : 's'}${t.step}`">
        <span v-if="!t.ghost" :ref="el => segEl(t.step, el)" :class="[$style.seg, { [$style.segOff]: isOff(t.step as CStep), [$style.zone]: t.step === 0, [$style.cur]: open === t.step }]" :style="{ left: `${t.a}%`, width: `${t.b - t.a}%`, ...segCss(t.step as CStep) }" :data-ruler-tile="t.step">
          <!-- The step's on/off (Guy's D1, 2026-11-30): an eye, crossed when off. -->
          <button v-if="hasEye(t.step)" type="button" :class="[$style.eye, { [$style.eyeOff]: isOff(t.step as CStep) }]" role="switch" :aria-checked="!isOff(t.step as CStep)"
            :aria-label="`${pfx}Show ${CSTEP_NAMES[t.step]}`" :title="isOff(t.step as CStep) ? `${CSTEP_NAMES[t.step]}: off · click to turn on` : `${CSTEP_NAMES[t.step]}: on · click to turn off`" :data-currency-step-dot="page || pageName ? undefined : t.step" @click="eyeClick(t.step as CStep)"><i :class="isOff(t.step as CStep) ? 'fas fa-eye-slash' : 'fas fa-eye'" aria-hidden="true" /></button>
          <button type="button" :class="$style.nameBtn" :title="title(t.step as CStep)" :aria-label="t.step === 0 ? `${pfx}Faint settings` : `${pfx}${CSTEP_NAMES[t.step]} look and sound`" :aria-expanded="open === t.step" aria-haspopup="dialog"
            :data-currency-step="page || pageName ? undefined : t.step" @click="open = open === t.step ? null : t.step as CStep">
            <span :class="$style.nm" data-ruler-name>{{ nameOf(t.step, t.short) }}</span><i class="fas fa-pen" :class="$style.pen" aria-hidden="true" />
          </button>
        </span>
        <!-- A step Strictness squeezes out (its line above its price): greyed
             and struck in the zone under the line; a click turns it on here. -->
        <span v-else :class="$style.ghost" :style="{ left: `${t.a}%`, width: `${t.b - t.a}%`, ...segCss(t.step as CStep) }" :title="ghostTitle(t.step)" :data-currency-step-squeezed="t.step" :data-ruler-tile="t.step">
          <!-- The same on/off dot as every step (Guy 2026-11-30: reuse it). -->
          <button v-if="toggles" type="button" :class="[$style.eye, $style.eyeOff]" role="switch" :aria-checked="false" :aria-label="`${pfx}Show ${CSTEP_NAMES[t.step]}`"
            :title="`${ghostTitle(t.step)} · click to turn on`" @click="ghostClick(t.step as CStep)"><i class="fas fa-eye-slash" aria-hidden="true" /></button>
          <span :class="$style.ghostName" data-ruler-name>{{ nameOf(t.step, t.short) }}</span>
        </span>
      </template>
      <!-- One handle per join: the line, then each step that shows. -->
      <button v-for="j in tiled.joins" :key="j.handle" type="button" role="slider" :class="[$style.handle, { [$style.drag]: drag?.i === j.handle }]" :style="{ left: `${drag?.i === j.handle ? tiled.x(drag.v) : j.x}%` }"
        :aria-label="`${pfx}${CSTEP_NAMES[j.step]} starts at`" :aria-valuenow="vals[j.handle]" :aria-valuetext="chaosText(vals[j.handle])" :title="`${CSTEP_NAMES[j.step]} from ${chaosText(vals[j.handle])}: drag, or arrow keys`" :data-ruler-handle="j.handle"
        @pointerdown="startDrag(j.handle, $event)" @pointermove="moveDrag" @pointerup="endDrag" @pointercancel="drag = null"
        @keydown.right.prevent="bump(j.handle, 1)" @keydown.up.prevent="bump(j.handle, 1)" @keydown.left.prevent="bump(j.handle, -1)" @keydown.down.prevent="bump(j.handle, -1)" />
    </div>
    <!-- One price box per join, centred under it. -->
    <div :class="$style.vals">
      <label v-for="j in tiled.joins" :key="j.handle" :class="$style.val" :style="{ left: `${drag?.i === j.handle ? tiled.x(drag.v) : j.x}%` }" :data-ruler-price="j.handle">
        <ClickNum :value="round(vals[j.handle])" :min="gold ? 1 : 0.01" :step="gold ? 1 : 'any'" :unit="gold ? '' : 'c'" :label="`${pfx}${CSTEP_NAMES[j.step]} from this many ${unit}`" @set="n => emit('set', j.handle, n)" />
      </label>
    </div>
    <!-- A step's settings: a popover under its name (Guy's pick A, 2026-11-30). -->
    <StepPopover v-if="open != null && anchor" :s="open" :anchor="anchor" :c="c" :cat="cat" :pfx="pfx" :price="open ? vals[open - 1] : undefined" :built-in="open && builtIn ? builtIn[open - 1] : undefined" :built-in-name="builtInName ?? 'Built-in'"
      :unit="gold ? 'gold' : 'c'" :on="!isOff(open)" :can-toggle="!!toggles && open >= 1 && open <= 4" :bias="bias" :own-cat="ownCat" :own-cat-name="pageName" :sample-text="samples[open] ?? catArt(cat)" :others="others ?? []"
      :faint-look="look(0)" :faint-active="faintActive ?? faintOn" :gold="gold"
      @close="closePop" @toggle="eyeClick(open!)" @price="n => emit('set', open! - 1, n)" @look="p => emit('look', open!, p)" @bias="n => emit('bias', n)" @faint="p => emit('faint', p)" @cat-icon="p => emit('catIcon', p)" />
  </div>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, onBeforeUnmount, onMounted, ref } from 'vue'
import { tilesOf } from './price-scale'
import ClickNum from './ClickNum.vue'
import type { ComponentPublicInstance } from 'vue'
import { ALL_CATEGORIES, CSTEP_NAMES, catMult, currencyFullLook, catColour, defaultCurrency, kindOf, stepStarts, stepStartsRaw } from './currency-weights'
import type { CStep } from './currency-weights'
import type { CurrencySettings } from './currency-settings'
import type { Colour, StylePatch } from './edits'
import { cssColour } from './label-style'
import { DEFAULT_BG, DEFAULT_TEXT } from './edits'

const props = defineProps<{
  // Your settings and the same after Strictness (the prices the ruler shows).
  c: CurrencySettings
  eff: CurrencySettings
  cat: string
  faintLook: StylePatch
  faintOn: boolean
  // The steps turned off here (this page's, or this section's).
  off: readonly number[]
  samples: Record<number, string>
  // The Gold ruler: pile sizes instead of chaos (CurrencySettings.gold).
  gold?: boolean
  // The main ruler: its own prices even when the sample section has its own ruler.
  main?: boolean
  // A dot by Small to Big that turns the step on or off here (Guy's H1).
  toggles?: boolean
  // A category's own bar (Currency, Uniques...): its own ruler, else All
  // loot's; its name goes in front of every control's name.
  page?: string
  pageName?: string
  // The Strictness level's name, for the hover on a step it puts off.
  levelName?: string
  // The step popover: what each start price is without your change here,
  // and what that is called ("Built-in", "All loot's").
  builtIn?: number[]
  builtInName?: string
  // A section's ruler: its price bias, and the popover edits its icon colours.
  bias?: number
  ownCat?: boolean
  // Other sections, for the popover's samples.
  others?: string[]
  // Faint shows at the Strictness now.
  faintActive?: boolean
}>()
// Prices come back as shown (after Strictness); the tab turns them into yours.
// `strictness`: back to Strictness's line for this ruler (a step you turned on, off again).
// The popover's: `look` a step's loudness (null: back to built-in), `bias`
// the section's, `faint` Faint's switch, `catIcon` the section's icon colours.
const emit = defineEmits<{
  set: [step: number, chaos: number]
  toggle: [step: number]
  strictness: []
  look: [step: CStep, p: StylePatch | null]
  bias: [n: number]
  faint: [p: Partial<CurrencySettings['faint']>]
  catIcon: [p: { shape?: string, color?: string }]
}>()
const StepPopover = defineAsyncComponent(() => import('./StepPopover.vue'))
// The open popover's step, and the step's segment it hangs under.
const open = ref<CStep | null>(null)
const segEls = new Map<number, HTMLElement>()
function segEl (s: number, el: Element | ComponentPublicInstance | null) {
  if (el instanceof HTMLElement) segEls.set(s, el)
  else segEls.delete(s)
}
const anchor = computed(() => open.value == null ? null : segEls.get(open.value) ?? null)
// Closing gives focus back to the step's name.
function closePop () {
  const el = anchor.value
  open.value = null
  ;(el?.querySelector('[aria-haspopup="dialog"]') as HTMLElement | null)?.focus()
}
const catArt = (id: string) => ALL_CATEGORIES.find(x => x.id === id)?.art ?? id
// The eye on the ruler and the popover's switch: one toggle.
function eyeClick (s: CStep) {
  if (onByYou(s)) emit('strictness')
  else emit('toggle', s)
}

const isOff = (s: CStep) => s === 0 ? !props.faintOn : props.off.includes(s)
// Faint's name is a real label like the other steps (Guy 2026-11-30: not an
// icon, a label crossed out when off): its colour, solid, at Small's size,
// on a thin edge so it reads as a label.
const look = (s: CStep): StylePatch => {
  if (s !== 0) return currencyFullLook(s, props.cat, props.c)
  const t = props.faintLook.text
  return { ...props.faintLook, fontSize: currencyFullLook(1, props.cat, props.c).fontSize, text: t && [t[0], t[1], t[2], 255], border: t && [t[0], t[1], t[2], 140] }
}
const title = (s: CStep) => s === 0
  ? `Faint: piles under the line, small and see-through${isOff(0) ? ' (off)' : ''}`
  : `${CSTEP_NAMES[s]}${props.samples[s] ? `, e.g. ${props.samples[s]}` : ''}${isOff(s) ? ' (off)' : ''}`

const drag = ref<{ i: number, v: number, id: number } | null>(null)
// The picked section's real prices: its own Strictness on top (Guy 2026-11-28).
const unit = props.gold ? 'gold' : 'chaos'
const shown = computed(() => props.gold
  ? props.eff.gold
  : props.page
    ? stepStarts({ ...props.eff, rulers: props.eff.rulers?.[props.page] ? { [props.page]: props.eff.rulers[props.page] } : {} }, props.page)
    : stepStarts(props.main ? { ...props.eff, rulers: {} } : props.eff, props.cat))
// The same at each step's own price, not held at the line (stepStartsRaw).
const raw = computed(() => props.gold
  ? props.eff.gold
  : props.page
    ? stepStartsRaw({ ...props.eff, rulers: props.eff.rulers?.[props.page] ? { [props.page]: props.eff.rulers[props.page] } : {} }, props.page)
    : stepStartsRaw(props.main ? { ...props.eff, rulers: {} } : props.eff, props.cat))
// The line Strictness alone gives this ruler (the default line, scaled).
const strictLine = computed(() => {
  if (props.gold) return shown.value[0]
  // A section on its page's ruler: that ruler's line is the line it has.
  if (!props.page && !props.main && !props.c.rulers?.[props.cat] && props.c.rulers?.[kindOf(props.cat)]) return shown.value[0]
  const k = props.c.line > 0 ? props.eff.line / props.c.line : 1
  return defaultCurrency().line * k * (props.page ? 1 : catMult(props.c, props.cat))
})
// Small's own price: the line before Strictness.
const smallAt = computed(() => strictLine.value / (props.c.line > 0 ? props.eff.line / props.c.line : 1))
const nominal = (s: CStep) => s === 1 ? Math.min(smallAt.value, raw.value[0]) : raw.value[s - 1]
// On by you: its own price is under Strictness's line, and this ruler's line
// was lowered to show it.
// Only a step Strictness alone would squeeze out (it ends under its line).
const onByYou = (s: CStep) => !props.gold && shown.value[0] < strictLine.value - 1e-9 && raw.value[s] <= strictLine.value + 1e-9 && shown.value[s] > shown.value[s - 1] + 1e-9
// Turning a squeezed step on lowers this ruler's line to its price (Guy's
// pick, 2026-11-30). Kept in one place so another meaning can swap in.
function turnOn (s: CStep) {
  emit('set', 0, nominal(s))
}
const bar = ref<HTMLElement | null>(null)
const pfx = props.pageName ? `${props.pageName}: ` : ''
const vals = computed(() => shown.value.map((v, i) => drag.value?.i === i ? drag.value.v : v))

// Log scale, wide enough for the line and Tink with room either side; it
// stays put while a handle drags (from the prices as they are, not the drag).
const lo = computed(() => Math.min(props.gold ? 1 : 0.1, shown.value[0] / 2, props.gold ? Infinity : nominal(1) / 2))
// The right end moves in steps of ×4 only, so dropping Tink further right
// doesn't rescale the ruler under it (it would look like a snap back).
const hi = computed(() => {
  const base = props.gold ? 1e5 : 150
  const need = shown.value[4] * 1.6
  return need <= base ? base : base * 4 ** Math.ceil(Math.log(need / base) / Math.log(4))
})
// The bar's width, for each tile's least width (its name and eye).
const width = ref(544)
let ro: ResizeObserver | null = null
onMounted(() => {
  if (!bar.value || typeof ResizeObserver === 'undefined') return
  ro = new ResizeObserver(() => { if (bar.value?.clientWidth) width.value = bar.value.clientWidth })
  ro.observe(bar.value)
  if (bar.value.clientWidth) width.value = bar.value.clientWidth
})
onBeforeUnmount(() => ro?.disconnect())
const hasEye = (s: number) => !!props.toggles && s >= 1 && s <= 4
const nameOf = (s: number, short: boolean) => {
  const n = s === 0 ? 'Faint' : CSTEP_NAMES[s]
  return short ? n[0] : n
}
// A name's width in the bar's font (a canvas measures it), the eye and padding on top.
let ctx: CanvasRenderingContext2D | null = null
function textPx (t: string): number {
  if (!ctx && typeof document !== 'undefined') ctx = document.createElement('canvas').getContext('2d')
  if (ctx && bar.value) {
    const cs = getComputedStyle(bar.value)
    ctx.font = `${cs.fontSize} ${cs.fontFamily}`
    return ctx.measureText(t.toUpperCase()).width * 1.05
  }
  return t.length * 8
}
const tiled = computed(() => tilesOf(shown.value, {
  width: width.value,
  lo: lo.value,
  hi: hi.value,
  // Each step's own price: a squeezed one keeps the width it would have had.
  own: props.gold ? undefined : [1, 2, 3, 4, 5].map(k => nominal(k as CStep)),
  // A step that shows also has room for its price under it.
  minPx: (s, ghost, short) => Math.max(textPx(nameOf(s, short)) + ((ghost ? props.toggles : hasEye(s)) ? 20 : 0) + (ghost ? 8 : 22), !ghost && s >= 1 && s <= 4 ? Math.max(40, textPx(`${round(shown.value[s - 1])}c`) + 14) : 0)
}))
const ghostTitle = (s: number) => !props.gold && nominal(s as CStep) < shown.value[0] - 1e-9
  ? `${CSTEP_NAMES[s]}: off at ${props.levelName ?? 'this Strictness'}`
  : `${CSTEP_NAMES[s]}: starts at the same price as the next step`
function ghostClick (s: CStep) {
  if (isOff(s)) emit('toggle', s)
  else if (!props.gold && nominal(s) < shown.value[0] - 1e-9) turnOn(s)
}

// Each step drawn in its label look: text, edge and ground.
function segCss (s: CStep): Record<string, string> {
  const l = look(s)
  return { color: cssColour(l.text ?? DEFAULT_TEXT), background: cssColour(s === 0 ? [...catColour(props.cat, props.c).rgb, 40] as Colour : l.background ?? DEFAULT_BG), borderColor: l.border ? cssColour(l.border) : 'transparent' }
}

// Two significant figures under 10c, whole chaos above.
function round (v: number): number {
  if (props.gold) return Math.max(1, Math.round(v))
  if (v >= 10) return Math.round(v)
  return Number(v.toPrecision(2))
}
// Between the nearest prices strictly under and over it: a squeezed step
// (same price, no handle of its own) moves along with it (the tab keeps the
// steps in order).
function clampAt (i: number, v: number): number {
  const cur = shown.value[i]
  const lo = [...shown.value.slice(0, i)].reverse().find(x => x < cur - 1e-9) ?? (props.gold ? 1 : 0.01)
  const hi = shown.value.slice(i + 1).find(x => x > cur + 1e-9) ?? (props.gold ? 1e7 : 1e6)
  return Math.min(hi, Math.max(lo, v))
}
function valueAt (clientX: number): number {
  const r = bar.value!.getBoundingClientRect()
  const p = Math.min(1, Math.max(0, (clientX - r.left) / r.width))
  return round(tiled.value.v(p * 100))
}
// The scale stays put while you drag; the price applies when you let go.
function startDrag (i: number, e: PointerEvent) {
  ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
  drag.value = { i, v: shown.value[i], id: e.pointerId }
}
function moveDrag (e: PointerEvent) {
  if (!drag.value || e.pointerId !== drag.value.id) return
  drag.value = { ...drag.value, v: clampAt(drag.value.i, valueAt(e.clientX)) }
}
function endDrag () {
  const d = drag.value
  drag.value = null
  if (d && d.v !== shown.value[d.i]) emit('set', d.i, d.v)
}
function bump (i: number, dir: 1 | -1) {
  const v = shown.value[i]
  const d = props.gold ? 1 : 0.01
  emit('set', i, clampAt(i, round(dir > 0 ? Math.max(v * 1.1, v + d) : Math.min(v / 1.1, v - d))))
}

const chaosText = (v: number) => {
  const c = props.gold ? '' : 'c'
  return v >= 1000 ? `${Number((v / 1000).toPrecision(2))}k${c}` : `${round(v)}${c}`
}
</script>

<style module>
.ruler { display: flex; flex-direction: column; padding: 2px 10px 4px; min-width: 34rem; }
.nameBtn { display: inline-flex; align-items: center; gap: 3px; background: none; border: 0; padding: 0 3px; overflow: hidden; color: inherit; font: inherit; cursor: pointer; min-width: 0; height: 100%; flex: 1; justify-content: center; }
.pen { font-size: var(--w-fs-xs); opacity: 0; transition: opacity .12s; }
.nameBtn:hover .pen, .nameBtn:focus-visible .pen, .cur .pen { opacity: 1; }
.eye { display: inline-flex; align-items: center; justify-content: center; width: 16px; height: 16px; padding: 0; margin-left: 3px; border: 0; background: none; color: currentColor; font-size: var(--w-fs-xs); cursor: pointer; flex: none; }
.eye:hover, .eye:focus-visible { box-shadow: 0 0 0 2px var(--w-accent, #c8a565); outline: none; }
.eyeOff { opacity: .8; }
.bar { position: relative; height: 24px; margin-top: 2px; font-family: var(--w-head); font-size: var(--w-fs-sm); }
.seg {
  position: absolute; top: 0; bottom: 0; display: flex; align-items: center; overflow: hidden; white-space: nowrap;
  border: 1px solid transparent; box-sizing: border-box; font-family: var(--w-head); font-size: var(--w-fs-sm); text-shadow: none;
}
.segOff { opacity: .35; text-decoration: line-through; }
/* Off steps, Faint's zone and the steps squeezed into it: hatched (as before
   #1203), over the step's own colour (an inline background). */
.segOff::after, .zone::after, .ghost::after {
  content: ''; position: absolute; inset: 0; pointer-events: none;
  background-image: repeating-linear-gradient(135deg, transparent 0 4px, rgba(0, 0, 0, .45) 4px 6px);
}
.cur { box-shadow: 0 0 0 1px var(--w-fg); z-index: 1; }
.ghost {
  position: absolute; top: 3px; bottom: 3px; z-index: 1; display: flex; align-items: center; justify-content: center; overflow: hidden; white-space: nowrap;
  border: 1px dashed currentColor; box-sizing: border-box; padding: 0; font-family: var(--w-head); font-size: var(--w-fs-xs);
  opacity: .7; filter: saturate(.7) brightness(.8);
}
.ghost:hover { opacity: .9; filter: none; }
.ghostName { text-decoration: line-through; flex: 1; text-align: center; white-space: nowrap; }
.nm { white-space: nowrap; }
.handle {
  position: absolute; top: -4px; width: 8px; height: 32px; margin-left: -4px; padding: 0; z-index: 2;
  background: #e8dcc0; border: 1px solid #000; border-radius: 2px; cursor: ew-resize; touch-action: none;
}
.handle:hover, .handle:focus-visible, .drag { background: #fff; box-shadow: 0 0 0 2px var(--w-accent, #c8a565); }
.vals { position: relative; height: 22px; }
.val { position: absolute; transform: translateX(-50%); display: inline-flex; align-items: center; gap: 1px; font-size: var(--w-fs-xs); color: var(--w-dim); white-space: nowrap; }
</style>
