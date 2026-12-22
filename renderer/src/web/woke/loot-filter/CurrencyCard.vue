<template>
  <!-- Alt+F on an item the Loot tab prices (Guy's Final M4, 2026-11-28):
       first what a change covers (the rule path: click the section to go up
       a level, the item to come back; All loot only on the Loot tab) and
       Show it (By price estimate / Always show / Always hide); then where it
       lands, its price (click to type your own), the ruler (drag the needle
       for the bias), why, every unique the base can be, and what decides. -->
  <div v-if="it" ref="cardEl" :class="$style.card" tabindex="-1" :data-currency-card="it.name">
    <!-- Guy's layout A (2026-11-30): the rule path, every level, a dot where
         one is Custom; then the row's own line: Show it, the label, where it
         lands, the price. -->
    <div :class="$style.crumb" role="group" aria-label="What your changes cover" data-currency-card-rule>
      <span :class="[$style.cr, $style.ro]" title="All loot: its steps and Strictness change on the Loot tab" data-currency-card-level="all"><i class="fas fa-lock" aria-hidden="true" /> All loot</span>
      <!-- A page and section of one name (Uniques › Uniques) read once (Guy 2026-12-16). -->
      <template v-if="pageName !== catName || pageCustom">
      <span class="w-faint">›</span>
      <span :class="[$style.cr, $style.ro]" :title="`${pageName}: its steps change on the Loot tab${pageCustom ? ' (Custom)' : ''}`" data-currency-card-level="page">{{ pageName }}<i v-if="pageCustom" :class="$style.dot" aria-label="Custom" /></span>
      </template>
      <span class="w-faint">›</span>
      <button type="button" :class="[$style.cr, { [$style.on]: level === 'sec' }]" :aria-pressed="level === 'sec'" :title="`Change every item in ${catName}${secCustom ? ' (Custom)' : ''}`" data-currency-card-level="sec" @click="level = 'sec'">{{ catName }}<i v-if="secCustom" :class="$style.dot" aria-label="Custom" /></button>
      <span class="w-faint">›</span>
      <button type="button" :class="[$style.cr, { [$style.on]: level === 'item' }]" :aria-pressed="level === 'item'" :title="`Change just ${it.name}${itemCustom ? ' (Custom)' : ''}`" data-currency-card-level="item" data-no-item-tip="the item the player is checking, which they are hovering in game" @click="level = 'item'">{{ it.name }}<i v-if="itemCustom" :class="$style.dot" aria-label="Custom" /></button>
      <WInfo :text="LEVEL_HELP" />
    </div>

    <div :class="$style.verdict">
      <StateChip :model-value="chipValue" :options="chipOptions" title="Show it" :dflt="level === 'sec' ? sectionMode({ catMode: {} }, it.cat) : 'auto'" data-currency-card-mode :data-currency-card-at="atStep" @update:model-value="pickChip" />
      <WInfo :text="MODE_HELP" />
      <!-- The label parts pop up on hover of the label or its answer only. -->
      <span :class="$style.head" tabindex="0" data-parts-hover data-currency-card-head>
        <LabelPreview :text="stackN > 1 ? `${stackN}x ${it.name}` : it.name" :actions="[]" :style-override="currencyFullLook(shown === 0 ? 1 : shown, it.cat, cfg, { conds: it.conds, name: it.name, hidden: shown === 0 })" :visibility="shown === 0 ? 'Hide' : 'Show'" :extras="false" :scale="0.6" />
        <span :class="[$style.big, shown === 0 && verdict !== 'Faint' ? $style.down : $style.up]" data-currency-card-now>
          <button type="button" :class="$style.why" :title="verdictTip" data-currency-card-verdict :data-why="whyLine" :data-decides="decides" @click="emit('open-tab', it.cat, it.name)">{{ verdict }}</button>
          <WInfo v-if="allHides" :text="ALL_HELP" />
        </span>
        <LabelParts v-if="cardParts.length" :parts="cardParts" />
      </span>
      <span class="grow" />
      <span :class="$style.price" data-currency-card-price>
        <WPrice v-if="fixed != null" :chaos="null" none="No price: a filter can't see which implicit or mods a jewel has, so it shows at a set step" />
        <template v-else-if="typing">
          <input ref="priceEl" v-model="priceDraft" type="number" min="0" step="any" :class="$style.priceIn" :aria-label="`Your price, in ${({ c: 'chaos', ex: 'exalts', div: 'divines' })[openedUnit]}`" data-currency-card-price-in
            @keydown.enter.prevent="savePrice" @keydown.esc.prevent="typing = false" @blur="savePrice">{{ openedUnit }}
        </template>
        <template v-else>
          <button type="button" :class="$style.priceBtn" title="Click to type your own price" data-currency-card-price-edit @click="editPrice"><WPrice v-if="raw?.none && edit.price == null" :chaos="null" /><template v-else>~{{ chaosText(base, itemName) }} {{ it.uniques?.length ? 'avg' : 'each' }}</template> <i class="fas fa-pen" aria-hidden="true" /></button>
          <small class="w-faint">{{ priceFrom }}</small>
          <button v-if="edit.price != null" type="button" :class="$style.link" data-currency-card-price-reset @click="put({ price: undefined })">↺ {{ raw?.est ? 'guess' : 'poe.ninja' }}</button>
        </template>
        <WInfo :text="PRICE_HELP" />
      </span>
    </div>

    <div v-if="mode !== 'off' && !normalMap" :class="$style.ruler" data-currency-card-ruler>
      <LootRuler ref="rulerEl" :segs="segs" :joins="joins" :needles="needles" :ghost="ghostAt" :drag="canDrag"
        :bar-attrs="{ 'data-currency-card-bar': '', onPointerdown: dragStart, onPointermove: dragMove, onPointerup: dragEnd, onPointercancel: dragCancel }" />
      <WInfo :class="$style.rulerInfo" :text="RULER_HELP" />
    </div>
    <!-- The flags (Guy 2026-11-30): an icon each, lit when set, the sentence
         on hover; the same on the Loot row editor. -->
    <div :class="$style.under" data-currency-card-flags>
        <button v-if="LV_KINDS.has(kindOf(it.cat))" type="button" :class="[$style.flag, { [$style.flagOn]: !!lvCurrencyOf(cfg, it.name) }]" :aria-pressed="!!lvCurrencyOf(cfg, it.name)"
          :title="`Levelling: ${it.name} shows as at least ${lvStep() === 1 ? 'Small' : 'Normal'} below maps${lvCurrencyOf(cfg, it.name) ? '' : ' (off: click to set)'}`" aria-label="Levelling" data-currency-card-levelling
          @click="setLvCurrency(cfg, it.name, !lvCurrencyOf(cfg, it.name))"><i class="fas fa-seedling" aria-hidden="true" /></button>
        <button v-if="(it.full ?? 1) > 1" type="button" :class="[$style.flag, { [$style.flagOn]: floorN > 1 }]" :aria-pressed="floorN > 1"
          :title="floorN > 1 ? `Always shows from ${floorN}: a stack this big shows as at least Small` : 'Stack floor: off. Click to always show it from a stack size'" aria-label="Stack floor" data-currency-card-floor-flag
          @click="floorMenu"><i class="fas fa-layer-group" aria-hidden="true" /><template v-if="floorN > 1">{{ floorN.toLocaleString() }}+</template></button>
        <button v-if="kindOf(it.cat) === 'cards'" type="button" :class="[$style.flag, { [$style.flagOn]: !!edit.min }]" :aria-pressed="!!edit.min"
          :title="`Collecting: every stack shows as at least Normal${edit.min ? '' : ' (off: click to set)'}`" aria-label="Collecting" data-currency-card-collect
          @click="toggleCollect"><i class="fas fa-star" aria-hidden="true" /></button>
        <button v-if="!(normalMap && level === 'sec')" type="button" :class="[$style.flag, { [$style.flagOn]: level === 'sec' ? !!secLook : !!edit.look }]" :aria-expanded="lookOpen"
          :title="level === 'sec' ? (secLook ? `Custom look: ${catName} has its own look. Click to change it` : `Custom look: ${catName} looks like its steps. Click to give it its own`) : edit.look ? `Custom look: ${it.name} has its own look. Click to change it` : `Custom look: ${it.name} looks like its step. Click to give it its own`" aria-label="Custom look" data-currency-card-look
          @click="lookOpen = !lookOpen"><i class="fas fa-palette" aria-hidden="true" /></button>
        <WInfo :text="FLAGS_HELP" />
        <span class="grow" />
        <button v-if="inRow" type="button" class="w-icon-btn" :disabled="!Object.keys(edit).length" title="Let the price decide again: clears your Show it, price, price bias, stack floor and look" aria-label="Let the price decide again"
          data-currency-row-reset @click="setEdit(null)"><i class="fas fa-undo" aria-hidden="true" /></button>
        <span v-if="canSwap && mode !== 'off'" :class="$style.swap" role="group" aria-label="Which pile the card shows" title="Which pile the card shows: the one you hovered, or one of it. The other stays as a faint needle" data-currency-card-follow>
          <button type="button" :aria-pressed="follow === 'pile'" data-currency-card-follow-pile @click="follow = 'pile'"><i class="fas fa-layer-group" aria-hidden="true" /> {{ props.stack }}</button>
          <button type="button" :aria-pressed="follow === 'one'" data-currency-card-follow-one @click="follow = 'one'">1</button>
        </span>
        <span class="grow" />
        <span v-if="biasOn" :class="[$style.pb, { [$style.pbOn]: livePct !== 100 }]" :title="biasTip" data-currency-card-bias>
          &#8596; Price bias <b data-currency-card-pct>{{ livePct }}%</b>
          <button v-if="livePct !== 100" type="button" :class="$style.link" aria-label="Price bias back to 100%" title="Back to 100%" data-currency-card-bias-reset @click="commitPct(100)"><i class="fas fa-undo" aria-hidden="true" /></button>
        </span>
        <WInfo v-if="biasOn" :text="BIAS_HELP" />
    </div>
    <LookBox v-if="lookOpen && level === 'item'" :base="stepLookNow" :look="edit.look" :text="it.name" :scope="`${it.name} only`" back-to="its step's look"
      @patch="p => put({ look: { ...edit.look, ...p } })" @reset="put({ look: undefined })" />
    <!-- The section's own look (Guy 2026-11-30): every item in it that has no
         look of its own follows it, Small to Big. -->
    <LookBox v-else-if="lookOpen && !normalMap" :base="secBaseLook" :after="secAfterLook" :look="secLook ?? undefined" :text="it.name" :scope="`every item in ${catName}`" back-to="the section's steps"
      data-currency-card-sec-look @patch="setSecLook" @reset="setSecLook(null)" />

    <CanBeList v-if="canBe.length" :rows="canBe" @not-avg="n => cfg.notAvg = toggleNotAvg(cfg, n)" @boss-in="n => cfg.bossIn = toggleBossIn(cfg, n)" />

    <div v-if="sizeLine" class="text-xs w-dim" data-currency-card-size>{{ sizeLine }}</div>
    <div v-if="floorLine" class="text-xs w-dim" data-currency-card-floor>{{ floorLine }}</div>
    <!-- A normal map: its Show it (the whole of Normal maps) and the tier slider. -->
    <div v-if="normalMap" :class="$style.line" data-currency-card-map-modes>
      <span class="w-dim">Normal maps</span>
      <StateChip :model-value="cfg.mapNormal ?? 'tier'" :options="NORMAL_MAP_MODES" title="Normal maps" dflt="tier" data-currency-card-map-mode @update:model-value="setMapNormal" />
      <WInfo :text="NORMAL_MAP_HELP" />
    </div>
    <MapTierSlider v-if="normalMap" :from="cfg.mapFrom" :tier="normalMapTier(it.name)" :disabled="cfg.mapNormal != null" @set="n => cfg.mapFrom = n" />
  </div>
  <div v-else class="flex items-center gap-2 text-xs w-dim" data-currency-card-place>
    <span class="grow">{{ placeLine }}</span>
    <WButton v-if="openTier" size="sm" data-currency-card-open @click="emit('open-rule', openTier)">Open</WButton>
  </div>
</template>

<script setup lang="ts">
import { lootFromShown, lootIn, lootPriceText, lootUnit } from './loot-game'
import type { LootLabel } from './loot-game'
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import CanBeList from './CanBeList.vue'
import { canBeRows } from './can-be'
import type { CanBe } from './can-be'
import { WButton, WInfo, WPrice, openMenu } from '../ui'
import LabelPreview from './LabelPreview.vue'
import LootRuler from './LootRuler.vue'
import type { RulerJoin, RulerNeedle } from './LootRuler.vue'
import { scaleOf, tilesOf } from './price-scale'
import type { RulerSeg } from './price-scale'
import LabelParts from './LabelParts.vue'
import type { LabelPart } from './LabelParts.vue'
import { poeColour, shapeGlyph } from './colours'
import { MODE_WORDS, SECTION_MODES } from './section-modes'
import StateChip from './StateChip.vue'
import type { ChipOption } from './StateChip.vue'
import LookBox from './LookBox.vue'
import { NORMAL_MAP_CAT, NORMAL_MAP_MODES, normalMapTier } from './map-classes'
import MapTierSlider from './MapTierSlider.vue'
import { CSTEP_NAMES, ALL_CATEGORIES, kindOf, rarityTextOn, CURRENCY_TYPE, currencyFullLook, currencyItems, faintOn, fixedOf, forcedHidden, minStack, offSteps, pileWorth, rowForBase, scaled, sectionMode, startCapped, startShows, sizeCutNow, slotWeight, stacksFor, stepOfPile, stepStarts, stepStartsRaw, withEdit } from './currency-weights'
import { withHold } from './step-hold'
import { clusterPricesFor } from './cluster-ninja'
import { openText, priceAfterEdit } from './price-edit'
import { BIAS_MAX, BIAS_MIN, toggleBossIn, toggleNotAvg } from './currency-settings'
import { lvCurrencyOf, lvStep, setLvCurrency } from './levelling'
import { DEFAULT_BG, DEFAULT_TEXT } from './edits'
import type { StylePatch } from './edits'
import { cssColour } from './label-style'
import { cardFacts, loadCardFacts } from './card-facts'
import { loadOwnTables, ownTables } from './own-lists'
import { gemLinesOf } from './gem-classes'
import { LEAGUE_SECTIONS } from './league-classes'
import { gemItemFor, itemFor, lootFocus, notItsRarity } from './loot-focus'
import { evalCondition } from './match'
import type { ItemFacts } from './item-facts'
import type { CStep, CurrencyItem, ItemEdit, SectionMode } from './currency-weights'
import type { FilterCondition } from './parse'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
// Normal maps' Show it help (kept in this file: help-format reads it here).
const NORMAL_MAP_HELP = `Normal maps' Show it:
- **From tier**: the tier slider decides (Loot › Maps).
- **By price estimate**: each tier by its price; the slider is greyed.
- **Always show** / **Always hide**: every tier.
- A tier row set to Always show or Always hide wins over all of these.`

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  name: string
  stack: number
  // A gem's level, quality and corruption: which of its poe.ninja bands it is.
  gem?: { level: number, quality: number, corrupted: boolean } | null
  // The rule that caught it (a gem's band rule says which band it is).
  rule?: FilterCondition[] | null
  // That rule's tier and comment: which Loot tab rule it is (the Maps
  // slider, a League section, a gem floor, a unique special).
  tier?: string | null
  note?: string | null
  // The item itself: finds a row named for its kind, not its base (gold by
  // pile size, a special map, a blighted tier).
  facts?: ItemFacts | null
  // The Loot tab's row editor (Guy's L1, 2026-11-30): the same body, opened
  // under its row. The row is given; the answer follows one of it and the
  // bright needle is a full stack.
  row?: CurrencyItem | null
  inRow?: boolean
}>()
// The item's category and the name its row has on the Loot tab.
// `uniques`: the card lists what the base can be, so the card above drops its own list.
const emit = defineEmits<{ 'open-tab': [cat: string, name: string], 'open-rule': [tier: string], 'place': [p: { cat: string, catName: string, name: string } | null], 'uniques': [listed: boolean], 'row': [has: boolean] }>()

// Show it is one dropdown chip (Guy's M2, 2026-11-30): By price estimate,
// Always show, Always hide, as on the Loot tab; on the item, Always show at a
// step you pick too ("Always show · Big").
const chipOptions = computed<ChipOption[]>(() => level.value !== 'item' ? SECTION_MODES : [
  ...SECTION_MODES,
  ...([1, 2, 3, 4, 5] as const).map(n => ({ value: `always:${n}`, label: `Always show · ${CSTEP_NAMES[n]}`, desc: `Always looks ${CSTEP_NAMES[n]}, whatever the price.`, icon: 'fas fa-eye', dot: stepCss(n).background }))
])
const chipValue = computed(() => level.value === 'item' && mode.value === 'always' && atStep.value !== 'price' ? `always:${atStep.value}` : levelMode.value)
// After a pick, focus goes back to the card so its keys (Ctrl + Z) work:
// the chip keeps its own keys to itself.
const cardEl = ref<HTMLElement | null>(null)
function pickChip (v: string) {
  if (!v.startsWith('always:')) setLevelMode(v)
  else {
    if (mode.value !== 'always') setMode('always')
    setAt(v.slice(7))
  }
  setTimeout(() => cardEl.value?.focus({ preventScroll: true }), 0)
}
const MODE_HELP = `What this level does with the item:
- **By price estimate**: its price picks the step on the ruler.
- **Always show**: at least Small, whatever the price, or at a step you pick.
- **Always hide**: never shows in maps.`
const LEVEL_HELP = `The rule path: All loot › page › section › item. The highlighted level is what your changes cover; a dot marks a level that is Custom.
- Click the section to change every item in it, and the item to come back down.
- Loot (All loot: its steps and Strictness) changes only on the Loot tab.`
const BIAS_HELP = `Price bias: drag the needle on the ruler, and the item counts as that price, so it shows louder or quieter.
- The % is how far above or below its real price that is (20% to 300%). 100% is none.
- It applies to the highlighted step of the rule path. The item's and its section's biases add up.`
const PRICE_HELP = `The price the filter uses: poe.ninja's, yours if you set one, or a guess when nobody lists it.
- A stack counts for more than one, up to a full stack.
- Click it to type your own; ↺ goes back.
- The bias changes what it counts as.`
const ALL_HELP = computed(() => pileStep.value !== 0
  ? `Its worth lands on a step ${offWho.value} turns off. Turn that step on in the Loot tab, or set this item to Always show.`
  : 'Its worth is under Small. Raise its price or bias, lower the steps in the Loot tab, or set this item to Always show.')
const cfg = computed(() => props.config.presets.currency)
// Kinds the levelling floor covers (levelling.ts): the main currency compile.
const LV_KINDS = new Set(['currency', 'fragments', 'cards'])
const eff = computed(() => scaled(props.store.liveCurrency.value, props.store.doc.value?.strictness ?? null))
// The item as the filter lists it, with poe.ninja's price (none of yours).
const raw = computed<CurrencyItem | null>(() => {
  if (props.row) return props.row
  const doc = props.store.doc.value
  const lookup = props.store.prices.lootLookup.value
  if (!doc || !lookup) return null
  loadCardFacts()
  loadOwnTables()
  const all = withHold(currencyItems({ ...doc, blocks: doc.blocks.filter(b => b.type !== CURRENCY_TYPE) }, lookup, {}, cardFacts.value, props.gem ? gemLinesOf(props.store.prices.items.value) : null, ownTables.value, clusterPricesFor(props.store.prices.currentLeague.value)), props.store.stepHold.value, props.store.prices.doubt)
  if (!props.gem) {
    const hit = itemFor(all, props.name, props.rule)
    const row = (hit && !wrongRarity(hit) ? hit : null) ?? rowFor(all) ?? null
    return row && props.facts?.baseType ? rowForBase(row, props.facts.baseType, cfg.value) : row
  }
  return gemItemFor(all, props.name, props.gem, props.rule)
})
const wrongRarity = (i: CurrencyItem) => notItsRarity(i, props.facts?.rarity)
// A row whose BaseTypes and conditions fit the item; the priciest first, as
// the rules go loudest first.
function rowFor (all: CurrencyItem[]): CurrencyItem | undefined {
  const f = props.facts
  if (!f) return undefined
  return all
    // A row for a whole class (Sanctum research, charts) has no BaseTypes.
    .filter(i => !wrongRarity(i) && (i.bts?.length === 0 ? i.cls === f.itemClass : (i.bts ?? [i.bt ?? i.name]).includes(props.name)) && (i.conds ?? []).every(x => evalCondition(x, f) !== false))
    .sort((a, b) => b.chaos - a.chaos)[0]
}
// The row's name on the Loot tab ("Arc 20/20" for a gem band).
const itemName = computed(() => raw.value?.name ?? props.name)
const edit = computed<ItemEdit>(() => cfg.value.items[itemName.value] ?? {})
const it = computed(() => raw.value && withEdit(raw.value, edit.value))
const base = computed(() => edit.value.price ?? raw.value?.chaos ?? 0)
// The level the card changes (Guy's M4): this item, or its whole section,
// picked on the rule path.
const level = ref<'item' | 'sec'>('item')
const itemPct = computed(() => Math.round((edit.value.mult ?? 1) * 100))
const secPct = computed(() => cfg.value.bias[it.value?.cat ?? ''] ?? 100)
const ownRuler = computed(() => !!cfg.value.rulers[it.value?.cat ?? ''])
const dragItem = ref<number | null>(null)
const dragSec = ref<number | null>(null)
const dragging = computed(() => dragItem.value != null || dragSec.value != null)
// What the price counts for: the item's bias, and while the section's drags,
// the change from where its steps are now (a bias moves them the other way).
const liveMult = computed(() => (dragItem.value ?? itemPct.value) / 100 * (dragSec.value != null ? dragSec.value / secPct.value : 1))
// The layer that decides this item (the Decides line): the item when it has
// its own say, else its section when that has, else All loot.
const layer = computed(() => {
  const cat = it.value?.cat ?? ''
  const e = edit.value
  if (e.mult != null || e.price != null || e.look || e.step != null || mode.value === 'always' || e.min) return 'item'
  const c = cfg.value
  if (c.catMode[cat] != null || sectionMode(c, cat) !== 'auto' || c.rulers[cat] || c.bias[cat] != null || c.offBy[cat] != null) return 'sec'
  return 'all'
})

const catName = computed(() => ALL_CATEGORIES.find(x => x.id === it.value?.cat)?.name ?? 'Other')
// Tells the card above which section and row this is (its Go to rule and
// rule name follow it).
const SECTION_NAMES: Record<string, string> = { gemexc: 'Exceptional gems', gemawk: 'Awakened gems', gemtrans: 'Transfigured gems', gemvaal: 'Vaal gems', gemsup: 'Supports', gemskill: 'Skill gems' }
// A gem section's own Always / Hide rule has no row: its section still is the place.
const secRule = computed(() => /: (gem[a-z]+), (always|off)\b/.exec(props.note ?? ''))
watch(() => !!it.value, v => emit('row', v), { immediate: true })
onBeforeUnmount(() => emit('row', false))
watch(() => it.value ? [it.value.cat, catName.value, it.value.name] as const : secRule.value ? [secRule.value[1], SECTION_NAMES[secRule.value[1]] ?? secRule.value[1], props.name] as const : null,
  p => emit('place', p ? { cat: p[0], catName: p[1], name: p[2] } : null), { immediate: true })
onBeforeUnmount(() => emit('place', null))

// Its section's mode, its default included (boss-only uniques, Exceptional
// gems: Always), as the Loot tab shows it.
const secMode = computed(() => it.value ? sectionMode(cfg.value, it.value.cat) : 'auto')
function setSecMode (v: string) {
  const cat = it.value?.cat
  if (!cat) return
  const next = Object.fromEntries(Object.entries(cfg.value.catMode).filter(([k]) => k !== cat))
  // Kept when it differs from the section's default, so By price sticks on an Always-by-default section.
  if (v !== sectionMode({ catMode: {} }, cat)) next[cat] = v as SectionMode
  cfg.value.catMode = next
}
// A jewel row's fixed step (no price) reads as Always, or Off for step 0.
const fixed = computed(() => it.value ? fixedOf(it.value, edit.value, secMode.value as SectionMode) : undefined)
// A step set by hand (1 to 5) is Always show at that step (Guy 2026-11-28:
// the step chips sit under Always show, not in the fold).
const mode = computed(() => edit.value.step === 0 || fixed.value === 0 ? 'off' : (edit.value.supply === 1 && edit.value.step == null) || (edit.value.step ?? 0) > 0 || fixed.value != null ? 'always' : 'auto')
// Always show at: its price's step (at least Small), or a step you pick.
const atStep = computed(() => (edit.value.step ?? 0) > 0 ? String(edit.value.step) : 'price')
function stepCss (n: CStep) {
  const look = currencyFullLook(n, it.value?.cat ?? '', cfg.value, { conds: it.value?.conds, name: it.value?.name })
  const border = look.border ? cssColour(look.border) : 'transparent'
  return { color: cssColour(look.text ?? DEFAULT_TEXT), background: cssColour(look.background ?? DEFAULT_BG), boxShadow: `inset 0 0 0 1px ${border}`, textShadow: 'none' }
}
function setAt (v: string) {
  if (v !== 'price') put({ step: Number(v) as CStep, supply: undefined, priced: undefined })
  else if (it.value?.fixed != null && secMode.value !== 'auto') put({ step: undefined, supply: undefined, priced: undefined })
  else put({ step: undefined, supply: 1, priced: undefined })
}
const stacks = computed(() => it.value ? stacksFor(it.value, eff.value) : [null, null, null, null, null])
const off = computed(() => it.value ? offSteps(it.value, eff.value) : [])
// The pile the card follows (Guy's U1, 2026-11-30): the filter judges the
// pile, so the one you hovered; 12 | 1 swaps to one of it. The other is a
// faint needle.
const follow = ref<'pile' | 'one'>(props.inRow ? 'one' : 'pile')
const stackN = computed(() => follow.value === 'one' ? 1 : props.stack)
const now = computed<CStep>(() => stepOfPile(stacks.value, stackN.value, off.value))
const starts = computed(() => stepStarts(eff.value, it.value?.cat ?? ''))
// The size cut in force (Strict and up, or set on): a big base counts for
// less, so the card's steps and the filter's agree (a 2x2 unique at 5c
// counted 3.75c, hid with Normal off, and Can be said Decent).
const cut = computed(() => it.value && edit.value.step == null && fixed.value == null ? sizeCutNow(it.value, eff.value) : 1)
const sizeLine = computed(() => cut.value < 1 ? `Size cut: a ${it.value?.size} base counts ${Math.round(cut.value * 100)}% of its price while the size cut is on (Loot › Size cut).` : '')
// Who turns a step off for this item: its section, its page, or All loot.
// The Loot pages' own names (CurrencyTab's KIND_NAME).
const PAGE_NAMES: Record<string, string> = { currency: 'Currency', gold: 'Gold', fragments: 'Fragments', cards: 'Divination cards', uniques: 'Uniques', gems: 'Gems', maps: 'Special maps', jewels: 'Jewels', league: 'League items', special: 'Special gear', flasks: 'Life and mana flasks' }
const offWho = computed(() => {
  const c = it.value?.cat ?? ''
  if (cfg.value.offBy[c]) return catName.value
  const k = kindOf(c)
  return cfg.value.offBy[k] ? PAGE_NAMES[k] ?? 'All loot' : 'All loot'
})

// Rules the Loot tab writes that aren't an item's price step (Guy's picks
// alt-f-hides and alt-f-floors, 2026-11-28): say which one caught it.
const floorLine = computed(() => {
  const note = props.note ?? ''
  // A normal map shows by the Maps slider (Guy's P1), not its price.
  const sec = /: (gem[a-z]+), (always|off)\b/.exec(note)
  if (sec) return sec[2] === 'always' ? `Shown: ${SECTION_NAMES[sec[1]] ?? sec[1]} is set to Always show, which also shows gems poe.ninja doesn't list.` : `Hidden: ${SECTION_NAMES[sec[1]] ?? sec[1]} is set to Always hide.`
  if (/20% quality$/.test(note)) return 'Shown at Small by the 20% quality floor: a Gemcutter\'s Prism at the vendor.'
  return ''
})
const placeLine = computed(() => {
  const t = props.tier ?? ''
  if (t === 'mapfloor') {
    const from = cfg.value.mapFrom
    const mt = props.facts?.mapTier
    if (from > 16) return 'Maps: every normal map hides. Special maps still show.'
    if (mt != null && mt >= from) return `Maps: normal maps show from tier ${from}, so this tier ${mt} map shows.`
    return mt != null ? `Maps: normal maps show from tier ${from}, so this tier ${mt} map hides.` : `Maps: shown from tier ${from}. Lower normal maps hide.`
  }
  const league = LEAGUE_SECTIONS.find(x => x.id === t)
  if (league) return `League: ${league.name} is set to Always hide.`
  const rec = /: recipe: (.+)$/.exec(props.note ?? '')
  if (rec) return `Recipes: ${rec[1]} shows at this step in maps (Loot › Recipes).`
  if (t.startsWith('u-')) return `Uniques: NeverSink's ${t.slice(2)} rule, kept above the priced uniques.`
  return floorLine.value || 'The Loot tab writes this rule; open it to see its items.'
})

// Where Open goes: the rule's own section, or Recipes for a recipe rule.
const openTier = computed(() => /: recipe: /.test(props.note ?? '') ? 'recipes' : secRule.value ? `cat:${secRule.value[1]}:${props.name}` : props.tier && lootFocus(props.tier) ? props.tier : null)

// Per slot: under Small's price times its slots, nothing shows.
const slotFloor = computed(() => eff.value.slotV === 1 && it.value && it.value.type !== 'gold' ? starts.value[0] * slotWeight(it.value) : 0)
// The step a worth gets by price alone (a step turned off hides it).
function stepAt (v: number): CStep {
  if (v < slotFloor.value) return 0
  for (let s = 5; s >= 1; s--) if (v >= starts.value[s - 1]) return off.value.includes(s) ? 0 : s as CStep
  return 0
}
// What this pile counts for, with the bias being dragged.
const liveWorth = computed(() => {
  const i = it.value
  if (!i) return 0
  const cut = sizeCutNow(i, eff.value)
  return pileWorth({ chaos: base.value * liveMult.value * cut, full: i.full }, pile.value, eff.value.from[1])
})
// Drops never stack past a full stack; a stash pile can, and the rules
// count it as a full stack.
const pile = computed(() => Math.max(1, Math.min(stackN.value, it.value?.full ?? 1)))
const twoPiles = computed(() => stackable.value && props.stack > 1)
const canSwap = computed(() => twoPiles.value && !props.inRow)
const stackable = computed(() => (it.value?.full ?? 1) > 1 && edit.value.step == null)
// While the bias drags, the step its price would get; else what the rules give it.
const shown = computed<CStep>(() => dragging.value && mode.value === 'auto' && secMode.value !== 'off' && edit.value.step == null ? stepAt(liveWorth.value) : now.value)
// What each part of the label says (Guy 2026-11-29, idea 9): the step and
// price, the section on the edge, the text and the map icon.
const cardParts = computed<LabelPart[]>(() => {
  const i = it.value
  if (!i) return []
  if (shown.value === 0) return [{ key: 'ground', text: 'Hidden', tip: 'It hides at this stack' }]
  const look = currencyFullLook(shown.value, i.cat, cfg.value, { conds: i.conds, name: i.name })
  const step = CSTEP_NAMES[shown.value]
  const price = raw.value?.none && edit.value.price == null ? 'no price' : `${chaosText(base.value, itemName.value)}${pile.value > 1 ? ` × ${pile.value}` : ''}`
  const rarity = rarityTextOn(shown.value, i.cat, cfg.value) && !edit.value.look?.text
  const out: LabelPart[] = [
    { key: 'ground', text: `${step} · ${price}`, colour: look.background ? cssColour(look.background) : undefined, tip: `Box and size: the ${step} step, from its price` },
    { key: 'edge', text: catName.value, colour: look.border ? cssColour(look.border) : undefined, tip: `Edge: the ${catName.value} section` },
    { key: 'text', text: rarity ? 'its rarity' : catName.value, colour: look.text ? cssColour(look.text) : undefined, tip: rarity ? 'Text: the item’s own rarity colour (white, magic, rare, unique)' : `Text: the ${catName.value} colour` }
  ]
  if (look.icon) out.push({ key: 'icon', text: `${look.icon.color} ${look.icon.shape.toLowerCase()}`, glyph: shapeGlyph(look.icon.shape), colour: poeColour(look.icon.color), tip: `Map icon: ${look.icon.color} ${look.icon.shape}` })
  return out
})

interface Row { step: CStep, at: number, off: boolean, from: number | null, css: Record<string, string> }
// The pile a step starts at while the bias drags, never under the slot floor.
function liveFrom (live: { chaos: number, full: number }, at: number): number | null {
  const n = minStack(live, at, eff.value.from[1])
  if (!slotFloor.value || n == null) return n
  const f = minStack(live, slotFloor.value, eff.value.from[1])
  return f == null ? null : Math.max(n, f)
}
const rows = computed<Row[]>(() => {
  const i = it.value
  if (!i) return []
  // The stack each step starts at; while the bias drags, at the dragged price.
  const live = dragging.value ? { chaos: base.value * liveMult.value * sizeCutNow(i, eff.value), full: i.full } : null
  return ([1, 2, 3, 4, 5] as CStep[]).map(s => {
    const look = currencyFullLook(s, i.cat, cfg.value, { conds: i.conds, name: i.name })
    return {
      step: s,
      at: starts.value[s - 1],
      off: off.value.includes(s),
      from: live ? liveFrom(live, starts.value[s - 1]) : stacks.value[s - 1],
      css: { color: cssColour(look.text ?? DEFAULT_TEXT), background: cssColour(look.background ?? DEFAULT_BG), borderColor: look.border ? cssColour(look.border) : 'transparent' }
    }
  })
})
// The one ruler (Guy's R1): each step as wide as its price range, in its
// label look, the prices under the joins.
const sc = computed(() => scaleOf(starts.value))
// Every step in one tile, left to right, no gaps (Guy 2026-11-30): Faint,
// the steps Strictness squeezes out side by side under the line, then the
// steps that show; prices map onto the tiles (price-scale.ts tilesOf).
const rulerEl = ref<{ barEl: HTMLElement | null } | null>(null)
const barW = ref(420)
let barRo: ResizeObserver | null = null
watch(() => rulerEl.value?.barEl, el => {
  barRo?.disconnect()
  if (!el || typeof ResizeObserver === 'undefined') return
  barRo = new ResizeObserver(() => { if (el.clientWidth) barW.value = el.clientWidth })
  barRo.observe(el)
})
onBeforeUnmount(() => barRo?.disconnect())
const stepName = (s: number) => s === 0 ? 'Faint' : CSTEP_NAMES[s]
// Each step's own price: a squeezed one keeps the width it would have had
// (Small's own price is the line before Strictness).
const ownStarts = computed(() => {
  const cat = it.value?.cat ?? ''
  const raw = stepStartsRaw(eff.value, cat)
  return [Math.min(stepStarts(cfg.value, cat)[0], raw[1]), ...raw.slice(1)]
})
const tl = computed(() => tilesOf(starts.value, {
  width: barW.value,
  lo: sc.value.lo,
  hi: sc.value.hi,
  own: ownStarts.value,
  // Tags float over the track: a stretch only needs room for its price.
  minPx: (s, g) => !g && s >= 1 && s <= 4 ? 40 : 4
}))
const segs = computed<RulerSeg[]>(() => {
  const r = rows.value
  const i = it.value
  if (!r.length || !i) return []
  const faint = isFaint.value
  const raw = stepStartsRaw(eff.value, i.cat)
  const st = starts.value
  return tl.value.tiles.map((t): RulerSeg => {
    const name = stepName(t.step)
    if (t.step === 0) return { key: 0, a: t.a, b: t.b, name, css: {}, zone: true, off: !faint, title: faint ? `Faint: under Small (${chaosText(st[0])}), see-through` : `Under Small (${chaosText(st[0])}): hidden` }
    if (t.ghost) {
      const under = t.step === 1 || raw[t.step - 1] < st[0]
      return { key: 10 + t.step, a: t.a, b: t.b, name, ghost: true, lightEdge: t.step === 1, css: r[t.step - 1].css, title: under ? `${CSTEP_NAMES[t.step]}: off at this Strictness` : `${CSTEP_NAMES[t.step]}: starts at the same price as the next step` }
    }
    const x = r[t.step - 1]
    return { key: t.step, a: t.a, b: t.b, name, css: x.css, off: x.off, lightEdge: t.step === 1, cur: t.step === shown.value, title: `${CSTEP_NAMES[t.step]} from ${chaosText(x.at)}${x.off ? ', turned off' : ''}` }
  })
})
// One price per join: the line, then each step that shows.
const joins = computed<RulerJoin[]>(() => {
  if (!rows.value.length) return []
  return tl.value.joins.map(j => {
    const r = rows.value[j.step - 1]
    return {
      x: j.x,
      text: chaosText(j.value),
      sub: stackable.value && !r.off && r.from != null && r.from > 1 ? `${r.from}+` : undefined,
      struck: r.off,
      cur: r.step === shown.value,
      title: `${CSTEP_NAMES[r.step]} from ${chaosText(j.value)}${r.off ? ', turned off' : stackable.value ? (r.from == null ? ': no stack reaches it' : r.from > 1 ? `: a stack of ${r.from} or more` : ': any stack') : ''}`
    }
  })
})
// Where the worth sits on the ruler, in %. None when its step is set by hand.
const markAt = computed(() => edit.value.step != null || !it.value ? null : tl.value.x(liveWorth.value))
// The other pile (one, or the one you hovered), with the same bias: a faint needle.
const otherN = computed(() => follow.value === 'one' ? Math.min(props.stack, it.value?.full ?? 1) : 1)
const otherWorth = computed(() => {
  const i = it.value
  if (!i) return 0
  return pileWorth({ chaos: base.value * liveMult.value * sizeCutNow(i, eff.value), full: i.full }, otherN.value, eff.value.from[1])
})
// The needles' tags (Guy 2026-11-30): the item's own icon and the count,
// then the chaos icon and the price; no words.
const needles = computed<RulerNeedle[]>(() => {
  if (markAt.value == null) return []
  const name = it.value?.bt ?? it.value?.name
  const avg = !stackable.value && !!it.value?.uniques?.length
  const main: RulerNeedle = { x: markAt.value, item: name, count: stackable.value ? stackN.value : undefined, price: priceText(liveWorth.value), coin: coinOf(liveWorth.value), avg }
  if (!twoPiles.value) return [main]
  const other: RulerNeedle = { x: tl.value.x(otherWorth.value), item: name, count: follow.value === 'one' ? props.stack : 1, price: priceText(otherWorth.value), coin: coinOf(otherWorth.value), dim: true }
  // On the Loot row the full stack is the bright one.
  return props.inRow ? [{ ...main, dim: true }, { ...other, dim: false }] : [other, main]
})
// A price without its unit (the needle's icon says it, coinOf).
const priceText = (v: number) => chaosText(v, itemName.value).replace(/ ?(c|ex|div)$/, '')
const coinOf = (v: number) => ({ c: 'chaos', ex: 'exalted', div: 'divine' } as const)[lootUnit(v, itemName.value)]
// A price bias leaves a dashed mark where the pile sits at 100%.
const ghostAt = computed(() => {
  const i = it.value
  if (markAt.value == null || !i || Math.abs(liveMult.value - 1) < 1e-9) return null
  return tl.value.x(pileWorth({ chaos: base.value * sizeCutNow(i, eff.value), full: i.full }, pile.value, eff.value.from[1]))
})
// The rule path's levels and which are Custom (a dot).
const PAGE_NAME: Record<string, string> = { currency: 'Currency', gold: 'Gold', fragments: 'Fragments', cards: 'Divination cards', uniques: 'Uniques', gems: 'Gems', maps: 'Maps', jewels: 'Jewels', league: 'League items', special: 'Special gear', flasks: 'Flasks' }
const pageName = computed(() => PAGE_NAME[kindOf(it.value?.cat ?? '')] ?? 'Loot')
const pageCustom = computed(() => {
  const k = kindOf(it.value?.cat ?? '')
  return !!cfg.value.offBy[k]?.length || !!cfg.value.rulers?.[k]
})
const secCustom = computed(() => {
  const c = it.value?.cat ?? ''
  return secMode.value !== sectionMode({ catMode: {} }, c) || cfg.value.bias[c] != null || !!cfg.value.offBy[c]?.length || !!ownRuler.value || !!cfg.value.cats[c]
})
const itemCustom = computed(() => Object.keys(edit.value).length > 0)
const biasTip = computed(() => `Price bias: ${level.value === 'item' ? it.value?.name : `every item in ${catName.value}`} counts at ${livePct.value}% of its price${livePct.value === 100 ? '' : ' (Custom)'}. Drag the needle to change it`)
// The answer: where it lands. Why is the line under the ruler.
const isFaint = computed(() => !!it.value && faintOn(startCapped(props.store.liveCurrency.value, props.store.doc.value?.strictness ?? null), props.store.doc.value?.strictness ?? null) && !forcedHidden(it.value, cfg.value))
const secHides = computed(() => secMode.value === 'off' && stacks.value.every(k => k == null))
// A normal map row (Guy's P1): it follows the Maps slider.
const normalMap = computed(() => it.value?.cat === NORMAL_MAP_CAT)
function setMapNormal (v: string) {
  if (v === 'auto' || v === 'always' || v === 'off') cfg.value.mapNormal = v
  else delete cfg.value.mapNormal
}
const verdict = computed(() => {
  const s = shown.value
  if (normalMap.value) return s !== 0 ? 'Shows' : 'Hidden'
  if (mode.value === 'off' || secHides.value) return 'Hidden'
  if (s !== 0) return `Shows · ${CSTEP_NAMES[s]}`
  return pileStep.value === 0 && isFaint.value ? 'Faint' : 'Hidden'
})
// The step its worth reaches, turned off or not.
function rawStepAt (v: number): CStep {
  for (let s = 5; s >= 1; s--) if (v >= starts.value[s - 1]) return s as CStep
  return 0
}
const pileStep = computed<CStep>(() => dragging.value ? rawStepAt(liveWorth.value) : stepOfPile(stacks.value, stackN.value))
const names = (xs: number[]) => xs.map(n => CSTEP_NAMES[n]).join(xs.length === 2 ? ' and ' : ', ')
const biased = computed(() => liveMult.value !== 1 || secPct.value !== 100)
// Why it lands where it does, terse (Guy 2026-11-29: no wordy lines; it's
// the verdict's hover now, with what sets it).
const whyLine = computed(() => {
  const i = it.value
  if (!i) return ''
  if (mode.value === 'off') return 'Always hide'
  if (secHides.value) return `${catName.value}: Always hide`
  const s = shown.value
  if (fixed.value != null) return s ? `Set step: ${CSTEP_NAMES[s]} (no price can judge it)` : ''
  if (edit.value.step != null) return s ? `Set to ${CSTEP_NAMES[s]}` : ''
  const w = `Counts ${chaosText(liveWorth.value)}${[biased.value ? 'bias' : '', cut.value < 1 ? `${it.value?.size} size cut` : ''].filter(Boolean).map((x, n) => n ? ` and ${x}` : ` with ${x}`).join('')}`
  if (s !== 0 && (rawStepAt(liveWorth.value) === 0 || off.value.includes(rawStepAt(liveWorth.value))) && startShows(i, eff.value)) return `League start: at least ${CSTEP_NAMES[s]}`
  if (s !== 0) return rawStepAt(liveWorth.value) === 0 || off.value.includes(rawStepAt(liveWorth.value)) ? `Always show: at least ${CSTEP_NAMES[s]}` : `${w} → ${CSTEP_NAMES[s]}`
  const p = pileStep.value
  if (p !== 0) return `${w} → ${CSTEP_NAMES[p]}, which ${offWho.value} turns off`
  return `${w}, under Small (${chaosText(starts.value[0])})${isFaint.value ? ': faint' : ''}`
})
// What decides it (the gold line): the item's own say, its section's, or All loot.
const decides = computed(() => {
  const i = it.value
  if (!i) return ''
  const e = edit.value
  if (layer.value === 'item') {
    const bits = [mode.value === 'always' && e.supply === 1 ? 'Always show' : '', e.price != null ? `your ${chaosText(e.price)} price` : '', e.mult != null ? `your ${itemPct.value}% bias` : '',
      e.step != null && e.step !== 0 ? `set to ${CSTEP_NAMES[e.step]}` : '', e.step === 0 ? 'Always hide' : '', e.min ? 'Collecting' : '', e.supply != null && e.supply > 1 ? `always from a stack of ${e.supply}` : '', e.look ? 'a custom look' : '']
    return `${i.name} (${bits.filter(Boolean).join(', ') || 'your settings'})`
  }
  if (layer.value === 'sec') {
    const c = cfg.value
    const offBy = c.offBy[i.cat] ?? []
    const bits = [secMode.value !== 'auto' ? MODE_WORDS[secMode.value as keyof typeof MODE_WORDS] : '', ownRuler.value ? 'custom step prices' : '', c.bias[i.cat] != null ? `a ${secPct.value}% bias` : '', offBy.length ? `${names(offBy)} off` : '']
    return `${catName.value} (${bits.filter(Boolean).join(', ') || 'custom settings'})`
  }
  const offs = off.value.filter(x => x > 0)
  return shown.value === 0 && offs.length ? `${offWho.value} (${names(offs)} off)` : 'All loot'
})
// What the rule path's level shows on Show it: its own say, or (the item)
// its section's while it has none.
// All loot hides it: "Hidden" says why on hover and opens the Loot tab
// (Guy 2026-11-28: no separate All loot line).
const verdictTip = computed(() => `${whyLine.value ? `${whyLine.value}. ` : ''}Set by ${decides.value}. Click to open it on the Loot tab.`)
const allHides = computed(() => layer.value === 'all' && shown.value === 0 && verdict.value === 'Hidden')
const levelMode = computed(() => level.value === 'sec' || (mode.value === 'auto' && !edit.value.priced) ? secMode.value : mode.value)
function setLevelMode (v: string) {
  if (level.value === 'sec') setSecMode(v)
  else setMode(v)
}
const priceFrom = computed(() => {
  if (edit.value.price != null) return 'yours'
  const n = it.value?.uniques?.filter(u => u.counted).length ?? 0
  if (n) return `of ${n} unique${n === 1 ? '' : 's'}`
  return raw.value?.none ? 'not on poe.ninja' : raw.value?.why ? 'base price' : raw.value?.est ? 'a guess' : 'poe.ninja'
})
// Your own price, typed where the price is (Guy 2026-11-28).
const typing = ref(false)
const priceDraft = ref('')
const priceEl = ref<HTMLInputElement | null>(null)
let opened = ''
// The unit the box opened in (PoE 2 with Chaos: exalts under 1c).
const openedUnit = ref<LootLabel>('c')
function editPrice () {
  // Typed in the player's unit; kept in chaos (loot-game.ts).
  openedUnit.value = lootUnit(base.value, itemName.value)
  priceDraft.value = opened = openText(lootIn(base.value, openedUnit.value))
  typing.value = true
  nextTick(() => { priceEl.value?.focus(); priceEl.value?.select() })
}
function savePrice () {
  if (!typing.value) return
  typing.value = false
  const ninja = raw.value?.chaos
  const next = priceAfterEdit(opened, priceDraft.value, ninja == null ? ninja : Number(openText(lootIn(ninja, openedUnit.value))))
  if (next !== 'keep') put({ price: next == null ? undefined : lootFromShown(next, openedUnit.value) })
}

// The bias, set by dragging the needle (Guy's M4): for the item, or its
// section when the rule path is on it. 20% to 300%, in 5s, on release.
const biasOn = computed(() => markAt.value != null && fixed.value == null && edit.value.step == null && secMode.value !== 'off' &&
  (level.value === 'item' ? mode.value === 'auto' : !ownRuler.value))
const canDrag = biasOn
const livePct = computed(() => level.value === 'item' ? dragItem.value ?? itemPct.value : dragSec.value ?? secPct.value)
// The worth at a spot on the ruler: markAt the other way round.
const worthAt = (p: number) => tl.value.v(p)
const held = ref(false)
// A drag moves by how far the pointer goes, never to it (Guy 2026-11-30: a
// drag started on the faint needle made the bright one jump there). The
// bias scales both piles alike, so the needle you grabbed follows the
// pointer and the other moves with it.
let dragFrom: { pct: number, v: number, n: number, w: number } | null = null
function pointerWorth (e: PointerEvent): number | null {
  const el = rulerEl.value?.barEl
  if (!el) return null
  const box = el.getBoundingClientRect()
  if (!box.width) return null
  return worthAt((e.clientX - box.left) / box.width * 100)
}
// A pile of n at a bias of pct (the level being dragged): a stack's worth
// isn't straight in its price (stackPow), so the bias is solved for.
function worthAtPct (pct: number, n: number): number {
  const i = it.value
  if (!i) return 0
  const m = level.value === 'item' ? pct / 100 * (dragSec.value != null ? dragSec.value / secPct.value : 1) : itemPct.value / 100 * pct / secPct.value
  return pileWorth({ chaos: base.value * m * sizeCutNow(i, eff.value), full: i.full }, n, eff.value.from[1])
}
function pctFor (target: number, n: number): number {
  let lo = BIAS_MIN
  let hi = BIAS_MAX
  for (let k = 0; k < 30; k++) {
    const mid = (lo + hi) / 2
    if (worthAtPct(mid, n) < target) lo = mid
    else hi = mid
  }
  return Math.round((lo + hi) / 2 / 5) * 5
}
function dragAt (e: PointerEvent) {
  const v = pointerWorth(e)
  if (!dragFrom || v == null || !(dragFrom.v > 0)) return
  const pct = Math.min(BIAS_MAX, Math.max(BIAS_MIN, pctFor(dragFrom.w * v / dragFrom.v, dragFrom.n)))
  if (level.value === 'item') dragItem.value = pct
  else dragSec.value = pct
}
function dragStart (e: PointerEvent) {
  if (!canDrag.value || e.button !== 0) return
  const v = pointerWorth(e)
  const el = rulerEl.value?.barEl
  if (v == null || !el) return
  // The needle nearest the press is the one that follows the pointer.
  const box = el.getBoundingClientRect()
  const at = (e.clientX - box.left) / box.width * 100
  const near = twoPiles.value && Math.abs(tl.value.x(otherWorth.value) - at) < Math.abs((markAt.value ?? 0) - at)
  const n = near ? otherN.value : pile.value
  const pct = level.value === 'item' ? itemPct.value : secPct.value
  held.value = true
  dragFrom = { pct, v, n, w: worthAtPct(pct, n) }
  ;(e.currentTarget as HTMLElement).setPointerCapture?.(e.pointerId)
}
function dragMove (e: PointerEvent) { if (held.value) dragAt(e) }
function dragEnd () {
  if (!held.value) return
  held.value = false
  dragFrom = null
  const v = level.value === 'item' ? dragItem.value : dragSec.value
  if (v != null) commitPct(v)
}
function dragCancel () {
  held.value = false
  dragFrom = null
  dragItem.value = null
  dragSec.value = null
}
function commitPct (v: number) {
  if (level.value === 'item') setItemPct(v)
  else setSecPct(v)
}

// What the base can be (can-be.ts): the list the Loot tab's row panel shows too.
const canBe = computed<CanBe[]>(() => canBeRows(it.value?.uniques ?? [], base.value * liveMult.value, liveMult.value, v => stepAt(v * cut.value)))
watch(() => canBe.value.length > 0, v => emit('uniques', v), { immediate: true })
onBeforeUnmount(() => emit('uniques', false))

// Collecting (Guy's star N): at least Normal at any stack.
// The look box (the palette flag), on the item.
const lookOpen = ref(false)
// The section's look: its patch, and the step look without it (what reset gives).
const secLook = computed(() => cfg.value.cats[it.value?.cat ?? ''] ?? null)
const secBaseLook = computed(() => {
  const i = it.value
  if (!i) return {}
  const cats = Object.fromEntries(Object.entries(cfg.value.cats).filter(([k]) => k !== i.cat))
  return currencyFullLook(secStep.value, i.cat, { ...cfg.value, cats }, { conds: i.conds, name: i.name })
})
// The step the section look is shown on: the item's, but never Tink (Tink
// stays Tink) or hidden.
const secStep = computed<CStep>(() => Math.min(4, Math.max(1, now.value)) as CStep)
const secAfterLook = computed(() => it.value ? currencyFullLook(secStep.value, it.value.cat, cfg.value, { conds: it.value.conds, name: it.value.name }) : {})
function setSecLook (p: StylePatch | null) {
  const cat = it.value?.cat
  if (!cat) return
  const next = Object.fromEntries(Object.entries(cfg.value.cats).filter(([k]) => k !== cat))
  if (p) next[cat] = { ...cfg.value.cats[cat], ...p }
  cfg.value.cats = next
}
const stepLookNow = computed(() => it.value ? currencyFullLook(now.value === 0 ? 1 : now.value, it.value.cat, cfg.value, { conds: it.value.conds, name: it.value.name }) : {})
// The stack floor: a stack this big or more always shows (1 is Always show).
const floorN = computed(() => (edit.value.supply ?? 0) > 1 ? edit.value.supply! : 0)
function floorMenu (e: MouseEvent) {
  const el = e.currentTarget as HTMLElement
  const r = el.getBoundingClientRect()
  const full = it.value?.full ?? 1
  const sizes = [2, 3, 5, 10, 20, 50, 100, 200, 500, 1000, 5000].filter(n => n < full).concat(full > 1 ? [full] : [])
  openMenu({ x: r.left, y: r.bottom + 2, from: el }, [
    { separator: true, heading: 'Always shows from' },
    { label: 'Off', checked: floorN.value === 0, action: () => { put({ supply: edit.value.supply === 1 ? 1 : undefined }); el.focus() } },
    ...sizes.map(n => ({ label: n === full ? `${n.toLocaleString()} (a full stack)` : `${n.toLocaleString()}+`, checked: floorN.value === n, action: () => { put({ supply: n }); el.focus() } }))
  ])
}
const RULER_HELP = `The steps, each as wide as its price range and drawn in its label look; each step's price is under where it starts.
- The bright needle is the pile you hovered, the faint one a single item (12 | 1 swaps them).
- Drag the needle to set the price bias; a dashed mark keeps where it sat at 100%.`
const FLAGS_HELP = `Each icon is lit when it's set; hover one for what it does.
- **Levelling**: shows as at least Normal below maps.
- **Stack floor**: a stack this big or more always shows.
- **Collecting** (cards): every stack shows as at least Normal.
- **Custom look**: the item's own size, colours, sound, beam and map icon.`
function toggleCollect () {
  const { min, ...rest } = edit.value
  setEdit(min ? rest : { ...rest, min: 2 })
}
function setEdit (e: ItemEdit | null) {
  const name = itemName.value
  const items = Object.fromEntries(Object.entries(cfg.value.items).filter(([n]) => n !== name))
  if (e && Object.keys(e).length) items[name] = e
  cfg.value.items = items
}
function put (patch: Partial<ItemEdit>) {
  setEdit(Object.fromEntries(Object.entries({ ...edit.value, ...patch }).filter(([, v]) => v !== undefined)) as ItemEdit)
}
function setMode (v: string) {
  // The fixed step only counts while the section isn't By price (fixedOf):
  // under By price, Always show is the price's step, at least Small.
  const fx = secMode.value === 'auto' ? undefined : it.value?.fixed
  // A row with a fixed step (no price): Always, or Shows back on, returns
  // to it; By price leaves it.
  if (fx && (v === 'always' || (v === 'auto' && mode.value === 'off'))) put({ step: undefined, supply: undefined, priced: undefined })
  else if (v === 'off') put({ step: 0, supply: undefined, priced: undefined })
  else if (v === 'always') put({ step: undefined, supply: 1, priced: undefined })
  // By price estimate on the item: over an Always show or Always hide section
  // too (Guy 2026-11-30: picking it did nothing while the section was Always).
  else put({ step: undefined, supply: edit.value.supply === 1 ? undefined : edit.value.supply, priced: fx != null || secMode.value !== 'auto' ? true : undefined })
}
// Both apply on release (Guy: sliders apply when you let go).
function setItemPct (v: number) {
  dragItem.value = null
  put({ mult: v === 100 ? undefined : v / 100 })
}
function setSecPct (v: number) {
  dragSec.value = null
  const cat = it.value?.cat
  if (!cat) return
  const next = Object.fromEntries(Object.entries(cfg.value.bias).filter(([k]) => k !== cat))
  if (v !== 100) next[cat] = v
  cfg.value.bias = next
}

const chaosText = lootPriceText
</script>

<style module>
.card { display: flex; flex-direction: column; gap: 8px; outline: none; }
.box { display: flex; flex-direction: column; gap: 6px; padding: 6px 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); }
.dot { display: inline-block; width: 6px; height: 6px; margin-left: 5px; border-radius: 50%; background: var(--w-gold); vertical-align: middle; }
.crumb { display: flex; align-items: center; flex-wrap: wrap; gap: 4px; font-size: var(--w-fs-sm); }
.cr { padding: 1px 7px; border: 1px solid transparent; border-radius: var(--w-r-sm); background: none; color: var(--w-gold); font: inherit; cursor: pointer; max-width: 16rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.cr:hover { border-color: var(--w-gold); }
.cr.on { border-color: var(--w-gold); background: color-mix(in srgb, var(--w-gold) 18%, transparent); color: var(--w-fg); font-weight: 600; cursor: default; }
.cr.ro { color: var(--w-dim); border: 1px dashed var(--w-line); cursor: help; }
.line { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; font-size: var(--w-fs-sm); }
.verdict { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
.head { position: relative; display: inline-flex; align-items: center; gap: 10px; outline: none; }
.big { font-family: var(--w-head); font-size: var(--w-fs-lg); }
.up { color: var(--w-up); }
.down { color: var(--w-down); }
.price { display: inline-flex; align-items: center; gap: 5px; font-size: var(--w-fs-sm); color: var(--w-fg); font-variant-numeric: tabular-nums; }
.priceBtn { background: none; border: none; border-bottom: 1px dashed var(--w-gold); padding: 0; color: inherit; font: inherit; cursor: text; }
.priceBtn i { color: var(--w-gold); font-size: .8em; margin-left: 2px; }
.priceIn { width: 5em; background: var(--w-panel-2); color: var(--w-fg); border: 1px solid var(--w-gold); border-radius: var(--w-r-sm); font-size: var(--w-fs-sm); padding: 1px 4px; }
.link { background: none; border: none; padding: 0; color: var(--w-gold); font-size: var(--w-fs-xs); cursor: pointer; white-space: nowrap; }
.link:hover { text-decoration: underline; }
.ruler { position: relative; display: flex; flex-direction: column; gap: 4px; padding-right: 18px; }
.rulerInfo { position: absolute; right: 0; top: 21px; }
.under { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; font-size: var(--w-fs-sm); }
.swap { display: inline-flex; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); overflow: hidden; }
.swap button { background: none; border: 0; border-left: 1px solid var(--w-line); padding: 0 7px; color: var(--w-dim); font: inherit; font-size: var(--w-fs-xs); cursor: pointer; display: inline-flex; align-items: center; gap: 4px; }
.swap button:first-child { border-left: 0; }
.swap button[aria-pressed="true"] { background: color-mix(in srgb, var(--w-gold) 22%, transparent); color: var(--w-gold-hi, var(--w-fg)); }
.pb { display: inline-flex; align-items: center; gap: 4px; padding: 0 6px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); color: var(--w-dim); font-size: var(--w-fs-xs); white-space: nowrap; }
.pb b { color: var(--w-fg); font-weight: 400; }
.pbOn { border-color: var(--w-gold); color: var(--w-gold); }
.pbOn b { color: var(--w-gold-hi, var(--w-gold)); }
.flag { display: inline-flex; align-items: center; gap: 3px; min-width: 22px; height: 20px; justify-content: center; padding: 0 4px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: none; color: var(--w-faint); font-size: var(--w-fs-xs); cursor: pointer; }
.flag:hover { color: var(--w-fg); }
.flagOn { border-color: var(--w-gold); color: var(--w-gold-hi, var(--w-gold)); background: color-mix(in srgb, var(--w-gold) 14%, transparent); }
.why { background: none; border: 0; padding: 0; font: inherit; color: inherit; cursor: pointer; text-decoration: underline dotted; text-underline-offset: 3px; }
</style>
