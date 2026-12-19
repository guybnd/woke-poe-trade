<template>
  <!-- The Loot tab (Guy's pick A, 2026-11-27): a rail of loot classes on the
       left, the picked class on the right. Every class shares the one switch
       (Jewels: cluster jewels also have their own price switch). -->
  <div :class="$style.outer" data-loot-tab>
  <!-- All loot (Guy's H1): above the page list and the page, so it reads as
       the one every page follows. The priced page puts its card here. -->
  <div :class="$style.allTop" data-loot-all-top />
  <div :class="$style.wrap">
    <!-- One list for everything that drops (Guy's layout A, 2026-11-28):
         Your rules first, since they win over everything below. -->
    <nav :class="$style.rail" class="w-scroll" aria-label="Loot classes" data-no-item-tip="loot class names, not items">
      <!-- Back to the page you came from (Guy 2026-11-30: from Always on);
           the mouse's back button does the same (FilterEditor). -->
      <WBackLink v-if="trail.length" :to="nameOf(trail[trail.length - 1].sel)" :class="$style.back" :title="`Back to ${nameOf(trail[trail.length - 1].sel)} (mouse back button)`" :aria-label="`Back to ${nameOf(trail[trail.length - 1].sel)}`" data-loot-back @back="goBack" />
      <template v-for="g in GROUPS" :key="g.id">
        <div v-if="g.name" :class="$style.group">{{ g.name }}</div>
        <button v-for="k in g.rows" :key="k.id" type="button" :class="[$style.cls, { [$style.clsOff]: stateOf(k.id) === 'Off' }]" :aria-pressed="k.id === sel" :data-loot-class="k.id" :data-goto-spot="SPOT[k.id]" @click="sel = k.id">
          <WIcon v-if="k.src" :src="k.src" :title="k.name" :fallback="k.fa" />
          <WIcon v-else-if="k.art" :item="k.art" :ns="k.ns" :title="k.name" :fallback="k.fa" />
          <i v-else :class="[k.fa, $style.fa]" aria-hidden="true" />
          <span :class="$style.name">{{ k.name }}</span>
          <span v-if="k.id === 'always' && stateOf(k.id)" :class="$style.state" :title="`${stateOf(k.id)} you set`"><i class="fas fa-user" aria-hidden="true" /> {{ stateOf(k.id) }}</span>
          <span v-else :class="$style.state">{{ stateOf(k.id) }}</span>
        </button>
      </template>
    </nav>
    <OwnRulesPage v-if="sel === 'own'" :store="store" :config="config" :class="$style.main" />
    <AlwaysOnPage v-else-if="sel === 'always'" :store="store" :config="config" :class="$style.main" @open="openAt" />
    <MapsTab v-else-if="poe2 && sel === 'maps'" :config="config" :class="$style.main" />
    <FlasksTab v-else-if="sel === 'charms' || sel === 'lifemana'" :key="sel" :store="store" :config="config" :set="sel" :class="$style.main" />
    <CurrencyTab v-else-if="PRICED.has(sel)" :key="sel" :kind="lootKind" :store="store" :config="config" :focus-item="focusItem" top-to="[data-loot-all-top]" :class="$style.main">
      <template v-if="sel === 'maps'" #extra><MapsTab :config="config" /></template>
      <template v-if="sel === 'jewels' && !poe2" #after><JewelsTab :store="store" :config="config" @open-rule="r => emit('open-rule', r)" @open-unique="openUnique" /></template>
    </CurrencyTab>
    <ChancingTab v-else-if="sel === 'chancing'" :store="store" :config="config" :class="$style.main" />
    <RecipesTab v-else-if="sel === 'recipes'" :store="store" :config="config" :class="$style.main">
      <PresetsTab :store="store" :config="config" :only="RECIPE_PRESETS" />
    </RecipesTab>
    <LevellingTab v-else-if="sel === 'levelling'" :config="config" :store="store" :class="$style.main">
      <PresetsTab :store="store" :config="config" :only="LEVELLING_PRESETS" />
    </LevellingTab>
  </div>
  </div>
</template>

<script setup lang="ts">
import { computed, provide, ref, watch } from 'vue'
import { WIcon } from '../ui'
import WBackLink from '../ui/WBackLink.vue'
import { navStamp } from './nav'
import CurrencyTab from './CurrencyTab.vue'
import MapsTab from './MapsTab.vue'
import FlasksTab from './FlasksTab.vue'
import JewelsTab from './JewelsTab.vue'
import RecipesTab from './RecipesTab.vue'
import LevellingTab from './LevellingTab.vue'
import PresetsTab from './PresetsTab.vue'
import ChancingTab from './ChancingTab.vue'
import OwnRulesPage from './OwnRulesPage.vue'
import AlwaysOnPage from './AlwaysOnPage.vue'
import { alwaysLists, mineCount } from './always-on'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { LootKind } from './currency-weights'
import type { Presets } from './presets'
import { lootFocus } from './loot-focus'
import { migrateLootPresets } from './loot-presets'
import { isPoe2Loot } from './loot-game'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  // Where to open: a rule's tier ("cat:<category>:<item>" from Alt+F, the map
  // floor, a league section, a priced class's own rule), or "own".
  focus?: string | null
}>()
const emit = defineEmits<{
  (e: 'open-rule', r: { type: string, tier: string }): void
}>()

// The classes, in the order Guy picked (round 1 and 2 mockups), each with an
// item's art that stands for it (Guy 2026-11-28: "this needs icons").
type Ns = 'ITEM' | 'UNIQUE' | 'GEM' | 'DIVINATION_CARD'
type ClassId = 'own' | 'always' | 'currency' | 'gold' | 'fragments' | 'cards' | 'league' | 'uniques' | 'chancing' | 'gems' | 'maps' | 'jewels' | 'flasks' | 'charms' | 'lifemana' | 'recipes' | 'levelling'
interface Row { id: ClassId, name: string, art?: string, ns?: Ns, src?: string, fa: string }
const GROUPS_1: ReadonlyArray<{ id: string, name: string, rows: readonly Row[] }> = [
  { id: 'own', name: '', rows: [{ id: 'own', name: 'Your rules', fa: 'fas fa-sliders-h' }, { id: 'always', name: 'Always on', fa: 'fas fa-thumbtack' }] },
  {
    id: 'drops',
    name: 'Currency & drops',
    rows: [
      { id: 'currency', name: 'Currency', art: 'Chaos Orb', ns: 'ITEM', fa: 'fas fa-coins' },
      { id: 'gold', name: 'Gold', src: '/images/gold.png', fa: 'fas fa-coins' },
      { id: 'fragments', name: 'Fragments', art: 'Fragment of the Phoenix', ns: 'ITEM', fa: 'fas fa-puzzle-piece' },
      { id: 'cards', name: 'Divination cards', art: 'The Doctor', ns: 'DIVINATION_CARD', fa: 'fas fa-clone' },
      { id: 'league', name: 'League items', art: 'Expedition Logbook', ns: 'ITEM', fa: 'fas fa-book' }
    ]
  },
  {
    id: 'named',
    name: 'Uniques, gems, maps',
    rows: [
      { id: 'uniques', name: 'Uniques', art: 'Headhunter', ns: 'UNIQUE', fa: 'fas fa-gem' },
      { id: 'chancing', name: 'Chancing bases', art: 'Orb of Chance', ns: 'ITEM', fa: 'fas fa-dice' },
      { id: 'gems', name: 'Gems', art: 'Enlighten Support', ns: 'GEM', fa: 'fas fa-gem' },
      { id: 'maps', name: 'Maps', art: 'Map', ns: 'ITEM', fa: 'fas fa-map' },
      { id: 'jewels', name: 'Jewels', art: 'Large Cluster Jewel', ns: 'ITEM', fa: 'fas fa-circle' }
    ]
  },
  {
    id: 'other',
    name: 'Other',
    rows: [
      { id: 'flasks', name: 'Life & mana flasks', art: 'Divine Life Flask', ns: 'ITEM', fa: 'fas fa-flask' },
      { id: 'recipes', name: 'Recipes', art: 'Chromatic Orb', ns: 'ITEM', fa: 'fas fa-flask' },
      { id: 'levelling', name: 'Levelling & build', art: 'Scroll of Wisdom', ns: 'ITEM', fa: 'fas fa-seedling' }
    ]
  }
]

// PoE 2's pages (own-lists2.ts): PoE 1's layout, PoE 2's own sections, from
// poe.ninja's PoE 2 categories and the game's item classes. Waystones stay
// with the filter's own tier rules (own-base2.ts).
const GROUPS_2: ReadonlyArray<{ id: string, name: string, rows: readonly Row[] }> = [
  GROUPS_1[0],
  {
    id: 'drops',
    name: 'Currency & drops',
    rows: [
      { id: 'currency', name: 'Currency', art: 'Divine Orb', ns: 'ITEM', fa: 'fas fa-coins' },
      { id: 'gold', name: 'Gold', src: '/images/gold.png', fa: 'fas fa-coins' },
      { id: 'fragments', name: 'Fragments', art: 'Simulacrum', ns: 'ITEM', fa: 'fas fa-puzzle-piece' },
      { id: 'league', name: 'Sanctum relics', art: 'Urn Relic', ns: 'ITEM', fa: 'fas fa-book' }
    ]
  },
  {
    id: 'named',
    name: 'Uniques, gems, jewels',
    rows: [
      { id: 'uniques', name: 'Uniques', art: 'Headhunter', ns: 'UNIQUE', fa: 'fas fa-gem' },
      { id: 'chancing', name: 'Chancing bases', art: 'Orb of Chance', ns: 'ITEM', fa: 'fas fa-dice' },
      { id: 'gems', name: 'Uncut gems', art: "Gemcutter's Prism", ns: 'ITEM', fa: 'fas fa-gem' },
      { id: 'jewels', name: 'Jewels', art: 'Timeless Jewel', ns: 'ITEM', fa: 'fas fa-circle' },
      { id: 'maps', name: 'Waystones', fa: 'fas fa-map' }
    ]
  },
  {
    id: 'other',
    name: 'Other',
    rows: [
      // The Gear tab's charm and flask pages, here too (parity table 2026-12-12).
      { id: 'charms', name: 'Charms', fa: 'fas fa-shield-alt' },
      { id: 'lifemana', name: 'Life & mana flasks', fa: 'fas fa-flask' },
      { id: 'levelling', name: 'Levelling & build', art: 'Scroll of Wisdom', ns: 'ITEM', fa: 'fas fa-seedling' }
    ]
  }
]
const poe2 = isPoe2Loot()
const GROUPS = poe2 ? GROUPS_2 : GROUPS_1

// Classes prices decide already: one engine and one switch for both.
const PRICED = new Set<ClassId>(['currency', 'gold', 'fragments', 'cards', 'uniques', 'gems', 'maps', 'jewels', 'league', 'flasks'])
const SPOT: Partial<Record<ClassId, string>> = { always: 'loot-always', gold: 'loot-gold', levelling: 'loot-levelling', flasks: 'loot-flasks' }
// Presets that still mean something, on the page they belong to.
const RECIPE_PRESETS: ReadonlyArray<keyof Presets> = ['chaosRecipe']
const LEVELLING_PRESETS: ReadonlyArray<keyof Presets> = ['msBoots']

function stateOf (id: ClassId): string {
  if (id === 'own') return props.config.rules.length ? String(props.config.rules.length) : ''
  if (id === 'always') return props.config.presets.currency.on && mine.value ? String(mine.value) : ''
  // Only what differs from the start says something (Guy's pick A,
  // WOKEPOET-1093): every class read "On" from the one shared switch.
  if (id === 'chancing') return props.config.presets.chancing.on ? '' : 'Off'
  if (id === 'recipes' || id === 'levelling' || id === 'charms' || id === 'lifemana') return ''
  return (props.config.presets.currency.on || (id === 'jewels' && props.config.presets.clusterPrices.on)) ? '' : 'Off'
}

// The Always on row's count: what you set yourself there.
const mine = computed(() => mineCount(alwaysLists(props.config.presets.currency, props.store.currencyItems.value)))
const sel = ref<ClassId>('currency')
provide('lootOpenAlways', () => { sel.value = 'always'; focusItem.value = null })
const focusItem = ref<string | null>(null)
watch(() => props.focus, f => {
  // Cleared between two jumps to the same row, so the second one scrolls too.
  if (!f) { focusItem.value = null; return }
  if (f === 'own') { sel.value = 'own'; focusItem.value = null; return }
  if (f === 'always') { sel.value = 'always'; focusItem.value = null; return }
  const at = lootFocus(f)
  // Special gear lives on the Gear tab.
  if (!at || at.cls === 'special') return
  sel.value = at.cls
  focusItem.value = at.item
}, { immediate: true })
// A row on Always on opens on its own page.
function openAt (at: { kind: LootKind, item: string | null }) {
  if (!PRICED.has(at.kind as ClassId)) return
  sel.value = at.kind as ClassId
  focusItem.value = at.item
}
// A unique jewel opens on the Uniques page, which owns it (Guy's U1).
function openUnique (name: string) {
  sel.value = 'uniques'
  focusItem.value = name
}
// Where you were, for Back and the mouse's back button: every page change
// but a step back (Guy 2026-11-30: a row on Always on opened its page, and
// the mouse's back button didn't bring Always on back).
const trail = ref<Array<{ sel: ClassId, stamp: number }>>([])
let stepping = false
watch(sel, (now, was) => {
  if (stepping) { stepping = false; return }
  trail.value = [...trail.value.slice(-19), { sel: was, stamp: navStamp() }]
})
const nameOf = (id: ClassId) => GROUPS.flatMap(g => g.rows).find(r => r.id === id)?.name ?? 'Back'
function goBack () {
  const place = trail.value[trail.value.length - 1]
  if (!place) return
  trail.value = trail.value.slice(0, -1)
  focusItem.value = null
  if (place.sel === sel.value) return
  stepping = true
  sel.value = place.sel
}
defineExpose({ lastStep: () => trail.value[trail.value.length - 1]?.stamp ?? 0, back: goBack })
// The presets the Loot tab covers carry over the first time it's on.
watch(() => props.config.presets.currency.on, () => migrateLootPresets(props.config.presets), { immediate: true })
// The priced classes' ids are the engine's kinds.
const lootKind = computed(() => sel.value as LootKind)
</script>

<style module>
.outer { display: flex; flex-direction: column; flex: 1 1 auto; min-height: 0; }
.allTop { flex: none; padding: 6px 6px 0; }
.allTop:empty { display: none; }
.wrap { display: flex; flex: 1 1 auto; min-height: 0; }
.back { align-self: flex-start; padding: 2px 4px 4px; }
.rail {
  flex: 0 0 11rem;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 6px;
  border-right: 1px solid var(--w-line);
}
.cls {
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 4px 7px;
  border: 1px solid transparent;
  border-radius: var(--w-r-sm);
  background: none;
  color: var(--w-text);
  font-size: var(--w-fs-sm);
  text-align: left;
  cursor: pointer;
}
.cls:hover { background: var(--w-panel-2); }
.cls[aria-pressed='true'] { border-color: var(--w-accent); background: var(--w-panel-2); }
.cls:focus-visible { outline: 2px solid var(--w-accent); outline-offset: 1px; }
.group { padding: 8px 7px 2px; font-size: var(--w-fs-xs); color: var(--w-faint); text-transform: uppercase; letter-spacing: 0.06em; }
.fa { width: 18px; text-align: center; color: var(--w-dim); flex: none; }
.name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.state { font-size: var(--w-fs-xs); color: var(--w-dim); }
.clsOff .name { opacity: .55; }
.main { flex: 1 1 auto; min-width: 0; }
</style>
