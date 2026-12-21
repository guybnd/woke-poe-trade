<template>
  <div :class="$style.box" data-mageblood-lookup data-goto-spot="mageblood-lookup">
    <div :class="$style.head">
      <button type="button" role="checkbox" :aria-checked="!filter.disabled" data-mb-on
        :class="[$style.tick, { [$style.on]: !filter.disabled }]"
        title="Search by the legacies below. Off, the search ignores legacies."
        @click="filter.disabled = !filter.disabled">
        <i :class="filter.disabled ? 'far fa-square' : 'fas fa-check-square'" />
        <span>Mage's Legacies</span>
      </button>
      <span :class="$style.count">{{ filter.picks.length }}/{{ LEGACY_SLOTS }}</span>
    </div>
    <div :class="[$style.list, { [$style.off]: filter.disabled }]">
      <button v-for="l of LEGACIES" :key="l.id" type="button" role="checkbox" :aria-checked="picked(l.id)" :data-legacy="l.id"
        :class="[$style.row, { [$style.on]: picked(l.id) }]"
        :disabled="!picked(l.id) && full"
        :title="`Legacy of ${l.name}: ${l.grants}.${!picked(l.id) && full ? ' A belt has 4 legacies: untick one first.' : ''}`"
        data-no-item-tip="a Mage's Legacy, not an item: its effect shows on hover"
        @click="toggle(l.id)">
        <i :class="picked(l.id) ? 'fas fa-check-square' : 'far fa-square'" />
        <span :class="$style.gem" :style="{ background: GEM[l.id] }" />
        <span :class="$style.name">Legacy of {{ l.name }}</span>
        <span :class="$style.grants">{{ l.grants }}</span>
      </button>
    </div>
    <div :class="[$style.foot, { [$style.off]: filter.disabled }]">
      <span :class="$style.label">{{ anyOn || !filter.picks.length ? 'Extra copies' : 'Extra copies of your picks' }}</span>
      <span :class="$style.step" data-mb-extra>
        <button type="button" aria-label="Fewer extra copies" :disabled="filter.extra <= 0" @click="setExtra(filter.extra - 1)">-</button>
        <span :class="$style.val">{{ shownExtra }}</span>
        <button type="button" aria-label="More extra copies" :disabled="shownExtra >= maxExtra(filter)" @click="setExtra(shownExtra + 1)">+</button>
      </span>
      <button type="button" role="checkbox" :aria-checked="anyOn" data-mb-any
        :class="[$style.any, { [$style.on]: anyOn }]"
        title="Off: extra copies must be of the legacies you ticked (Topaz x2 counts for Topaz). On: a copy of any legacy counts, ticked or not."
        @click="filter.copiesOf = anyOn ? 'picks' : 'any'">
        <i :class="anyOn ? 'fas fa-check-square' : 'far fa-square'" />
        <span>Copies of other legacies count too</span>
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
// PoE 2's Mageblood lookup in the price check (mageblood.ts has the search).
// Guy's picks, 21 Dec 2026: a tick list with what each legacy grants, a
// number of extra copies, and a tick box for whether copies of any legacy
// count (the second round of picks).
import { computed } from 'vue'
import type { MagebloodFilter } from '../interfaces'
import { LEGACIES, LEGACY_SLOTS, maxExtra } from './mageblood'

const props = defineProps<{ filter: MagebloodFilter }>()

// Each gem's own colour, for the mark before its name.
const GEM: Record<number, string> = {
  1: '#a35cff',
  2: '#6d665e',
  3: 'linear-gradient(135deg,#e05cff,#5cd6ff,#ffd65c)',
  4: '#e9f3ff',
  5: '#e3b23c',
  6: '#8b8781',
  7: '#3fae6a',
  8: '#b9d6e6',
  9: '#d9413b',
  10: '#3d6fe0',
  11: '#d7d7d7',
  12: '#6c7d99',
  13: '#c9d24a',
  14: '#e8d04a'
}

const anyOn = computed(() => props.filter.copiesOf === 'any')

const picked = (id: number) => props.filter.picks.includes(id)
const full = computed(() => props.filter.picks.length >= LEGACY_SLOTS)
// More ticks leave less room: the number shown never asks for more than fits.
const shownExtra = computed(() => Math.min(props.filter.extra, maxExtra(props.filter)))

function toggle (id: number) {
  const f = props.filter
  if (picked(id)) f.picks = f.picks.filter(p => p !== id)
  else if (!full.value) f.picks = [...f.picks, id].sort((a, b) => a - b)
  f.extra = Math.min(f.extra, maxExtra(f))
  f.disabled = false
}

function setExtra (n: number) {
  props.filter.extra = Math.max(0, Math.min(n, maxExtra(props.filter)))
  props.filter.disabled = false
}
</script>

<style module>
.box { margin-bottom: 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm, 3px); background: var(--w-well); }
.head { display: flex; align-items: center; gap: 8px; padding: 3px 8px; border-bottom: 1px solid var(--w-line); }
.tick { display: flex; align-items: center; gap: 6px; color: var(--w-dim); }
.tick.on, .tick:hover { color: var(--w-fg); }
.count { margin-left: auto; font-size: var(--w-fs-xs, .8em); color: var(--w-dim); }
.list { display: grid; padding: 2px 0; }
.row { display: grid; grid-template-columns: 1rem .6rem auto minmax(0, 1fr); align-items: center; gap: 6px; padding: 0 8px; text-align: left; line-height: 1.55; color: var(--w-fg); }
.row:nth-child(odd) { background: rgba(255, 255, 255, .025); }
.row:hover:not(:disabled) { background: rgba(255, 255, 255, .06); }
.row:disabled { opacity: .45; }
.row i { color: var(--w-dim); }
.row.on i, .row.on .name { color: var(--w-accent); }
.gem { width: .5rem; height: .5rem; transform: rotate(45deg); justify-self: center; }
.name { white-space: nowrap; }
.grants { font-size: var(--w-fs-xs, .8em); color: var(--w-dim); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.foot { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 8px; padding: 4px 8px; border-top: 1px solid var(--w-line); }
.label { font-size: var(--w-fs-xs, .8em); color: var(--w-dim); }
.step { display: inline-flex; align-items: center; border: 1px solid var(--w-line-strong, var(--w-line)); border-radius: var(--w-r-sm, 3px); }
.step button { padding: 0 8px; color: var(--w-fg); }
.step button:disabled { opacity: .35; }
.val { min-width: 1.75rem; padding: 0 6px; text-align: center; color: var(--w-accent); border-inline: 1px solid var(--w-line); }
.any { display: flex; align-items: center; gap: 6px; flex-basis: 100%; font-size: var(--w-fs-xs, .8em); color: var(--w-dim); }
.any.on, .any:hover { color: var(--w-fg); }
.any.on i { color: var(--w-accent); }
.off { opacity: .5; }
</style>
