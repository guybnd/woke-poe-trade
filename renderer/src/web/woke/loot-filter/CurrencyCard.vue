<template>
  <!-- A Loot tab row's settings, opened under it: first what a change covers
       (the rule path: click the section to go up a level, the item to come
       back) and Show it (By price estimate / Always show / Always hide); then
       where it lands, its price (click to type your own), the ruler (drag the
       needle for the bias), why, every unique the base can be, and what
       decides. -->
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
      <button type="button" :class="[$style.cr, { [$style.on]: level === 'item' }]" :aria-pressed="level === 'item'" :title="`Change just ${it.name}${itemCustom ? ' (Custom)' : ''}`" data-currency-card-level="item" data-no-item-tip="the open row's own item, whose tooltip is on the row above" @click="level = 'item'">{{ it.name }}<i v-if="itemCustom" :class="$style.dot" aria-label="Custom" /></button>
      <WInfo :text="LEVEL_HELP" />
    </div>

    <div :class="$style.verdict">
      <StateChip :model-value="chipValue" :options="chipOptions" title="Show it" :dflt="level === 'sec' ? sectionMode({ catMode: {} }, it.cat) : 'auto'" data-currency-card-mode :data-currency-card-at="atStep" @update:model-value="pickChip" />
      <WInfo :text="MODE_HELP" />
      <!-- The label parts pop up on hover of the label or its answer only. -->
      <span :class="$style.head" tabindex="0" data-parts-hover data-currency-card-head>
        <LabelPreview :text="it.name" :actions="[]" :style-override="currencyFullLook(shown === 0 ? 1 : shown, it.cat, cfg, { conds: it.conds, name: it.name, hidden: shown === 0 })" :visibility="shown === 0 ? 'Hide' : 'Show'" :extras="false" :scale="0.6" />
        <span :class="[$style.big, shown === 0 && verdict !== 'Faint' ? $style.down : $style.up]" data-currency-card-now>
          <span :class="$style.why" :title="verdictTip" data-currency-card-verdict :data-why="whyLine" :data-decides="decides">{{ verdict }}</span>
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
        <button type="button" class="w-icon-btn" :disabled="!Object.keys(edit).length" title="Let the price decide again: clears your Show it, price, price bias, stack floor and look" aria-label="Let the price decide again"
          data-currency-row-reset @click="setEdit(null)"><i class="fas fa-undo" aria-hidden="true" /></button>
        <span v-if="biasOn" :class="[$style.pb, { [$style.pbOn]: livePct !== 100 }]" :title="biasTip" data-currency-card-bias>
          &#8596; Price bias <b data-currency-card-pct>{{ livePct }}%</b>
          <button v-if="livePct !== 100" type="button" :class="$style.link" aria-label="Price bias back to 100%" title="Back to 100%" data-currency-card-bias-reset @click="commitPct(100)"><i class="fas fa-undo" aria-hidden="true" /></button>
        </span>
        <WInfo v-if="biasOn" :text="BIAS_HELP" />
    </div>
    <StyleEditor v-if="lookOpen && level === 'item'" kind="item" :class="$style.look" :look="{ ...stepLookNow, ...edit.look }" :base="stepLookNow" :preview-text="it.name" :scope="`${it.name} only`" back-to="its step's look" :custom="!!edit.look && Object.keys(edit.look).length > 0"
      @patch="p => put({ look: { ...edit.look, ...p } })" @reset="put({ look: undefined })" />
    <!-- The section's own look (Guy 2026-11-30): every item in it that has no
         look of its own follows it, Small to Big. -->
    <StyleEditor v-else-if="lookOpen && !normalMap" kind="section" :class="$style.look" :look="sectionLook(it.cat, cfg, secAfterLook)" :drawn="secAfterLook" :base="secBaseLook" :preview-text="it.name" :scope="`every item in ${catName}`" :back-to="write.sectionBackTo(cfg, it.cat)" :custom="secLook"
      data-currency-card-sec-look @patch="setSecLook" @reset="setSecLook(null)" />

    <CanBeList v-if="canBe.length" :rows="canBe" @not-avg="n => cfg.notAvg = toggleNotAvg(cfg, n)" @boss-in="n => cfg.bossIn = toggleBossIn(cfg, n)" />

    <div v-if="sizeLine" class="text-xs w-dim" data-currency-card-size>{{ sizeLine }}</div>
    <!-- A normal map: its Show it (the whole of Normal maps) and the tier slider. -->
    <div v-if="normalMap" :class="$style.line" data-currency-card-map-modes>
      <span class="w-dim">Normal maps</span>
      <StateChip :model-value="cfg.mapNormal ?? 'tier'" :options="NORMAL_MAP_MODES" title="Normal maps" dflt="tier" data-currency-card-map-mode @update:model-value="setMapNormal" />
      <WInfo :text="NORMAL_MAP_HELP" />
    </div>
    <MapTierSlider v-if="normalMap" :from="cfg.mapFrom" :tier="normalMapTier(it.name)" :disabled="cfg.mapNormal != null" @set="n => cfg.mapFrom = n" />
  </div>
</template>

<script setup lang="ts">
import { lootFromShown, lootIn, lootPriceText, lootUnit } from './loot-game'
import type { LootLabel } from './loot-game'
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import CanBeList from './CanBeList.vue'
import { canBeRows } from './can-be'
import type { CanBe } from './can-be'
import { WInfo, WPrice, openMenu } from '../ui'
import LabelPreview from './LabelPreview.vue'
import LootRuler from './LootRuler.vue'
import type { RulerJoin, RulerNeedle } from './LootRuler.vue'
import { scaleOf, tilesOf } from './price-scale'
import type { RulerSeg } from './price-scale'
import LabelParts from './LabelParts.vue'
import type { LabelPart } from './LabelParts.vue'
import { poeColour, shapeGlyph } from './colours'
import { SECTION_MODES } from './section-modes'
import StateChip from './StateChip.vue'
import type { ChipOption } from './StateChip.vue'
import StyleEditor from './StyleEditor.vue'
import { NORMAL_MAP_MODES, normalMapTier } from './map-classes'
import MapTierSlider from './MapTierSlider.vue'
import { CSTEP_NAMES, BIAS_MAX, BIAS_MIN, toggleBossIn, toggleNotAvg } from './currency-settings'
import { kindOf, sectionMode } from './loot-sections'
import { rarityTextOn, currencyFullLook, sectionLook } from './loot-looks'
import { minStack, pileWorth, sizeCutNow, stepStarts, stepStartsRaw } from './loot-steps'
import { useLootAnswer } from './loot-answer'
import * as write from './currency-edit'
import { PAGE_LABEL } from './page-names'
import { openText, priceAfterEdit } from './price-edit'
import { lvCurrencyOf, lvStep, setLvCurrency } from './levelling'
import { DEFAULT_BG, DEFAULT_TEXT } from './edits'
import type { StylePatch } from './edits'
import { cssColour } from './label-style'
import type { CStep, ItemEdit } from './currency-settings'
import type { CurrencyItem } from './loot-item'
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
  // The Loot tab's row; the answer follows one of it, the bright needle is a
  // full stack.
  row: CurrencyItem
}>()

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
- Click the section to change every item in it, and the item to come back down.`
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
// The bias being dragged: the item's, and its section's.
const dragItem = ref<number | null>(null)
const dragSec = ref<number | null>(null)
const raw = computed(() => props.row)
const itemName = computed(() => raw.value.name)
const { edit, it, base, eff, itemPct, secPct, ownRuler, dragging, liveMult, catName, secMode, fixed, mode, stacks, off, now, starts, cut, offWho, slotFloor, stepAt, liveWorth, shown, pileStep, isFaint, normalMap, layer, verdict, whyLine, decides } =
  useLootAnswer(props.store, cfg, raw, ref(1), { item: dragItem, sec: dragSec })
// The level the card changes (Guy's M4): this item, or its whole section,
// picked on the rule path.
const level = ref<'item' | 'sec'>('item')
function setSecMode (v: string) {
  const cat = it.value?.cat
  if (cat) write.setSectionMode(cfg.value, cat, v)
}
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
const sizeLine = computed(() => cut.value < 1 ? `Size cut: a ${it.value?.size} base counts ${Math.round(cut.value * 100)}% of its price while the size cut is on (Loot › Size cut).` : '')
const stackable = computed(() => (it.value?.full ?? 1) > 1 && edit.value.step == null)
// What each part of the label says (Guy 2026-11-29, idea 9): the step and
// price, the section on the edge, the text and the map icon.
const cardParts = computed<LabelPart[]>(() => {
  const i = it.value
  if (!i) return []
  if (shown.value === 0) return [{ key: 'ground', text: 'Hidden', tip: 'It hides at this stack' }]
  const look = currencyFullLook(shown.value, i.cat, cfg.value, { conds: i.conds, name: i.name })
  const step = CSTEP_NAMES[shown.value]
  const price = raw.value?.none && edit.value.price == null ? 'no price' : `${chaosText(base.value, itemName.value)}`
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
// A full stack, with the same bias: the bright needle.
const otherN = computed(() => it.value?.full ?? 1)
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
  const main: RulerNeedle = { x: markAt.value, item: name, count: stackable.value ? 1 : undefined, price: priceText(liveWorth.value), coin: coinOf(liveWorth.value), avg }
  if (!stackable.value) return [main]
  const full: RulerNeedle = { x: tl.value.x(otherWorth.value), item: name, count: otherN.value, price: priceText(otherWorth.value), coin: coinOf(otherWorth.value) }
  return [{ ...main, dim: true }, full]
})
// A price without its unit (the needle's icon says it, coinOf).
const priceText = (v: number) => chaosText(v, itemName.value).replace(/ ?(c|ex|div)$/, '')
const coinOf = (v: number) => ({ c: 'chaos', ex: 'exalted', div: 'divine' } as const)[lootUnit(v, itemName.value)]
// A price bias leaves a dashed mark where the pile sits at 100%.
const ghostAt = computed(() => {
  const i = it.value
  if (markAt.value == null || !i || Math.abs(liveMult.value - 1) < 1e-9) return null
  return tl.value.x(pileWorth({ chaos: base.value * sizeCutNow(i, eff.value), full: i.full }, 1, eff.value.from[1]))
})
// The rule path's levels and which are Custom (a dot).
const pageName = computed(() => PAGE_LABEL[kindOf(it.value?.cat ?? '')])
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
const setMapNormal = (v: string) => { write.setMapNormal(cfg.value, v) }
// What the rule path's level shows on Show it: its own say, or (the item)
// its section's while it has none.
// All loot hides it: "Hidden" says why on hover and opens the Loot tab
// (Guy 2026-11-28: no separate All loot line).
const verdictTip = computed(() => `${whyLine.value ? `${whyLine.value}. ` : ''}Set by ${decides.value}.`)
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
  const near = stackable.value && Math.abs(tl.value.x(otherWorth.value) - at) < Math.abs((markAt.value ?? 0) - at)
  const n = near ? otherN.value : 1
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
// Collecting (Guy's star N): at least Normal at any stack.
// The look box (the palette flag), on the item.
const lookOpen = ref(false)
// The section's look: whether it has one, and the step look without it.
const secLook = computed(() => write.sectionLookSet(cfg.value, it.value?.cat ?? ''))
const secBaseLook = computed(() => {
  const i = it.value
  if (!i) return {}
  const cats = write.withKey(cfg.value.cats, i.cat, null)
  return currencyFullLook(secStep.value, i.cat, { ...cfg.value, cats }, { conds: i.conds, name: i.name })
})
// The step the section look is shown on: the item's, but never Tink (Tink
// stays Tink) or hidden.
const secStep = computed<CStep>(() => Math.min(4, Math.max(1, now.value)) as CStep)
const secAfterLook = computed(() => it.value ? currencyFullLook(secStep.value, it.value.cat, cfg.value, { conds: it.value.conds, name: it.value.name }) : {})
function setSecLook (p: StylePatch | null) {
  const cat = it.value?.cat
  if (!cat) return
  if (p) write.patchSectionLook(cfg.value, cat, p)
  else write.resetSectionLook(cfg.value, cat)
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
- The bright needle is a full stack, the faint one a single item.
- Drag the needle to set the price bias; a dashed mark keeps where it sat at 100%.`
const FLAGS_HELP = `Each icon is lit when it's set; hover one for what it does.
- **Levelling**: shows as at least Normal below maps.
- **Stack floor**: a stack this big or more always shows.
- **Collecting** (cards): every stack shows as at least Normal.
- **Custom look**: the item's own size, colours, sound, beam and map icon.`
const toggleCollect = () => { write.toggleCollect(cfg.value, itemName.value) }
const setEdit = (e: ItemEdit | null) => { write.setItemEdit(cfg.value, itemName.value, e) }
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
  if (cat) write.setBias(cfg.value, cat, v)
}

const chaosText = lootPriceText
</script>

<style module>
.look { padding: 6px 8px; border: 1px solid var(--w-gold); border-radius: var(--w-r-sm); background: var(--w-panel-2); }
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
.pb { display: inline-flex; align-items: center; gap: 4px; padding: 0 6px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); color: var(--w-dim); font-size: var(--w-fs-xs); white-space: nowrap; }
.pb b { color: var(--w-fg); font-weight: 400; }
.pbOn { border-color: var(--w-gold); color: var(--w-gold); }
.pbOn b { color: var(--w-gold-hi, var(--w-gold)); }
.flag { display: inline-flex; align-items: center; gap: 3px; min-width: 22px; height: 20px; justify-content: center; padding: 0 4px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: none; color: var(--w-faint); font-size: var(--w-fs-xs); cursor: pointer; }
.flag:hover { color: var(--w-fg); }
.flagOn { border-color: var(--w-gold); color: var(--w-gold-hi, var(--w-gold)); background: color-mix(in srgb, var(--w-gold) 14%, transparent); }
.why { cursor: help; text-decoration: underline dotted; text-underline-offset: 3px; }
</style>
