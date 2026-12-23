<template>
  <!-- A step price ruler on the one ruler (LootRuler, Guy's pick A "Track
       and tags", 2026-11-30): each step a stretch at its price width, its tag
       (eye, name) over it, a gold handle on each join, its price under it to
       click and type. A tag opens the step's settings. -->
  <div ref="root" :class="$style.ruler" role="group" :aria-label="gold ? 'Gold pile size where each step starts' : `${pfx}Where each step starts`" :data-currency-ruler="gold ? undefined : ''" :data-gold-ruler="gold ? '' : undefined">
    <LootRuler ref="lr" :segs="segs" :joins="joins" @eye="onEye" @tag="onTag">
      <!-- One handle per join that shows: the line, then each step. -->
      <template v-for="j in tiled.joins" :key="j.handle">
        <button v-if="j.handle === 0 || !isOff(j.step as CStep)" type="button" role="slider" :class="[$style.handle, { [$style.drag]: drag?.i === j.handle }]" :style="{ left: `${drag?.i === j.handle ? tiled.x(drag.v) : j.x}%` }"
          :aria-label="`${pfx}${CSTEP_NAMES[j.step]} starts at`" :aria-valuenow="vals[j.handle]" :aria-valuetext="chaosText(vals[j.handle])" :title="`${CSTEP_NAMES[j.step]} from ${chaosText(vals[j.handle])}`" :data-ruler-handle="j.handle"
          @pointerdown="startDrag(j.handle, $event)" @pointermove="moveDrag" @pointerup="endDrag" @pointercancel="drag = null"
          @keydown.right.prevent="bump(j.handle, 1)" @keydown.up.prevent="bump(j.handle, 1)" @keydown.left.prevent="bump(j.handle, -1)" @keydown.down.prevent="bump(j.handle, -1)" />
      </template>
      <template #join="{ join }">
        <ClickNum :value="shownNum(vals[join.key ?? 0])" :min="gold ? 1 : 0.0001" :step="gold ? 1 : 'any'" :unit="gold ? '' : lootUnit(vals[join.key ?? 0])" :label="`${pfx}${CSTEP_NAMES[joinStep(join.key ?? 0)]} from this many ${gold ? unit : lootUnitName(vals[join.key ?? 0])}`" @set="n => emit('set', join.key ?? 0, fromShownNum(n, vals[join.key ?? 0]))" />
      </template>
    </LootRuler>
    <!-- A step's settings: a popover under its tag (Guy's pick A, 2026-11-30). -->
    <StepPopover v-if="open != null && anchor" :s="open" :anchor="anchor" :c="c" :cat="cat" :pfx="pfx" :price="open ? shownRaw(vals[open - 1]) : undefined" :built-in="open && builtIn ? shownIn(builtIn[open - 1], vals[open - 1]) : undefined" :built-in-name="builtInName ?? 'Built-in'"
      :unit="gold ? 'gold' : lootUnit(open ? vals[open - 1] : undefined)" :on="!isOff(open)" :can-toggle="!!toggles && open >= 1 && open <= 4" :bias="bias" :own-cat="ownCat" :own-cat-name="pageName" :sample-text="samples[open] ?? catArt(cat)" :others="others ?? []"
      :faint-look="look(0)" :faint-active="faintActive ?? faintOn" :gold="gold"
      @close="closePop" @toggle="eyeClick(open!)" @price="n => emit('set', open! - 1, fromShownNum(n, vals[open! - 1]))" @look="p => emit('look', open!, p)" @bias="n => emit('bias', n)" @faint="p => emit('faint', p)" @cat-icon="p => emit('catIcon', p)" />
  </div>
</template>

<script setup lang="ts">
import { lootFromShown, lootIn, lootToShown, lootUnit, lootUnitName } from './loot-game'
import { computed, defineAsyncComponent, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { tilesOf } from './price-scale'
import type { RulerSeg } from './price-scale'
import LootRuler from './LootRuler.vue'
import type { RulerJoin } from './LootRuler.vue'
import ClickNum from './ClickNum.vue'
import { ALL_CATEGORIES, kindOf } from './loot-sections'
import { CSTEP_NAMES, defaultCurrency } from './currency-settings'
import { catMult, stepStarts, stepStartsRaw } from './loot-steps'
import { currencyFullLook, catColour } from './loot-looks'
import type { CStep, CurrencySettings } from './currency-settings'
import { tuning } from './tuning'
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
  goldSmall: [on: boolean]
  look: [step: CStep, p: StylePatch | null]
  bias: [n: number]
  faint: [p: Partial<CurrencySettings['faint']>]
  catIcon: [p: { shape?: string, color?: string }]
}>()
const StepPopover = defineAsyncComponent(() => import('./StepPopover.vue'))
// The open popover's step, and the tag it hangs under.
const open = ref<CStep | null>(null)
const anchor = ref<HTMLElement | null>(null)
const lr = ref<{ barEl: HTMLElement | null, tagEl: (k: number) => HTMLElement | null } | null>(null)
function onTag (k: number) {
  if (k >= 10) return
  if (open.value === k) { open.value = null; return }
  anchor.value = lr.value?.tagEl(k) ?? null
  open.value = k as CStep
}
function onEye (k: number) {
  if (k >= 10) ghostClick((k - 10) as CStep)
  else eyeClick(k as CStep)
}
// Closing gives focus back to the step's name.
function closePop () {
  const el = anchor.value
  open.value = null
  ;(el?.querySelector('[aria-haspopup="dialog"]') as HTMLElement | null)?.focus()
}
const catArt = (id: string) => ALL_CATEGORIES.find(x => x.id === id)?.art ?? id
// The eye on the ruler and the popover's switch: one toggle.
function eyeClick (s: CStep) {
  if (props.gold && s === 1 && props.c.goldSmall && goldSqueezes.value) emit('goldSmall', false)
  else if (onByYou(s)) emit('strictness')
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
const unit = props.gold ? 'gold' : lootUnitName()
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
const root = ref<HTMLElement | null>(null)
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
// The ruler's width, for each stretch's least width (room for its price).
const width = ref(544)
let ro: ResizeObserver | null = null
onMounted(() => {
  const el = root.value
  if (!el || typeof ResizeObserver === 'undefined') return
  ro = new ResizeObserver(() => { if (el.clientWidth) width.value = el.clientWidth })
  ro.observe(el)
  if (el.clientWidth) width.value = el.clientWidth
})
onBeforeUnmount(() => ro?.disconnect())
const hasEye = (s: number) => !!props.toggles && s >= 1 && s <= 4
// A price's width (a canvas measures it in the ruler's font).
let ctx: CanvasRenderingContext2D | null = null
function textPx (t: string): number {
  if (!ctx && typeof document !== 'undefined') ctx = document.createElement('canvas').getContext('2d')
  if (ctx && root.value) {
    const cs = getComputedStyle(root.value)
    ctx.font = `${cs.fontSize} ${cs.fontFamily}`
    return ctx.measureText(t).width
  }
  return t.length * 7
}
const tiled = computed(() => tilesOf(shown.value, {
  width: width.value,
  lo: lo.value,
  hi: hi.value,
  // Each step's own price: a squeezed one keeps the width it would have had.
  own: props.gold ? undefined : [1, 2, 3, 4, 5].map(k => nominal(k as CStep)),
  // Tags float over the track, so a stretch only needs room for the price
  // at its start (and a sliver to be seen).
  minPx: (s, ghost) => !ghost && s >= 1 && s <= 4 ? textPx(`${shownNum(shown.value[s - 1])}${lootUnit(shown.value[s - 1])}`) + 12 : 4
}))
const joinStep = (h: number) => tiled.value.joins.find(j => j.handle === h)?.step ?? h + 1
// The ruler's stretches and tags.
const segs = computed<RulerSeg[]>(() => tiled.value.tiles.map((t): RulerSeg => {
  const s = t.step as CStep
  const name = s === 0 ? 'Faint' : CSTEP_NAMES[s]
  if (t.ghost) {
    return {
      key: 10 + s,
      a: t.a,
      b: t.b,
      name,
      css: segCss(s),
      ghost: true,
      lightEdge: s === 1,
      title: ghostTitle(s),
      eye: props.toggles ? { on: false, label: `${pfx}Show ${name}`, title: `${ghostTitle(s)} · click to turn on` } : undefined,
      tagAttrs: { 'data-currency-step-squeezed': s },
      stretchAttrs: { 'data-ruler-tile': s }
    }
  }
  return {
    key: s,
    a: t.a,
    b: t.b,
    name,
    css: segCss(s),
    zone: s === 0,
    off: s !== 0 && isOff(s),
    lightEdge: s === 1,
    cur: open.value === s,
    clickable: true,
    eye: hasEye(s) ? { on: !isOff(s), label: `${pfx}Show ${name}`, title: isOff(s) ? `${name}: off · click to turn on` : `${name}: on · click to turn off`, attrs: { 'data-currency-step-dot': props.page || props.pageName ? undefined : s } } : undefined,
    nameAttrs: { 'title': title(s), 'aria-label': s === 0 ? `${pfx}Faint settings` : `${pfx}${name} look and sound`, 'aria-expanded': open.value === s, 'aria-haspopup': 'dialog', 'data-currency-step': props.page || props.pageName ? undefined : s },
    stretchAttrs: { 'data-ruler-tile': s }
  }
}))
// One price per join, centred under it; a step turned off: dim, no handle.
const joins = computed<RulerJoin[]>(() => tiled.value.joins.map(j => ({ x: drag.value?.i === j.handle ? tiled.value.x(drag.value.v) : j.x, text: chaosText(vals.value[j.handle]), key: j.handle, dim: isOff(j.step as CStep) })))
// Gold's Small: Strictness squeezes it out from Very strict up (scaled).
const goldSqueezes = computed(() => !!props.gold && (props.eff.level ?? 0) >= tuning().goldSmallOffFrom)
const ghostTitle = (s: number) => (props.gold ? s === 1 && goldSqueezes.value : nominal(s as CStep) < shown.value[0] - 1e-9)
  ? `${CSTEP_NAMES[s]}: off at ${props.levelName ?? 'this Strictness'}`
  : `${CSTEP_NAMES[s]}: starts at the same price as the next step`
function ghostClick (s: CStep) {
  if (isOff(s)) emit('toggle', s)
  else if (props.gold && s === 1 && goldSqueezes.value) emit('goldSmall', true)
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
  const r = lr.value!.barEl!.getBoundingClientRect()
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
  const c = props.gold ? '' : lootUnit(v)
  if (!props.gold) v = lootToShown(v)
  return v >= 1000 ? `${Number((v / 1000).toPrecision(2))}k${c}` : `${round(v)}${c}`
}
// Prices are kept in loot units (loot-game.ts) and read and typed in the
// player's unit; gold is pile sizes.
const shownRaw = (v: number) => props.gold ? v : lootToShown(v)
const shownNum = (v: number) => round(shownRaw(v))
// A number typed beside `at` (its unit: PoE 2 with Chaos shows exalts under 1c).
const fromShownNum = (n: number, at: number) => props.gold ? n : lootFromShown(n, lootUnit(at))
// `v` in the unit `at` is shown in.
const shownIn = (v: number, at: number) => props.gold ? v : lootIn(v, lootUnit(at))
// The tag can be redrawn (a step squeezed or back): hang under the new one.
watch(segs, () => {
  if (open.value == null) return
  nextTick(() => {
    const el = open.value == null ? null : lr.value?.tagEl(open.value) ?? null
    if (el) anchor.value = el
    else open.value = null
  })
})
</script>

<style module>
.ruler { display: flex; flex-direction: column; padding: 0 10px 2px; min-width: 30rem; font-size: var(--w-fs-xs); }
/* Gold handles on the track's joins (Guy's pick A). */
.handle {
  position: absolute; top: 2px; width: 10px; height: 14px; margin-left: -5px; padding: 0; z-index: 3;
  background: linear-gradient(#e8c27a, #9a6a2a); border: 1px solid #000; border-radius: 2px; cursor: ew-resize; touch-action: none;
}
.handle:hover, .handle:focus-visible, .drag { background: linear-gradient(#ffe0a0, #c08a3a); box-shadow: 0 0 0 1px var(--w-accent, #c8a565); outline: none; }
</style>
