<template>
  <div :class="$style.box" data-mageblood-lookup data-goto-spot="mageblood-lookup" data-no-item-tip="Mage's Legacies, not items: each flask shows its legacy and effect on hover">
    <div :class="$style.head">
      <button type="button" :class="$style.fold" :aria-expanded="open" data-mb-fold
        :title="open ? 'Fold the lookup to one line' : 'Open the lookup to change the legacies'"
        @click="open = !open">
        <i :class="open ? 'fas fa-caret-down' : 'fas fa-caret-right'" />
      </button>
      <button type="button" role="checkbox" :aria-checked="!filter.disabled" data-mb-on
        :class="[$style.tick, { [$style.on]: !filter.disabled }]"
        title="Search by the legacies below. Off, the search ignores legacies."
        @click="filter.disabled = !filter.disabled">
        <i :class="filter.disabled ? 'far fa-square' : 'fas fa-check-square'" />
        <span>Mage's Legacies</span>
      </button>
      <button v-if="!open" type="button" :class="[$style.summary, { [$style.off]: filter.disabled }]" data-mb-summary
        title="Open the lookup to change the legacies" @click="open = true">
        <span v-for="l of pickedLegacies" :key="l.id" :class="$style.pick">
          <img :src="flask(l.name)" alt="" :class="$style.mini">{{ l.name }}
        </span>
        <span v-if="!pickedLegacies.length" :class="$style.none">No legacies ticked</span>
        <span v-if="shownExtra" :class="$style.extraTag">+{{ shownExtra }} {{ anyOn ? 'any' : 'extra' }}</span>
      </button>
      <span :class="$style.count">{{ filter.picks.length }}/{{ LEGACY_SLOTS }}</span>
    </div>
    <template v-if="open">
      <div :class="[$style.grid, { [$style.off]: filter.disabled }]">
        <button v-for="l of LEGACIES" :key="l.id" type="button" role="checkbox" :aria-checked="picked(l.id)" :data-legacy="l.id"
          :class="[$style.tile, { [$style.on]: picked(l.id) }]"
          :disabled="!picked(l.id) && full"
          :title="`Legacy of ${l.name}: ${l.grants}.${!picked(l.id) && full ? ' A belt has 4 legacies: untick one first.' : ''}`"
          :aria-label="`Legacy of ${l.name}`"
          @click="toggle(l.id)">
          <img :src="flask(l.name)" alt="" :class="$style.art">
          <i v-if="picked(l.id)" :class="['fas fa-check', $style.mark]" />
        </button>
        <div :class="[$style.copies, { [$style.anyTile]: anyOn }]" data-mb-extra
          title="Extra copies on the belt. - and + set how many; click the words below them, or right-click the tile, to switch between copies of your picks and copies of any legacy."
          @contextmenu.prevent="filter.picks.length && toggleAny()">
          <span :class="$style.step">
            <button type="button" aria-label="Fewer extra copies" :disabled="shownExtra <= 0" @click="setExtra(shownExtra - 1)"><i class="fas fa-minus" /></button>
            <span :class="$style.val">+{{ shownExtra }}</span>
            <button type="button" aria-label="More extra copies" :disabled="shownExtra >= maxExtra(filter)" @click="setExtra(shownExtra + 1)"><i class="fas fa-plus" /></button>
          </span>
          <button type="button" :aria-pressed="anyOn" :disabled="!filter.picks.length" data-mb-any :class="$style.mode" @click="toggleAny">
            {{ anyOn ? 'any legacy' : 'your picks' }} <i class="fas fa-right-left" />
          </button>
        </div>
      </div>
      <div :class="[$style.line, { [$style.off]: filter.disabled }]" data-mb-line>{{ describe }}</div>
    </template>
  </div>
</template>

<script setup lang="ts">
// PoE 2's Mageblood lookup in the price check (mageblood.ts has the search).
// Guy's picks, 21 Dec 2026: opens folded to one line of the picks (fold B),
// open it's a 5 by 3 grid of PoE 1 flask art (each legacy is named after a
// flask) whose last tile holds the extra copies and the "copies of any
// legacy" switch (view E). Hover a flask for its legacy and grant.
import { computed, ref, watch } from 'vue'
import type { MagebloodFilter } from '../interfaces'
import { LEGACIES, LEGACY_SLOTS, maxExtra } from './mageblood'

const props = defineProps<{ filter: MagebloodFilter }>()

// Each new check opens folded.
const open = ref(false)
watch(() => props.filter, () => { open.value = false })

const flask = (name: string) => `/images/legacy/${name.toLowerCase()}.png`

// No ticks search copies of any legacy (mageblood.ts), so the switch shows that.
const anyOn = computed(() => props.filter.copiesOf === 'any' || !props.filter.picks.length)
const picked = (id: number) => props.filter.picks.includes(id)
const pickedLegacies = computed(() => LEGACIES.filter(l => picked(l.id)))
const full = computed(() => props.filter.picks.length >= LEGACY_SLOTS)
// More ticks leave less room: the number shown never asks for more than fits.
const shownExtra = computed(() => Math.min(props.filter.extra, maxExtra(props.filter)))

// The search in words, under the grid.
const describe = computed(() => {
  const names = pickedLegacies.value.map(l => l.name).join(', ')
  const n = shownExtra.value
  const copies = n ? `${n} extra ${n === 1 ? 'copy' : 'copies'}` : ''
  if (!names) return n ? `Any legacies with ${copies}` : 'Any legacies: tick the ones you want'
  if (!n) return names
  return `${names} + ${copies} ${anyOn.value ? 'of any legacy' : 'of them'}`
})

function toggle (id: number) {
  const f = props.filter
  if (picked(id)) f.picks = f.picks.filter(p => p !== id)
  else if (!full.value) f.picks = [...f.picks, id].sort((a, b) => a - b)
  f.disabled = false
}

function setExtra (n: number) {
  props.filter.extra = Math.max(0, Math.min(n, maxExtra(props.filter)))
  props.filter.disabled = false
}

function toggleAny () {
  props.filter.copiesOf = anyOn.value ? 'picks' : 'any'
  props.filter.disabled = false
}
</script>

<style module>
.box { margin-bottom: 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm, 3px); background: var(--w-well); }
.head { display: flex; align-items: center; gap: 6px; padding: 3px 8px; min-width: 0; }
.box:has(.grid) .head { border-bottom: 1px solid var(--w-line); }
.fold { width: 1rem; color: var(--w-dim); flex: none; }
.fold:hover { color: var(--w-fg); }
.tick { display: flex; align-items: center; gap: 6px; color: var(--w-dim); flex: none; white-space: nowrap; }
.tick.on, .tick:hover { color: var(--w-fg); }
.summary { display: flex; align-items: center; gap: 8px; min-width: 0; overflow: hidden; white-space: nowrap; color: var(--w-accent); font-size: var(--w-fs-xs, .8em); }
.pick { display: inline-flex; align-items: center; gap: 2px; }
.mini { height: 1.1rem; width: .55rem; object-fit: contain; }
.none { color: var(--w-dim); }
.extraTag { border: 1px dashed var(--w-line-strong, var(--w-line)); padding: 0 4px; border-radius: var(--w-r-sm, 3px); }
.count { margin-left: auto; font-size: var(--w-fs-xs, .8em); color: var(--w-dim); flex: none; }
.grid { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 3px; padding: 5px 8px 3px; }
.tile { position: relative; height: 2.6rem; display: grid; place-items: center; border: 1px solid var(--w-line); border-radius: var(--w-r-sm, 3px); background: rgba(0, 0, 0, .25); }
.tile:hover:not(:disabled) { border-color: var(--w-dim); }
.tile:disabled { opacity: .4; }
.tile.on { border-color: var(--w-accent); background: color-mix(in srgb, var(--w-accent) 16%, transparent); }
.art { height: 2.2rem; width: 1.1rem; object-fit: contain; pointer-events: none; }
.mark { position: absolute; top: 2px; right: 2px; font-size: .55em; padding: 1px; border-radius: 2px; background: var(--w-accent); color: #111; }
.copies { display: grid; place-items: center; align-content: center; gap: 1px; height: 2.6rem; border: 1px dashed var(--w-line-strong, var(--w-line)); border-radius: var(--w-r-sm, 3px); }
.copies.anyTile { border-style: solid; border-color: var(--w-accent); }
.step { display: inline-flex; align-items: center; gap: 2px; }
.step button { padding: 0 3px; font-size: .65em; color: var(--w-dim); }
.step button:hover:not(:disabled) { color: var(--w-fg); }
.step button:disabled { opacity: .3; }
.val { min-width: 1.5rem; text-align: center; color: var(--w-accent); font-weight: 600; }
.mode { font-size: var(--w-fs-xs, .75em); color: var(--w-dim); white-space: nowrap; }
.mode:hover { color: var(--w-fg); }
.line { padding: 0 8px 4px; font-size: var(--w-fs-xs, .8em); color: var(--w-accent); }
.off { opacity: .5; }
</style>
