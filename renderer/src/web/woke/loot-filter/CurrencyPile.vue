<template>
  <!-- One ground for the whole tab (Guy's pick G1): a random pile of currency as these settings show it. -->
  <div :class="$style.wrap">
    <div :class="$style.bar">
      <b :class="$style.title">Drops preview</b>
      <slot name="bar" />
      <!-- Icons and a count, the words on hover (Guy 2026-11-30). -->
      <WButton size="sm" variant="ghost" icon="fas fa-dice" aria-label="Drop a new pile" title="Drop a new pile" @click="seed++" />
      <!-- Shown and hidden counted apart (Guy's pick A, WOKEPOET-1093): "10 of 29" by an eye-slash read as 10 shown. -->
      <span class="w-chip" :title="`${drops.length - hiddenCount} of ${drops.length} drops show`" :aria-label="`${drops.length - hiddenCount} show`" data-pile-shown><i class="fas fa-eye" aria-hidden="true" /> <span class="w-num">{{ drops.length - hiddenCount }}</span></span>
      <WChip clickable :active="ghosts" :aria-label="`Show filtered: ${hiddenCount} hidden`" :title="`Show filtered: also show the ${hiddenCount} drops the filter hides, struck through. Click a label to open its item`" data-pile-filtered @click="ghosts = !ghosts"><i class="fas fa-eye-slash" aria-hidden="true" /> <span class="w-num">{{ hiddenCount }}</span></WChip>
    </div>
    <div ref="groundEl" :class="$style.ground" :style="{ height: `${placed.height}px` }" data-currency-pile>
      <template v-for="d in placed.list" :key="'b' + d.id">
        <span v-if="d.step > 0 && d.look.effect" :class="$style.beam"
          :style="{ left: `${d.rect.x + d.rect.w / 2 - 1}px`, height: `${d.rect.y + 2}px`, background: `linear-gradient(to bottom, transparent, ${poeColour(d.look.effect.color)})` }" />
      </template>
      <span v-for="d in placed.list" :key="d.id" v-item-tip="tip ? tip(d.it) : { name: d.it.bt ?? d.it.name }" :class="[$style.drop, { [$style.ghost]: d.step === 0 && !d.faint }]"
        :style="{ left: `${d.rect.x}px`, top: `${d.rect.y}px` }" role="button" tabindex="0"
        :aria-label="`${d.label}: ${d.faint ? 'Faint' : CSTEP_NAMES[d.step]}. Open it`" @click="emit('go', d.it.name)" @keydown.enter="emit('go', d.it.name)">
        <LabelPreview :text="d.label" :actions="[]" :style-override="d.look" :visibility="d.step === 0 && !d.faint ? 'Hide' : 'Show'" :extras="false" :scale="SCALE * d.fit" />
      </span>
    </div>
  </div>
</template>

<script lang="ts">
// The ground's width last time, so the next one lays its labels out once.
let lastWidth = 700
</script>

<script setup lang="ts">
// The tab's ground: about two dozen piles, cheap ones more often, laid out
// like the Preview tab's shower, each in the look its step (or own look)
// gives. Clicking a label opens that item in the list.
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { WButton, WChip, vItemTip } from '../ui'
import type { ItemTipRef } from '../ui'
import LabelPreview from './LabelPreview.vue'
import type { StylePatch } from './edits'
import { fitScale, labelBox, layoutLabels } from './shower'
import type { Rect } from './shower'
import { poeColour } from './colours'
import { droppable } from './crafted2'
import { onceFontIn } from './fonts-in'
import { CSTEP_NAMES } from './currency-settings'
import { catColour, currencyFullLook, faintLook } from './loot-looks'
import { forcedHidden, offSteps, stacksFor, stepOfPile } from './loot-steps'
import type { CStep, CurrencySettings } from './currency-settings'
import type { CurrencyItem } from './loot-item'

const props = defineProps<{
  items: CurrencyItem[]
  cfg: CurrencySettings
  // Faint is on: piles under the line show faint, not struck through.
  faint?: boolean
  // A label's tooltip (a unique base lists its uniques); else its own item.
  tip?: (it: CurrencyItem) => ItemTipRef
}>()
const emit = defineEmits<{ go: [name: string] }>()

const SCALE = 1
const COUNT = 24
const BEAM_ROOM = 36
const seed = ref(1)
const ghosts = ref(true)

// A small seeded generator, so a pile stays put while you tune the steps.
function rng (s: number) {
  let x = (s * 16807 + 12345) % 2147483647
  return () => { x = (x * 16807) % 2147483647; return (x - 1) / 2147483646 }
}

// What can fall: not what's only ever crafted (crafted2.ts).
const ground = computed(() => props.items.filter(droppable))

// Which piles fall: picked by name and stack, so changing a setting re-looks
// the same pile instead of dropping a new one.
const picks = computed(() => {
  const pool = ground.value
  if (!pool.length) return []
  const r = rng(seed.value)
  const w = pool.map(i => 1 / Math.pow(Math.max(0.01, i.chaos), 0.35))
  const total = w.reduce((a, b) => a + b, 0)
  const out: Array<{ id: number, it: CurrencyItem, stack: number }> = []
  for (let k = 0; k < Math.min(COUNT, pool.length * 2); k++) {
    let x = r() * total
    let j = 0
    while (x > w[j] && j < pool.length - 1) { x -= w[j]; j++ }
    const it = pool[j]
    const stack = it.full > 1 && it.chaos < 20 ? Math.max(1, Math.round(Math.pow(r(), 2.2) * Math.min(it.full, 40))) : 1
    out.push({ id: k, it, stack })
  }
  // A chase base always lies in the pile, so its look shows (Guy 2026-11-28).
  const chase = pool.filter(i => i.cat === 'uniqchase')
  if (chase.length && out.length && !out.some(p => p.it.cat === 'uniqchase')) {
    out[out.length - 1] = { id: out.length - 1, it: chase[Math.floor(r() * chase.length)], stack: 1 }
  }
  return out
})

// One pile for each step on the ruler (Guy 2026-11-28: "why dont example
// piles show of all sizes"), so every look lies on the ground, a step turned
// off struck through. Each is the smallest pile of an item that reaches that
// step; a step no item reaches has none.
// One order of the items per pile, from the seed alone, so changing a setting
// keeps the same examples (only their pile size follows the ruler).
const exampleOrder = computed(() => {
  const r = rng(seed.value * 7 + 3)
  return ground.value.map(it => ({ it, k: r() })).sort((x, y) => x.k - y.k).map(x => x.it)
})
const examples = computed(() => {
  const out: Array<{ id: number, it: CurrencyItem, stack: number }> = []
  // Each item's stacks only once a step's search gets to it.
  const known = new Map<CurrencyItem, Array<number | null>>()
  const stacksOf = (it: CurrencyItem) => {
    let st = known.get(it)
    if (!st) known.set(it, st = stacksFor(it, props.cfg))
    return st
  }
  for (let s = 1; s <= 5; s++) {
    for (const it of exampleOrder.value) {
      const st = stacksOf(it)
      const stack = st[s - 1]
      if (stack == null || stepOfPile(st, stack) !== s) continue
      out.push({ id: 1000 + s, it, stack })
      break
    }
  }
  return out
})

const drops = computed(() => [...picks.value, ...examples.value].map(p => {
  const stacks = stacksFor(p.it, props.cfg)
  // A pile on a step turned off hides (never Faint).
  const offBand = stepOfPile(stacks, p.stack) !== stepOfPile(stacks, p.stack, offSteps(p.it, props.cfg))
  const step: CStep = offBand ? 0 : stepOfPile(stacks, p.stack)
  const own = props.cfg.items[p.it.name]?.look
  const faint = step === 0 && !offBand && !!props.faint && !forcedHidden(p.it, props.cfg)
  const look: StylePatch = faint
    ? { ...currencyFullLook(0, p.it.cat, props.cfg), ...faintLook(catColour(p.it.cat, props.cfg).rgb) }
    : { ...currencyFullLook(step, p.it.cat, props.cfg, { conds: p.it.conds, name: p.it.name }), ...(step > 0 ? own ?? {} : {}) }
  return { ...p, step, faint, look, label: p.it.type === 'gold' && p.stack > 1 ? `${p.stack} ${p.it.name}` : p.stack > 1 ? `${p.stack}x ${p.it.name}` : p.it.name }
}))
const hiddenCount = computed(() => drops.value.filter(d => d.step === 0 && !d.faint).length)

// The ground's width, measured so labels lay out to the real space.
const groundEl = ref<HTMLElement | null>(null)
const width = ref(lastWidth)
let ro: ResizeObserver | null = null
watch(groundEl, el => {
  ro?.disconnect()
  if (!el) return
  const read = () => { width.value = lastWidth = el.clientWidth || 700 }
  ro = new ResizeObserver(read)
  ro.observe(el)
  read()
}, { immediate: true })
onBeforeUnmount(() => ro?.disconnect())

// Labels are re-measured once the label font has loaded.
const fontsReady = ref(0)
onceFontIn('16px FontinSmallCaps', () => { fontsReady.value++ })
const ctx = document.createElement('canvas').getContext('2d')
function measure (text: string, px: number): number {
  if (!ctx) return text.length * px * 0.68
  ctx.font = `${px}px FontinSmallCaps, Georgia, serif`
  return ctx.measureText(text).width
}

const placed = computed(() => {
  const list = drops.value.filter(d => ghosts.value || d.step > 0 || d.faint)
  const m = fontsReady.value >= 0 ? measure : undefined
  // A label wider than the ground shrinks just enough to fit, never cut
  // (Guy's pick A, WOKEPOET-1093), like the game at a smaller UI size.
  const fits = list.map(d => fitScale(labelBox(d.label, d.look.fontSize, SCALE, m).w, width.value))
  const { rects, height } = layoutLabels(list.map((d, i) => labelBox(d.label, d.look.fontSize, SCALE * fits[i], m)), width.value, 200, seed.value, BEAM_ROOM)
  return { height, list: list.map((d, i) => ({ ...d, fit: fits[i], rect: rects[i] as Rect })) }
})

// The label as drawn can come out a few pixels wider than its measured box
// (font hinting, the label frame, the font loading late): keep each one inside
// the ground's right edge, again whenever a label's drawn size changes.
function keepInside (): void {
  const el = groundEl.value
  if (!el) return
  const box = el.getBoundingClientRect()
  const room = box.width - 2
  const labels = [...el.querySelectorAll<HTMLElement>(':scope > [role="button"]')]
  for (const d of labels) if (d.style.transform) d.style.transform = ''
  // Read every label before moving any, so the browser lays out once.
  const at = labels.map(d => { const r = d.getBoundingClientRect(); return { d, x: r.left, w: r.width, left: d.offsetLeft } })
  for (const { d, x, w, left } of at) {
    // Wider than the whole ground: shrink it to fit, from its left edge.
    if (w > room) { d.style.transformOrigin = 'left top'; d.style.transform = `scale(${room / w})` }
    const over = x + Math.min(w, room) - (box.right - 1)
    if (over > 0) d.style.left = `${Math.max(0, left - Math.ceil(over))}px`
  }
}
const labelRo = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(keepInside)
watch(placed, () => nextTick(() => {
  labelRo?.disconnect()
  for (const d of groundEl.value?.querySelectorAll<HTMLElement>(':scope > [role="button"]') ?? []) labelRo?.observe(d)
  // Watching a label calls keepInside once by itself, before it's drawn.
  if (!labelRo) keepInside()
}), { flush: 'post', immediate: true })
onBeforeUnmount(() => labelRo?.disconnect())
</script>

<style module>
.wrap { display: flex; flex-direction: column; gap: 4px; }
.bar { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.title { font-family: var(--w-font-display, inherit); font-weight: normal; color: var(--w-accent, #c8a565); }
.ground {
  position: relative;
  overflow: hidden;
  border-radius: var(--w-r-sm);
  border: 1px solid var(--w-line);
  /* Dusty stone floor, like the Preview tab's. */
  background:
    radial-gradient(ellipse at 30% 60%, rgba(90, 80, 60, 0.35), transparent 60%),
    radial-gradient(ellipse at 75% 30%, rgba(60, 70, 80, 0.3), transparent 55%),
    repeating-radial-gradient(circle at 20% 20%, rgba(255, 255, 255, 0.015) 0 2px, transparent 2px 7px),
    linear-gradient(160deg, #24221d, #191814 60%, #1f1d18);
}
/* Flex, so no line box makes it taller than the label it was laid out for. */
.drop { position: absolute; display: flex; cursor: pointer; }
.drop:hover, .drop:focus-visible { filter: brightness(1.25); z-index: 2; outline: 1px solid var(--w-accent); outline-offset: 1px; }
.ghost { opacity: 0.55; text-decoration: line-through; filter: grayscale(0.7); }
.beam { position: absolute; top: 0; width: 3px; opacity: 0.85; pointer-events: none; }
</style>
