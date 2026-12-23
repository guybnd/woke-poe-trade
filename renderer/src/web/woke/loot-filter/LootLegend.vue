<template>
  <!-- One legend for everything (Guy 2026-11-29, idea 7): each class's
       sections from Small to Tink with their map icon, from your own Loot
       settings; Rare gear has its own legend. -->
  <div :class="$style.wrap" data-loot-legend>
    <div :class="$style.tabs" role="tablist">
      <button v-for="k in KINDS" :key="k.id" type="button" role="tab" :aria-selected="kind === k.id" :class="[$style.tab, { [$style.on]: kind === k.id }]" :data-legend-kind="k.id" @click="kind = k.id">
        <i :style="{ color: k.colour }" aria-hidden="true">{{ k.glyph }}</i> {{ k.name }}
      </button>
    </div>
    <RareLegend v-if="kind === 'rares'" :look="config.presets.weights.look" :bases="bases" />
    <div v-if="rarityNote" :class="$style.note" data-legend-rarity-note>Text: each item's own rarity colour, <b style="color: #c8c8c8">white</b>, <b style="color: #8888ff">magic</b>, <b style="color: #ffff77">rare</b>, <b style="color: #af6025">unique</b>; shown here in the usual one.</div>
    <div v-if="kind !== 'rares'" :class="$style.grid" role="table" data-no-item-tip="section names, not items" :aria-label="`How ${kindName} look`">
      <div :class="$style.row" role="row">
        <span role="columnheader" />
        <span v-for="s in STEPS" :key="s" role="columnheader" class="w-faint">{{ CSTEP_NAMES[s] }}</span>
      </div>
      <div v-for="cat in cats" :key="cat.id" :class="$style.row" role="row" :data-legend-cat="cat.id">
        <span role="rowheader" :class="$style.name">{{ cat.name }}</span>
        <span v-for="s in STEPS" :key="s" role="cell" :class="$style.cell">
          <LabelPreview :text="cat.name" :actions="[]" :style-override="currencyFullLook(s, cat.id, config.presets.currency)" visibility="Show" :extras="false" :scale="0.6" />
          <i v-if="iconOf(s, cat.id)" :style="{ color: iconOf(s, cat.id)!.colour }" :title="iconOf(s, cat.id)!.name" aria-hidden="true">{{ iconOf(s, cat.id)!.glyph }}</i>
        </span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from 'vue'
import LabelPreview from './LabelPreview.vue'
import RareLegend from './RareLegend.vue'
import { ALL_CATEGORIES, kindOf } from './loot-sections'
import { CLASS_ICON, currencyFullLook, rarityTextOn } from './loot-looks'
import { CSTEP_NAMES } from './currency-settings'
import type { CStep } from './currency-settings'
import type { LootKind } from './loot-sections'
import { filterBases } from './weights'
import { poeColour, shapeGlyph } from './colours'
import { sectionInGame } from './loot-game'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'

// `start`: the class to open on (a Loot page's Legend link).
const props = defineProps<{ config: LootFilterWidget, store: LootFilterStore, start?: string | null }>()

type Kind = LootKind | 'rares'
const NAMES: Array<[Kind, string]> = [['currency', 'Currency'], ['uniques', 'Uniques'], ['cards', 'Cards'], ['fragments', 'Fragments'], ['gems', 'Gems'], ['jewels', 'Jewels'], ['maps', 'Maps'], ['special', 'Special gear'], ['rares', 'Rare gear'], ['league', 'League'], ['flasks', 'Flasks'], ['gold', 'Gold']]
const KINDS = NAMES.map(([id, name]) => {
  const ic = id === 'rares' ? { color: 'Green', shape: 'Hexagon' } : id === 'gold' ? { color: 'Yellow', shape: 'Cross' } : id === 'maps' ? { color: 'White', shape: 'Square' } : CLASS_ICON[id]
  return { id, name, glyph: ic ? shapeGlyph(ic.shape) : '', colour: ic ? poeColour(ic.color) : 'inherit' }
})
const kind = ref<Kind>((NAMES.some(n => n[0] === props.start) ? props.start : 'currency') as Kind)
const rarityNote = computed(() => kind.value !== 'rares' && cats.value.some(c => rarityTextOn(1, c.id, props.config.presets.currency)))
const kindName = computed(() => NAMES.find(n => n[0] === kind.value)?.[1] ?? '')
const STEPS: CStep[] = [1, 2, 3, 4, 5]
const cats = computed(() => ALL_CATEGORIES.filter(c => kindOf(c.id) === kind.value && sectionInGame(c.id, kind.value)))
function iconOf (s: CStep, cat: string) {
  const ic = currencyFullLook(s, cat, props.config.presets.currency).icon
  return ic ? { glyph: shapeGlyph(ic.shape), colour: poeColour(ic.color), name: `${ic.color} ${ic.shape}` } : null
}
const bases = computed(() => {
  if (props.store.weightBases.value.length) return props.store.weightBases.value
  const doc = props.store.doc.value
  return doc ? filterBases(doc, props.config.presets.weights.ranks, props.config.presets.weights.extra) : []
})
</script>

<style module>
.wrap { display: flex; flex-direction: column; gap: 8px; }
.tabs { display: flex; flex-wrap: wrap; gap: 4px; }
.tab { font-size: var(--w-fs-xs); padding: 2px 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); color: var(--w-dim); background: var(--w-panel-2); }
.tab i { font-style: normal; }
.on { color: var(--w-accent); border-color: var(--w-accent); }
.grid { display: grid; grid-template-columns: max-content repeat(5, max-content); gap: 4px 10px; align-items: center; overflow-x: auto; font-size: var(--w-fs-xs); }
.row { display: contents; }
.name { color: var(--w-dim); }
.note { font-size: var(--w-fs-xs); color: var(--w-dim); }
.cell { display: inline-flex; align-items: center; gap: 3px; }
.cell i { font-style: normal; }
</style>
