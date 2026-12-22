<template>
  <!-- The one ruler (Guy's pick A "Track and tags", 2026-11-30): a slim price
       track, each step a stretch in its label colour at its price width
       (hidden ones hatched over their own colour), its tag in its real label
       look floating over the middle of it, handles (a slot) on the joins, the
       prices under them, and needles (Alt+F) over the track. Used by every
       ruler: All loot, page, section, Alt+F and the gear score. -->
  <div ref="root" :class="[$style.ruler, { [$style.withNeedles]: needles.length }]">
    <div :class="$style.tags">
      <span v-for="t in placed" :key="t.seg.key" :ref="el => tagRef(t.seg.key, el)" :class="[$style.tag, { [$style.off]: t.seg.off || t.seg.ghost, [$style.cur]: t.seg.cur, [$style.click]: !!t.seg.clickable }]"
        :style="{ left: `${t.left}px`, ...t.seg.css }" :title="t.seg.title" v-bind="t.seg.tagAttrs">
        <button v-if="t.seg.eye" type="button" :class="$style.eye" role="switch" :aria-checked="t.seg.eye.on" :aria-label="t.seg.eye.label" :title="t.seg.eye.title" v-bind="t.seg.eye.attrs"
          @click.stop="emit('eye', t.seg.key)"><i :class="t.seg.eye.on ? 'fas fa-eye' : 'fas fa-eye-slash'" aria-hidden="true" /></button>
        <button v-if="t.seg.clickable" type="button" :class="$style.name" v-bind="t.seg.nameAttrs" @click="emit('tag', t.seg.key)"><span data-ruler-name>{{ t.short ? t.seg.name[0] : t.seg.name }}</span></button>
        <span v-else :class="$style.name" data-ruler-name>{{ t.short ? t.seg.name[0] : t.seg.name }}</span>
      </span>
    </div>
    <div ref="barEl" :class="[$style.track, { [$style.drag]: drag }]" v-bind="barAttrs">
      <div :class="$style.lane">
        <i v-for="s in segs" :key="s.key" :class="[$style.stretch, { [$style.cur]: s.cur }]" :style="{ left: `${s.a}%`, width: `${Math.max(0, s.b - s.a)}%`, ...stretchCss(s) }" :title="droppedTitle(s, joins, joinShown)" :data-ruler-step="s.key" v-bind="s.stretchAttrs" />
      </div>
      <i v-if="ghost != null" :class="$style.ghost" :style="{ left: `${ghost}%` }" aria-hidden="true" data-ruler-ghost />
      <i v-for="(n, i) in needles" :key="i" :class="[$style.needle, { [$style.dim]: n.dim, [$style.grab]: drag }]" :style="{ left: `${n.x}%` }" aria-hidden="true" :data-ruler-needle="n.dim ? 'dim' : 'main'" />
      <slot />
    </div>
    <div v-if="joins.length" ref="joinsEl" :class="$style.joins">
      <template v-for="(j, i) in joins" :key="i">
        <span v-if="joinShown[i]" :class="[$style.join, { [$style.struck]: j.struck, [$style.cur]: j.cur, [$style.dim]: j.dim }, $style[edge(j.x)]]" :style="{ left: `${j.x}%` }" :title="j.title" :data-ruler-price="j.key">
          <slot name="join" :join="j" :index="i">{{ j.text }}</slot><small v-if="j.sub">{{ j.sub }}</small>
        </span>
      </template>
    </div>
    <div v-if="needles.length" :class="$style.ntags" aria-hidden="true">
      <span v-for="(n, i) in needles" :key="i" :class="[$style.ntag, { [$style.dim]: n.dim }]" :style="{ left: `${ntagLeft[i]}px` }" :data-ruler-needle-tag="n.dim ? 'dim' : 'main'">
        <template v-if="n.price != null">
          <WIcon v-if="n.item" :item="n.item" size="sm" /><span v-if="n.count != null" data-needle-count>{{ n.count }}</span>
          <WIcon :currency="n.coin ?? 'chaos'" size="sm" /><span data-needle-price>{{ n.price }}</span><span v-if="n.avg">avg</span>
        </template>
        <template v-else>{{ n.label }}</template>
      </span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useSlots } from 'vue'
import type { ComponentPublicInstance } from 'vue'
import { WIcon } from '../ui'
import type { RulerSeg } from './price-scale'
import { onceFontIn } from './fonts-in'
import { droppedTitle, joinEdge, thinJoins } from './ruler-joins'

// A needle: a spot on the track, with a plain label, or (Alt+F) the item's
// icon and count, then the chaos icon and the price.
// `coin`: the price's unit icon (chaos, exalted or divine).
export interface RulerNeedle { x: number, label?: string, dim?: boolean, item?: string, count?: number, price?: string, avg?: boolean, coin?: 'chaos' | 'exalted' | 'divine' }
export interface RulerJoin { x: number, text: string, sub?: string, struck?: boolean, cur?: boolean, dim?: boolean, title?: string, key?: number }

const props = withDefaults(defineProps<{
  segs: RulerSeg[]
  joins?: RulerJoin[]
  needles?: RulerNeedle[]
  // The dashed spot an item would sit at with no price bias.
  ghost?: number | null
  drag?: boolean
  barAttrs?: Record<string, unknown>
}>(), { joins: () => [], needles: () => [], ghost: null, drag: false, barAttrs: () => ({}) })
const emit = defineEmits<{ eye: [key: number], tag: [key: number] }>()

const root = ref<HTMLElement | null>(null)
const barEl = ref<HTMLElement | null>(null)
const tagEls = new Map<number, HTMLElement>()
function tagRef (k: number, el: Element | ComponentPublicInstance | null) {
  if (el instanceof HTMLElement) tagEls.set(k, el)
  else tagEls.delete(k)
}
// A tag's element (the step popover hangs under it).
const tagEl = (k: number) => tagEls.get(k) ?? null
defineExpose({ barEl, tagEl })

// A hidden step keeps its own colour under the hatching (Guy 2026-11-30:
// "Normal and Small and hidden should look distinct even when hidden");
// Faint's zone is a plain dark hatch.
function stretchCss (s: RulerSeg): Record<string, string> {
  const bg = s.css.background ?? '#2a251e'
  if (s.zone) return { background: 'repeating-linear-gradient(135deg, rgba(255, 255, 255, .07) 0 3px, transparent 3px 7px), #15120e' }
  if (s.ghost || s.off) {
    const edge = s.css.borderColor && s.css.borderColor !== 'transparent' ? s.css.borderColor : 'rgba(0, 0, 0, .55)'
    return s.lightEdge
      ? { background: `repeating-linear-gradient(135deg, ${edge} 0 3px, ${bg} 3px 7px)`, filter: 'saturate(.6) brightness(.75)' }
      : { background: `repeating-linear-gradient(135deg, rgba(0, 0, 0, .55) 0 3px, transparent 3px 7px), ${bg}`, filter: 'saturate(.7) brightness(.8)' }
  }
  return { background: bg }
}

// Tags float over their stretch's middle; when stretches are narrow they're
// nudged apart, and shortened to their first letter only if they still can't fit.
const width = ref(0)
let ro: ResizeObserver | null = null
onMounted(() => {
  const el = root.value
  if (!el || typeof ResizeObserver === 'undefined') return
  ro = new ResizeObserver(() => { width.value = el.clientWidth })
  ro.observe(el)
  width.value = el.clientWidth
  // Once the label fonts have loaded, measure again: the names' and the
  // prices' under them, which can differ.
  for (const f of [el, joinsEl.value]) {
    if (!f) continue
    const cs = getComputedStyle(f)
    onceFontIn(`${cs.fontSize} ${cs.fontFamily}`, () => { fontsIn.value++ })
  }
})
const fontsIn = ref(0)
onBeforeUnmount(() => ro?.disconnect())
let ctx: CanvasRenderingContext2D | null = null
function textPx (t: string): number {
  if (!ctx && typeof document !== 'undefined') ctx = document.createElement('canvas').getContext('2d')
  const el = root.value
  if (ctx && el) {
    const cs = getComputedStyle(el)
    ctx.font = `${cs.fontSize} ${cs.fontFamily}`
    return ctx.measureText(t.toUpperCase()).width + t.length * 0.3
  }
  return t.length * 7
}
const GAP = 3
function lay (short: boolean) {
  const W = width.value || 500
  const items = props.segs.map(seg => {
    const w = textPx(short ? seg.name[0] ?? '' : seg.name) + (seg.eye ? 15 : 0) + 16
    return { seg, w, mid: (seg.a + seg.b) / 2 / 100 * W }
  })
  let prev = -GAP
  const out = items.map(t => {
    const left = Math.max(t.mid - t.w / 2, prev + GAP, 0)
    prev = left + t.w
    return { ...t, left }
  })
  // Back from the right edge.
  let next = W + GAP
  for (let i = out.length - 1; i >= 0; i--) {
    out[i].left = Math.min(out[i].left, next - GAP - out[i].w)
    next = out[i].left
  }
  return { out, fits: out.every(t => t.left >= -0.5) }
}
const placed = computed(() => {
  // Read so it lays out again once the label font is in.
  if (fontsIn.value < 0) return []
  const full = lay(false)
  const use = full.fits ? full : lay(true)
  return use.out.map(t => ({ seg: t.seg, left: Math.max(0, t.left), short: !full.fits }))
})

// Each needle's tag next to its own needle, nudged apart from the other and
// kept inside the ruler (Guy 2026-11-30: two needles, two tags).
const ntagLeft = computed(() => {
  const W = width.value || 400
  const est = (n: RulerNeedle) => n.price != null ? 16 + String(n.count ?? '').length * 7 + 22 + n.price.length * 7 + (n.avg ? 24 : 0) : textPx(n.label ?? '') + 6
  const items = props.needles.map((n, i) => ({ i, w: est(n), mid: n.x / 100 * W, left: 0 })).sort((a, b) => a.mid - b.mid)
  let prev = -6
  for (const t of items) {
    t.left = Math.max(t.mid - t.w / 2, prev + 6, 0)
    prev = t.left + t.w
  }
  let next = W + 6
  for (let k = items.length - 1; k >= 0; k--) {
    items[k].left = Math.max(0, Math.min(items[k].left, next - 6 - items[k].w))
    next = items[k].left
  }
  const out: number[] = []
  for (const t of items) out[t.i] = t.left
  return out
})

// A price near an edge hangs inward, so it never runs off the bar.
const edge = joinEdge

// Prices that would run into a neighbour are left out, their price in the
// stretch's hover (ruler-joins.ts); the current step's stay. Prices you click
// and type (a #join slot: StepRuler, GearScoreRuler) all stay.
const slots = useSlots()
const joinsEl = ref<HTMLElement | null>(null)
function joinPx (t: string): number {
  if (!ctx && typeof document !== 'undefined') ctx = document.createElement('canvas').getContext('2d')
  const el = joinsEl.value ?? root.value
  if (ctx && el) {
    const cs = getComputedStyle(el)
    ctx.font = `${cs.fontSize} ${cs.fontFamily}`
    return ctx.measureText(t).width
  }
  return t.length * 6.5
}
const joinShown = computed(() => {
  if (fontsIn.value < 0 || slots.join) return props.joins.map(() => true)
  return thinJoins(props.joins, props.segs, width.value || 500, joinPx)
})
</script>

<style module>
.ruler { position: relative; display: flex; flex-direction: column; min-width: 0; font-family: var(--w-head); font-size: var(--w-fs-xs); }
.tags { position: relative; height: 22px; }
.tag {
  position: absolute; top: 2px; display: inline-flex; align-items: center; gap: 3px; padding: 1px 6px; box-sizing: border-box;
  border: 1px solid transparent; white-space: nowrap; line-height: 1.2; text-shadow: none; letter-spacing: .02em;
}
.tag.off { text-decoration: line-through; opacity: .55; filter: saturate(.5); }
.tag.cur { box-shadow: 0 0 0 1px var(--w-fg); }
.name { background: none; border: 0; padding: 0; margin: 0; color: inherit; font: inherit; text-decoration: inherit; cursor: default; }
.click .name { cursor: pointer; }
.click .name:hover, .click .name:focus-visible { text-decoration: underline; outline: none; }
.off .click .name:hover { text-decoration: line-through underline; }
.eye { display: inline-flex; align-items: center; justify-content: center; width: 12px; height: 12px; padding: 0; border: 0; background: none; color: currentColor; font-size: calc(9px * var(--w-text-scale, 1)); cursor: pointer; flex: none; }
.eye:hover, .eye:focus-visible { box-shadow: 0 0 0 1px var(--w-accent, #c8a565); outline: none; }
.track { position: relative; height: 18px; }
.lane { position: absolute; left: 0; right: 0; top: 6px; height: 6px; border-radius: 3px; overflow: hidden; box-shadow: 0 0 0 1px #000; }
.stretch { position: absolute; top: 0; bottom: 0; }
.stretch + .stretch { box-shadow: inset 1px 0 0 rgba(0, 0, 0, .7); }
/* The bright needle: tall, with a gold knob; the faint one: thin and dim. */
.needle { position: absolute; top: -5px; bottom: -5px; width: 2px; margin-left: -1px; background: var(--w-gold-hi, #e6c98a); box-shadow: 0 0 0 1px rgba(0, 0, 0, .6); transition: left .12s; pointer-events: none; z-index: 2; }
.needle::after { content: ''; position: absolute; top: -4px; left: -3px; width: 8px; height: 8px; border-radius: 50%; background: radial-gradient(#ffe6a8, #b07a2a); box-shadow: 0 0 0 1px #000; pointer-events: none; }
.needle.dim { top: 2px; bottom: 2px; width: 0; margin-left: 0; background: none; border-left: 1px solid rgba(255, 255, 255, .5); box-shadow: none; }
.needle.dim::after { content: none; }
/* Something to grab: a few px either side, a grab cursor. */
.needle.grab { pointer-events: auto; cursor: grab; }
.needle.grab::before { content: ''; position: absolute; top: 0; bottom: 0; left: -5px; width: 12px; }
/* A needle you can drag wears a bigger knob: it reads as a handle (Guy 2026-12-16). */
.needle.grab::after { top: -8px; left: -6px; width: 14px; height: 14px; }
.ghost { position: absolute; top: 0; bottom: 0; width: 0; border-left: 2px dashed rgba(255, 255, 255, .5); pointer-events: none; z-index: 2; }
.drag { cursor: ew-resize; touch-action: none; user-select: none; }
.joins, .ntags { position: relative; height: 16px; font-family: var(--w-body, inherit); font-variant-numeric: tabular-nums; }
.join { position: absolute; top: 0; transform: translateX(-50%); white-space: nowrap; display: inline-flex; gap: 3px; align-items: center; }
.ntag { position: absolute; top: 0; white-space: nowrap; display: inline-flex; gap: 3px; align-items: center; }
.join { color: var(--w-gold-hi, #e6c98a); }
.join small { color: var(--w-faint); }
.join.dim { color: var(--w-dim); }
.join.cur { color: var(--w-fg); }
.struck { text-decoration: line-through; color: var(--w-faint); }
.ntag { color: var(--w-fg); transition: left .12s; }
.ntag.dim { color: var(--w-dim); }
.join.left { transform: translateX(-2px); }
.join.right { transform: translateX(calc(-100% + 2px)); }
</style>
