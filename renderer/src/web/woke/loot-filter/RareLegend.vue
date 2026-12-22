<template>
  <!-- The rare looks legend (Guy 2026-11-29): every look a rare can get,
       drawn from your live look rows and base ranks, and which edge wins. -->
  <div :class="$style.wrap" data-rare-legend>
    <div :class="$style.order" data-rare-legend-order>
      <span v-for="ch in CHANNELS" :key="ch.key" :class="$style.chan">
        <i :class="ch.icon" :title="ch.label" aria-hidden="true" /><b>{{ ch.label }}</b>
        <span :class="$style.key" title="A valuable exotic base (Tink level) beats everything else"><span :class="$style.sw" :style="{ background: (swatch ?? LOOK_SWATCH).exotop }" />{{ LOOK_LABEL.exotop }}</span>
        <template v-for="k in look[ch.key].filter(lookInGame)" :key="k">
          <i class="fas fa-angle-right" :class="$style.gt" aria-hidden="true" />
          <span :class="$style.key" :title="`${LOOK_LABEL[k]}: used when nothing before it applies`">
            <span :class="$style.sw" :style="{ background: (swatch ?? LOOK_SWATCH)[k] }" />{{ LOOK_LABEL[k] }}
          </span>
        </template>
      </span>
    </div>

    <div :class="$style.grid" role="table" aria-label="How rares look">
      <template v-for="sec in sections" :key="sec.key">
        <div :class="$style.head" role="row">
          <span role="columnheader"><i :class="sec.icon" aria-hidden="true" /> {{ sec.label }}</span>
          <span v-for="c in sec.cols" :key="c" role="columnheader" class="w-faint" :class="$style.colName" :title="c">{{ c }}</span>
        </div>
        <div v-for="r in sec.rows" :key="r.key" :class="$style.row" role="row">
          <span role="rowheader" :class="$style.rowName">{{ r.label }}</span>
          <span v-for="(cell, i) in r.cells" :key="i" role="cell" :class="$style.cell" :data-legend-note="cell?.note">
            <span v-if="cell" v-item-tip="{ name: cell.name }" :class="$style.lab">
              <LabelPreview :text="cell.name" :actions="cell.actions" visibility="Show" :default-text="TEXT_OF[cell.rarity]" :extras="false" :scale="0.7" />
              <span v-if="cell.icon" :class="$style.icon" :style="{ color: cell.icon }" aria-hidden="true">⬢</span>
            </span>
            <span v-if="cell?.borrowed" :class="$style.borrow" :title="cell.note" data-no-item-tip="a note on the label beside it"><i class="fas fa-shuffle" aria-hidden="true" /></span>
            <!-- Only where no base has the rank: it paired with "borrowed" and put a dash after every label. -->
            <span v-if="!cell" class="w-faint" title="No base has this rank">–</span>
          </span>
        </div>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { vItemTip } from '../ui'
import LabelPreview from './LabelPreview.vue'
import type { Colour } from './edits'
import { LOOK_LABEL, STEP_NAMES, lookInGame, weightLook } from './weights'
import type { BaseRow, LookChannel, LookKey, RankKey, Step, WeightItem } from './weights'
import { baseFacts } from './base-facts'
import { itemOf } from './weight-samples'
import { LOOK_SWATCH } from './look-swatch'

const props = defineProps<{
  look: Record<LookChannel, readonly LookKey[]>
  bases: readonly BaseRow[]
  // The Looks rows' swatches (the Weights tab's); grey without them.
  swatch?: Partial<Record<LookKey, string>>
}>()

const CHANNELS: Array<{ key: LookChannel, label: string, icon: string }> = [
  { key: 'border', label: 'Edge', icon: 'far fa-square' },
  { key: 'bg', label: 'Ground', icon: 'fas fa-square' },
  { key: 'text', label: 'Text', icon: 'fas fa-font' }
]
const TEXT_OF: Record<string, Colour> = { Rare: [255, 255, 119, 255], Magic: [136, 136, 255, 255], Normal: [200, 200, 200, 255] }
const ICON_CSS: Record<string, string> = { Green: '#4fc24a', Purple: '#a05ae6', Red: '#e33', Yellow: '#f2d33c', Cyan: '#35d0e0', Blue: '#3a7bff', Pink: '#f06aa8' }
const RANKS: RankKey[] = ['x1', 'x2', 'r1', 'r2', 'r3', 'r0', 'rj']
const RANK_NAME: Record<RankKey, string> = { x1: 'Exotic top', x2: 'Exotic', r1: 'Rank 1', r2: 'Rank 2', r3: 'Rank 3', r0: 'No rank', rj: 'Don’t care' }
// The tab's own step names (its ruler and pile).
const STEPS = STEP_NAMES.slice(1) as readonly string[]
type Rarity = 'Rare' | 'Magic' | 'Normal'
interface Cell { name: string, actions: ReturnType<typeof weightLook>, rarity: Rarity, icon: string | null, note: string, borrowed?: boolean }

// Bases a map can drop and the app knows (as the test drops pick them).
const usable = computed(() => props.bases.filter(b => b.cls && !b.old && baseFacts(b.name)))
// The class with a base at the most ranks (body armours, usually), so a row
// reads one kind of item; a rank it has none of borrows from another class.
const cls = computed(() => {
  const by = new Map<string, Set<RankKey>>()
  for (const b of usable.value) if (b.cls) (by.get(b.cls) ?? by.set(b.cls, new Set()).get(b.cls)!).add(b.rank)
  return [...by].sort((a, b) => b[1].size - a[1].size)[0]?.[0] ?? null
})
function baseOf (rank: RankKey): { row: BaseRow, borrowed: boolean } | null {
  const own = usable.value.find(b => b.cls === cls.value && b.rank === rank)
  if (own) return { row: own, borrowed: false }
  const any = usable.value.find(b => b.rank === rank)
  return any ? { row: any, borrowed: true } : null
}
function cell (row: BaseRow, rest: Partial<WeightItem>, step: Step, note: string, borrowed = false): Cell {
  const rarity = (rest.rarity ?? 'Rare') as Rarity
  const it = itemOf(row, { rarity, tier: rarity === 'Normal' ? 0 : 1, itemLevel: 84, ...rest })
  const actions = weightLook(it, props.look, step)
  const ic = actions.find(a => a.key === 'MinimapIcon')
  return { name: row.name, actions, rarity, icon: ic ? ICON_CSS[ic.args[1]] ?? null : null, note, borrowed }
}
const sample = computed(() => (baseOf('r2') ?? baseOf('r1') ?? baseOf('r3') ?? baseOf('r0'))?.row ?? null)

// Each border mark, one at a time, on a plain rank 2 rare at Decent.
const MARKS: Partial<Record<LookKey, Partial<WeightItem>>> = {
  qual: { quality: 30 },
  synth: { synthesised: true },
  fract: { fractured: true },
  xsock: { extraSocket: true },
  infl: { influenced: true },
  eld: { eldritch: true },
  abyss: { abyssal: true },
  ench: { enchanted: true },
  l6: { links: 6 },
  cruc: { crucible: true },
  strand: { strands: 80 },
  l5: { links: 5 },
  fated: { fated: true },
  mirr: { mirrored: true },
  corr: { corruption: 'plain' },
  tier: { tier: 5 },
  i86: { itemLevel: 86 }
}

const sections = computed(() => {
  const s = sample.value
  if (!s) return []
  const rankRows = (['Rare', 'Magic', 'Normal'] as Rarity[]).map(rarity => ({
    key: `rank-${rarity}`,
    label: rarity === 'Normal' ? 'White' : rarity,
    cells: RANKS.map(k => {
      const b = baseOf(k)
      return b ? cell(b.row, { rarity }, 2, `${RANK_NAME[k]}: no ${cls.value ?? 'base'} has this rank, so another class`, b.borrowed) : null
    })
  }))
  const top = baseOf('x1')
  const stepRows = [
    { key: 'steps', label: 'Rank 2', cells: [1, 2, 3, 4].map(st => cell(s, {}, st as Step, `${STEPS[st - 1]} step`)) },
    ...(top ? [{ key: 'top', label: 'Exotic top', cells: [1, 2, 3, 4].map(st => cell(top.row, {}, st as Step, `${STEPS[st - 1]} step: Tink's red icon and beam`)) }] : [])
  ]
  const markRows = [...props.look.border, ...props.look.bg, ...props.look.text]
    .filter(k => MARKS[k] && lookInGame(k))
    .map(k => ({ key: `mark-${k}`, label: LOOK_LABEL[k], cells: [cell(s, MARKS[k]!, 3, `${LOOK_LABEL[k]} at ${STEPS[2]}`)] }))
  const tierRows = [{ key: 'tiers', label: 'Rank 2', cells: [1, 2, 3, 4, 5].map(t => cell(s, { tier: t }, 2, `Drop tier ${t}`)) }]
  return [
    { key: 'ranks', label: 'Base rank', icon: 'fas fa-shield-halved', cols: RANKS.map(k => RANK_NAME[k]), rows: rankRows },
    { key: 'steps', label: 'Score step', icon: 'fas fa-signal', cols: STEPS, rows: stepRows },
    { key: 'tiers', label: 'Drop tier', icon: 'fas fa-layer-group', cols: ['T1', 'T2', 'T3', 'T4', 'T5'], rows: tierRows },
    { key: 'marks', label: 'Marks', icon: 'fas fa-star', cols: [STEPS[2]], rows: markRows }
  ]
})
</script>

<style module>
.wrap { display: flex; flex-direction: column; gap: 8px; padding: 6px 0; }
.order { display: flex; flex-direction: column; gap: 4px; font-size: var(--w-fs-xs); }
.chan { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; }
.chan > b { margin-right: 4px; }
.gt { opacity: 0.5; font-size: 0.8em; }
.key { display: inline-flex; align-items: center; gap: 3px; padding: 0 4px; border-radius: var(--w-r-sm); background: rgba(255, 255, 255, 0.05); }
.sw { width: 9px; height: 9px; border-radius: 2px; display: inline-block; }
/* The look columns give way in a narrow window (the Gear tab beside its drops
   rail): a name ends in "…" (its item tooltip has it whole) instead of the
   right-hand columns going off behind a sideways scrollbar. */
.grid { display: grid; grid-template-columns: max-content repeat(7, minmax(0, max-content)); gap: 4px 8px; align-items: center; font-size: var(--w-fs-xs); }
.head, .row { display: contents; }
.head > span { padding-top: 6px; }
.head > span:first-child, .rowName { grid-column: 1; }
.head > span:first-child { font-weight: 600; }
.rowName { color: var(--w-dim); }
.colName { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.cell { display: inline-flex; align-items: center; min-width: 0; }
.lab { display: inline-flex; align-items: center; gap: 3px; min-width: 0; }
.icon, .borrow { flex: none; }
.icon { font-size: 0.9em; }
.borrow { margin-left: 3px; font-size: 0.8em; opacity: 0.6; }
</style>
