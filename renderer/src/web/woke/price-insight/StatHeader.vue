<template>
  <!-- woke: Guy's pick F1. The weapon's or armour's numbers at the top of PoE mode's well.
       Clicking a number picks its filter (gold outline, a min box in it); clicking it again
       unpicks it. Its row, with the slider and Any / Near / Top, opens on hover (FiltersBlock).
       Never searches: Search stays manual. One click listener for the whole header. -->
  <div :class="$style.head" data-stat-header @click="onClick" @keydown.enter.space="onKey">
    <div :class="$style.top">
      <component :is="c.filter ? 'div' : 'span'" v-for="c of model.bigs" :key="c.key"
        :role="c.filter ? 'button' : undefined" :tabindex="c.filter ? 0 : undefined" :data-cell="c.key"
        :class="[$style.big, cellClass(c)]" :title="cellTitle(c)">
        <span><span :class="$style.v">{{ c.text }}</span> <span :class="$style.k">{{ c.label }}</span></span>
        <span data-track :class="[$style.track, { [$style.off]: c.fill == null }]"><b :style="barStyle(c)" /></span>
        <span v-if="c.max" :class="$style.ends" data-range><span>{{ c.min }}</span><span :class="[$style.hi, { [$style.atmax]: c.atMax }]">{{ c.max }}</span></span>
        <span v-if="minOf(c)" :class="$style.min" data-cell-min>min <input type="number" class="w-roll-input" :value="c.filter!.roll!.min ?? ''" :data-wheel-from="c.filter!.roll!.default.min" :aria-label="`Least ${c.name ?? c.label}`" @input="setMin(c, $event)"></span>
      </component>
      <span v-if="model.chips.length || $slots.default" :class="$style.chips">
        <!-- Sockets, runes, a granted skill (FiltersBlock, item-chips.ts). -->
        <slot />
        <component :is="c.filter ? 'div' : 'span'" v-for="c of model.chips" :key="c.key"
          :role="c.filter ? 'button' : undefined" :tabindex="c.filter ? 0 : undefined" :data-cell="c.key"
          :data-goto-spot="c.key === 'base' ? 'base-percentile' : undefined"
          :class="[$style.chip, cellClass(c)]" :title="cellTitle(c)">
          <span>{{ c.text }} <span :class="$style.ck">{{ c.label }}</span></span>
          <span :class="[$style.track, { [$style.off]: c.fill == null }]"><b :style="barStyle(c)" /></span>
          <!-- woke: the bar's low and high under it, so it has a scale (Guy's compact pick B, Dec 12). -->
          <span v-if="c.max" :class="$style.ends" data-range><span>{{ c.min }}</span><span :class="[$style.hi, { [$style.atmax]: c.atMax }]">{{ c.max }}</span></span>
          <span v-if="minOf(c)" :class="$style.min" data-cell-min>min <input type="number" class="w-roll-input" :value="c.filter!.roll!.min ?? ''" :data-wheel-from="c.filter!.roll!.default.min" :aria-label="`Least ${c.name ?? c.label}`" @input="setMin(c, $event)"></span>
        </component>
      </span>
    </div>
    <div v-if="(model.split?.length ?? 0) > 1" :class="$style.split" aria-hidden="true">
      <span v-for="s of model.split" :key="s.key" :style="{ flexGrow: s.share, background: s.color }" />
    </div>
    <div v-if="model.legend?.length" :class="$style.legend">
      <component :is="c.filter ? 'div' : 'span'" v-for="c of model.legend" :key="c.key"
        :role="c.filter ? 'button' : undefined" :tabindex="c.filter ? 0 : undefined" :data-cell="c.key"
        :class="[$style.mini, cellClass(c)]" :title="cellTitle(c)">
        <span><i :class="$style.sw" :style="{ background: c.color }" /><span :class="$style.n">{{ c.text }}</span> {{ c.label }}</span>
        <span :class="[$style.track, { [$style.off]: c.fill == null }]"><b :style="barStyle(c)" /></span>
      </component>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, useCssModule } from 'vue'
import type { HeaderCell, HeaderModel } from './stat-header'
import { notePick, pickFixed } from './stat-header'

const props = defineProps<{ model: HeaderModel }>()
const $style = useCssModule()

const cells = computed(() => {
  const m = props.model
  return new Map([...m.bigs, ...m.chips, ...(m.legend ?? [])].map(c => [c.key, c]))
})

function cellClass (c: HeaderCell) {
  return { [$style.hit]: Boolean(c.filter), [$style.sel]: c.filter != null && !c.filter.disabled, [$style.ro]: !c.filter, [$style.fixed]: c.fixed }
}

function cellTitle (c: HeaderCell) {
  const name = c.name ?? c.label
  const max = !c.max
    ? ''
    : c.atMax
      ? `${name} ${c.text} is at its max: ${c.maxNote}.\n`
      : `${name} ${c.text}, from ${c.min} to ${c.max} on this item. Max: ${c.maxNote}.\n`
  if (!c.filter) return max + `${name}: nothing on this item can change it`
  if (c.fixed && c.filter.disabled) return `${name} is the same on every copy unless a corruption, enchant or quality raised it. Click to search at least yours.`
  const bar = (c.fill == null) ? ' Grey bar: nothing on this item can roll it.' : ' Bar: how close its rolls came to their max.'
  return max + (c.filter.disabled
    ? `Click to search ${name}. Searches only when you press Search.`
    : `Click to stop searching ${name}.`) + bar
}

function barStyle (c: HeaderCell) {
  if (c.fill == null) return { width: '100%' }
  return { width: `${Math.round(c.fill * 100)}%`, ...(c.color ? { background: c.color } : {}) }
}

// A picked number with a roll has its min box in it.
function minOf (c: HeaderCell): boolean {
  return Boolean(c.filter && !c.filter.disabled && c.filter.roll)
}
function setMin (c: HeaderCell, e: Event) {
  const v = (e.target as HTMLInputElement).value
  c.filter!.roll!.min = v === '' ? undefined : Number(v)
}

function onKey (e: KeyboardEvent) {
  const t = e.target as HTMLElement
  if (t.closest('input') || !t.closest('[data-cell]')) return
  e.preventDefault()
  onClick(e)
}

function onClick (e: MouseEvent | KeyboardEvent) {
  // Typing in a min box isn't a click on the number.
  if ((e.target as HTMLElement).closest('input')) return
  const el = (e.target as HTMLElement).closest<HTMLElement>('[data-cell]')
  const c = el && cells.value.get(el.dataset.cell!)
  if (!c?.filter) return
  const f = c.filter
  if (f.disabled) {
    notePick(f)
    pickFixed(f)
  }
  f.disabled = !f.disabled
}
</script>

<style module>
.head {
  user-select: none;
  margin: 0 6px 4px;
  padding: 2px 6px 8px;
  border-bottom: 1px solid var(--w-gold-fade, var(--w-line));
  color: var(--w-fg);
}
.top {
  display: flex;
  align-items: flex-end;
  flex-wrap: wrap;
  gap: 6px 10px;
}
.hit { cursor: pointer; border-radius: var(--w-r-sm, 2px); }
.hit:hover { background: var(--w-accent-soft); }
.sel, .sel:hover { box-shadow: inset 0 0 0 1px var(--w-gold-hi); background: var(--w-accent-soft); }
.big {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 110px;
  padding: 2px 4px;
  text-align: left;
}
.v {
  font: 500 calc(22px * var(--w-text-scale, 1)) var(--w-num);
  font-variant-numeric: tabular-nums;
  line-height: 1.1;
  color: var(--w-gold-hi);
}
.k, .ck {
  font: 600 var(--w-fs-xs) var(--w-small);
  letter-spacing: .08em;
  text-transform: uppercase;
  color: var(--w-dim);
}
.ck { letter-spacing: .05em; }
/* B: the lowest and highest this item could be, under a big number's bar. */
.ends {
  display: flex;
  justify-content: space-between;
  gap: 8px;
  font: 500 var(--w-fs-xs) var(--w-num);
  font-variant-numeric: tabular-nums;
  line-height: 1;
  color: var(--w-faint);
}
.ends .hi { color: var(--w-dim); }
.ends .atmax { color: var(--w-gold-hi); }
.chips { margin-left: auto; display: flex; flex-wrap: wrap; justify-content: flex-end; align-items: flex-end; gap: 6px; }
/* A picked number's min, in the number's box (Guy's pick 2026-12-16). */
.min {
  display: flex;
  align-items: center;
  gap: 4px;
  font: 500 var(--w-fs-xs) var(--w-small);
  color: var(--w-dim);
}
.min input {
  width: 4.2em;
  padding: 0 3px;
  font: 600 var(--w-fs-sm, var(--w-fs-xs)) var(--w-num);
  font-variant-numeric: tabular-nums;
  color: var(--w-fg);
  background: #0f0b07;
  border: 1px solid var(--w-chip-line);
  border-radius: 2px;
}
.chip {
  display: flex;
  flex-direction: column;
  gap: 3px;
  padding: 2px 7px;
  border: 1px solid var(--w-chip-line);
  font: 500 var(--w-fs-md) var(--w-num);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
.chip.ro { border-color: transparent; opacity: .7; cursor: default; }
/* Nothing can roll it, so no roll bar either. */
.ro .track, .fixed .track { visibility: hidden; }
/* woke: a picked number keeps its bar and range too. DPS is always picked, so hiding them
 * there meant the header's bar was never seen (Guy, 13 Dec). */
.track {
  position: relative;
  display: block;
  height: 3px;
  background: var(--w-chip-line);
}
.track > b {
  position: absolute;
  inset: 0 auto 0 0;
  background: linear-gradient(90deg, #6b5636, var(--w-gold-hi));
}
.big .track { height: 4px; }
/* Where the value sits in its range, so a low roll (288 of 278-347) doesn't read as
 * an empty bar: a lit tick at the fill's end, on the big numbers only. */
.big .track > b::after {
  content: '';
  position: absolute;
  top: -3px;
  bottom: -3px;
  right: -1px;
  width: 2px;
  border-radius: 1px;
  background: #f4ead2;
  box-shadow: 0 0 3px rgba(0, 0, 0, .9);
}
.track.off > b { background: var(--w-faint) !important; opacity: .45; }
.track.off > b::after { display: none; }
/* PoE 1 / PoE 2 art: a sunken track and the stat's colour dyed down, with a lit
 * top edge, like the tooltip's roll bars. */
:global(:root[data-woke-art]) .track {
  height: 4px;
  background: #120d08;
  border-radius: 2px;
  box-shadow: inset 0 1px 2px #000, 0 0 0 1px #3a2c18;
}
:global(:root[data-woke-art]) .big .track { height: 5px; }
:global(:root[data-woke-art]) .track > b {
  border-radius: 2px;
  filter: saturate(0.7) brightness(0.85);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.3);
}
.split { display: flex; gap: 1px; height: 8px; margin-top: 9px; }
.split > span { display: block; height: 100%; flex-basis: 0; min-width: 2px; }
.legend {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 4px 12px;
  margin-top: 7px;
  font: var(--w-fs-md) var(--w-small);
}
.mini { display: flex; flex-direction: column; gap: 3px; min-width: 0; padding: 2px 3px; text-align: left; white-space: nowrap; }
.sw { display: inline-block; width: 8px; height: 8px; margin-right: 5px; }
.n { font-family: var(--w-num); font-variant-numeric: tabular-nums; color: var(--w-gold-hi); }
</style>
