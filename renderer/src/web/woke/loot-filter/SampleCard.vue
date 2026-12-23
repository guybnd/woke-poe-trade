<template>
  <WPanel ref="panel" :keys="windowKeys.help" title="Filter rule for this item" size-key="sample" width="27rem" max-height="85vh">
    <template #actions>
      <span class="w-faint text-xs">{{ store.doc.value?.version ?? '' }}</span>
      <!-- One switch for every (i) on the card, off by default (Guy 2026-12-16). -->
      <button type="button" class="w-icon-btn" :class="{ [$style.helpOn]: helpOn }" :aria-pressed="helpOn" :title="helpOn ? 'Hide the help icons' : 'Show a help icon on each part'" aria-label="Help icons" data-altf-help @click="helpOn = !helpOn"><i class="fas fa-info-circle" aria-hidden="true" /></button>
    </template>

    <template v-if="store.wrongFilterInGame.value" #banner>
      <WBanner tone="warn">Your changes won't show in game: it's using "{{ store.gameFilter.value.name }}", not your saved copy.
        <template v-if="config.reloadViaChat" #actions><WButton size="sm" variant="primary" @click="store.reloadInGame(true)">Use mine in game</WButton></template>
      </WBanner>
    </template>
    <template v-else-if="gameMatch" #banner>
      <WBanner tone="warn">Your game is still on an older version of this filter. There, this item {{ gameVerdict }}. {{ store.gameFileOld.value ? 'Save to bring it up to date.' : 'Reload it to use this one.' }}
        <template #actions>
          <WButton v-if="store.gameFileOld.value" size="sm" variant="primary" :disabled="store.saving.value" @click="store.save({ reloadNow: true })">Save</WButton>
          <WButton v-else-if="config.reloadViaChat" size="sm" variant="primary" @click="store.reloadInGame(true)">Reload</WButton>
        </template>
      </WBanner>
    </template>

    <!-- The first Alt+F's three cards (filter-tour.ts, Guy's F1). -->
    <TourCard v-if="altfTour" :steps="ALTF_TOUR_STEPS" :tour="ALTF_TOUR" label="Alt+F tour" :scope="`#widget-${config.wmId} `" need-first data-altf-tour @end="altfTour = false" />
    <div :class="$style.body" :data-altf-help-on="helpOn ? '' : undefined">
      <div class="flex items-center gap-2">
        <!-- The item: its art, its name in its rarity's colour, its base under it (Guy 2026-12-16). -->
        <WIcon :item="iconName" :ns="iconNs" size="lg" :class="$style.itemIcon" data-altf-icon />
        <span class="grow min-w-0 flex flex-col" data-no-item-tip="the item the player is checking, which they are hovering in game">
          <span :class="[$style.itemName, rarityKey && $style[rarityKey]]" data-altf-name>{{ titleName }}</span>
          <span v-if="subName" class="text-xs w-dim w-trunc" data-altf-base>{{ subName }}</span>
        </span>
        <!-- Area level: small, beside Go to rule (Guy's D, 2026-12-16). -->
        <label v-if="!cardRow" class="flex items-center gap-1 text-xs w-dim" title="Area level: AreaLevel conditions use it. It follows the last map or zone you entered.">
          AL
          <input class="w-input" v-model.number="areaLevelModel" type="number" min="1" max="86" :class="$style.num" aria-label="Area level">
        </label>
        <button v-if="canGoTo" type="button" :class="$style.goTo" class="w-focusable" :title="`Open the editor on ${goToLabel} (G)`" :data-currency-card-goto="cardRow ? '' : undefined" @click="goToRule">
          <span :class="$style.cap" :style="focused ? '' : 'opacity: .55'">G</span> Go to rule ›
        </button>
      </div>

      <!-- An identified rare: this item, or its base as an unidentified drop to try (Guy's E, 2026-12-16). -->
      <div v-if="canTry" :class="$style.tabs" role="tablist" aria-label="Which drop the card shows" data-altf-tabs>
        <button type="button" role="tab" :aria-selected="!tryOn" data-altf-tab="item" @click="tryOn = false">This item <span :class="$style.tabSub">· {{ verdict.shown ? 'Shows' : 'Hidden' }}</span></button>
        <button type="button" role="tab" :aria-selected="tryOn" data-altf-tab="unid" @click="tryOn = true">As unidentified</button>
      </div>
      <RareTryCard v-if="canTry && tryOn" :store="store" :config="config" :facts="facts" />

      <template v-if="!(canTry && tryOn)">
      <!-- A Loot tab row's card says all of this itself (Guy's M4). -->
      <div v-if="!cardRow" :class="$style.verdict">
        <div class="flex flex-wrap items-center gap-2">
          <span v-if="maybeShown" class="whitespace-nowrap" :style="{ fontSize: 'var(--w-fs-lg)', color: 'var(--w-warn)' }" title="A rule above may show it, but the copy doesn't say enough to be sure">? Probably shows</span>
          <span v-else class="whitespace-nowrap" :class="verdict.shown ? 'w-up' : 'w-down'" :style="{ fontSize: 'var(--w-fs-lg)' }">{{ verdict.shown ? '✓ Shows' : '✗ Hidden' }}</span>
          <LabelPreview :text="facts.baseType ?? facts.name" :actions="match.actions" :visibility="match.visibility" :scale="1.15" />
          <span class="grow" />
          <!-- The rule that decides, once: it opens on its conditions and the other rules listing the base (Guy's D). -->
          <button v-if="match.final" type="button" :class="$style.ruleBtn" class="w-focusable" :aria-expanded="open.rule" :title="whyLine" data-altf-rule @click="open.rule = !open.rule">
            <span class="w-faint">{{ ruleWho }}</span> <span class="w-trunc">{{ rulePlace }}</span> <span class="w-faint">{{ final.added ? 'added' : `l.${final.line}` }}</span>
            <i aria-hidden="true" :class="open.rule ? 'fas fa-chevron-up' : 'fas fa-chevron-down'" />
          </button>
        </div>
        <!-- The why line says more than the rule button (NeverSink's "hidden from Very strict up", the safety net); a woke or own rule's is the button's words. -->
        <div v-if="verdict.source !== 'woke' && verdict.source !== 'own'" class="text-xs w-dim">{{ whyLine }}</div>
        <template v-if="match.final && open.rule">
          <CondList :conditions="ruleMatch.final!.conditions" :base="base" />
          <div v-if="match.layers.length" class="text-xs w-dim">
            Also styled by: {{ match.layers.map(l => placeOf(l.block)).join(', ') }}
          </div>
          <WButton v-if="final.type && final.tier && !final.tier.startsWith('#')" size="sm" variant="ghost" icon="fas fa-external-link-alt" style="align-self: flex-start;"
            @click="emit('open-editor', { type: final.type, tier: final.tier })">Show this rule in the editor</WButton>
          <div v-if="alsoIn.length" class="flex flex-wrap items-center gap-1 text-xs" data-altf-also>
            <span class="w-dim">Also lists this base</span>
            <WChip v-for="a in alsoIn" :key="a.type + a.tier" clickable @click="emit('open-editor', { type: a.type, tier: a.tier })">{{ placeOf(a) }}</WChip>
          </div>
        </template>
      </div>

      <!-- Rules above that may catch it first, when the copy doesn't say (Vaal...): one chip, the rules on click (Guy 2026-12-16). -->
      <div v-if="match.uncertain.length" :class="$style.maybe" data-altf-maybe>
        <button type="button" :class="$style.maybeChip" :aria-expanded="maybeOpen" :title="maybeTip" data-altf-maybe-chip @click="maybeOpen = !maybeOpen">
          <i class="fas fa-exclamation-triangle" aria-hidden="true" /> {{ maybeLabel }}
        </button>
        <template v-if="maybeOpen">
          <WChip v-for="u in match.uncertain" :key="u.block.index" clickable :title="`Open ${placeOf(u.block)}`" @click="openBlock(u.block)">{{ placeOf(u.block) }}</WChip>
        </template>
      </div>

      <CurrencyCard v-if="isCurrency" :store="store" :config="config" :name="facts.baseType ?? facts.name" :stack="facts.stackSize ?? 1"
        :gem="/ Gems$/.test(facts.itemClass ?? '') ? { level: facts.gemLevel ?? 1, quality: facts.quality ?? 0, corrupted: !!facts.corrupted } : null" :rule="match.final?.block.conditions ?? null" :facts="facts"
        :tier="plainMap ? 'mapfloor' : match.final?.block.tier ?? null" :note="match.final?.block.comment ?? null"
        @open-tab="(cat, name) => emit('open-editor', { type: CURRENCY_TYPE, tier: `cat:${cat}:${name}` })"
        @open-rule="tier => emit('open-editor', { type: CURRENCY_TYPE, tier })" @place="p => lootPlace = p" @uniques="v => cardUniques = v" @row="v => cardRow = v" />
      <CardKeyBar v-if="match.final && !isCurrency" :keys="quick" :focused="focused" />
      <div v-if="match.final && !focused && !isCurrency" class="text-xs w-faint" style="margin-top: -8px;">Move the mouse onto this card, then press 1-5.</div>

      <WeightRankStrip :store="store" :config="config" :facts="facts" />
      <GearRankStrip v-if="!config.presets.weights.on" :store="store" :config="config" :facts="facts" />
      <DropUniques v-if="!cardUniques" :store="store" :config="config" :facts="facts" />

      <template v-if="match.final">
        <div v-if="ladderRows.length" :class="$style.section">
          <div class="w-group-label" :class="$style.label">{{ hasPriceLadder ? 'Value tier' : 'Tier' }}</div>
          <template v-if="split.outside">
            <div :class="[$style.tierRow, $style.current]">
              <span :class="$style.tierName">{{ split.outside.label }}<small>{{ split.outside.needs || (hasPriceLadder ? 'not a value tier' : '') }}</small></span>
              <LabelPreview :text="facts.baseType ?? ''" :actions="split.outside.actions" :visibility="split.outside.visibility" :extras="false" />
              <span class="grow" />
              <span class="text-xs w-accent">Now</span>
            </div>
            <div class="text-xs w-faint">Pick a tier below to move it there.</div>
          </template>
          <button v-for="t in ladderRows" :key="t.tier" type="button" :class="[$style.tierRow, { [$style.current]: t.current }]"
            :title="t.current ? 'Where it is now' : `Move it here (${tierLabel(t.tier)})`" @click="moveTo(t.tier)">
            <span :class="$style.tierName">{{ t.label }}<small v-if="t.note">{{ t.note }}</small></span>
            <LabelPreview :text="facts.baseType ?? ''" :actions="t.actions" :visibility="t.visibility" :extras="false" />
            <span class="grow" />
            <span class="text-xs" :class="t.statusClass">{{ t.status }}</span>
          </button>
        </div>
        <div v-if="ladderRows.length" :class="$style.fold">
          <WFoldHead fold="alt-f.grid" :class="$style.foldHead"><span>By strictness</span></WFoldHead>
          <template v-if="open.grid">
            <LevelGrid :rows="gridRows" :level="level" />
            <div class="text-xs w-faint">● shows · ○ hidden · – rule off at that level.{{ verdict.source === 'safety' ? ' Your safety net shows it at every level.' : '' }}</div>
          </template>
        </div>

        <div v-if="specialRows.length" :class="$style.fold">
          <WFoldHead fold="alt-f.special" :class="$style.foldHead"><span>Special rules ({{ specialRows.length }})</span></WFoldHead>
          <template v-if="open.special">
            <div class="text-xs w-faint">The item only lands here with more than its name.</div>
            <button v-for="t in specialRows" :key="t.tier" type="button" :class="[$style.tierRow, { [$style.current]: t.current }]"
              :title="t.current ? 'Where it is now' : 'Move it here'" @click="moveTo(t.tier)">
              <span :class="$style.specialName">{{ t.label }}<small v-if="t.needs">{{ t.needs }}</small></span>
              <span class="grow" />
              <span class="text-xs" :class="t.statusClass">{{ t.status }}</span>
            </button>
          </template>
        </div>

        <div v-if="!isCurrency" ref="lookSection" :class="$style.section">
          <div class="flex items-center gap-2">
            <span class="w-group-label" :class="$style.label">Look</span>
            <WSegmented v-if="!isOwn" v-model="scope" :options="scopeOptions" />
          </div>
          <template v-if="scope === 'tier' && !isOwn && tierBases.length">
            <div class="text-xs w-dim">Items in this tier · {{ tierBases.length }}</div>
            <TierItemChips :items="tierBases" :picked="picked" :price-of="priceOf" :min-chaos="config.safetyNet.minChaos" :tip="baseTip" :current="base"
              :chip-title="moveRows.length ? 'Click to pick it, shift-click to pick a run, then Move to. Right-click to move just this one.' : 'Click to pick it'"
              @pick="pickBase" @menu="chipMenu" @pickset="picked = $event" />
            <div v-if="picked.length" :class="$style.bulkBar" role="toolbar" aria-label="Picked items">
              <b class="text-xs">{{ picked.length }} picked</b>
              <span class="grow" />
              <WButton v-if="moveRows.length" size="sm" variant="primary" @click="bulkMoveMenu">Move to</WButton>
              <button type="button" class="w-icon-btn" title="Clear" aria-label="Clear picked items" @click="picked = []"><i aria-hidden="true" class="fas fa-times" /></button>
            </div>
          </template>
          <StyleEditor :source="origin.type && origin.tier ? store.sourceLook(origin.type, origin.tier) : null" :look="editLook" :visibility="editVisibility" :preview-text="facts.baseType ?? facts.name"
            :copy-from="scope === 'tier' ? [] : copyRows"
            compact @patch="onPatch" @visibility="onVisibility" />
          <WButton v-if="isOwn" size="sm" variant="ghost" icon="fas fa-undo" @click="removeOwnRule">Remove my own rule for this item</WButton>
        </div>
      </template>
      </template>
    </div>

    <template #footer>
      <!-- Short of room, the status takes a line of its own ("Uns…" said nothing). -->
      <div class="flex flex-wrap items-center gap-x-2 gap-y-1 w-full">
        <!-- The editor's footer (Guy's layout A): Unsaved · N changes, the list on hover. -->
        <span class="text-xs grow min-w-0 max-w-full truncate" :class="store.error.value ? '' : 'w-dim'" :style="store.error.value ? 'color: var(--w-down)' : ''" :title="canUndo && unsavedList ? unsavedList : undefined" data-filter-card-status>
          <template v-if="store.error.value">{{ store.error.value }}</template>
          <template v-else-if="canUndo">Unsaved · <u :class="$style.chg">{{ unsavedCount }}</u></template>
          <template v-else-if="store.dirty.value">Unsaved changes</template>
          <template v-else>{{ store.pendingReload.value ? 'Saved, not in the game until you reload' : (store.lastSaved.value ? 'Saved' : '') }}</template>
        </span>
        <!-- The buttons stay on one line together. -->
        <div class="flex items-center gap-2 ml-auto">
          <!-- Undo with its key, while there's a change (Guy's U2, 2026-11-29). -->
          <WButton v-if="canUndo" size="sm" variant="ghost" icon="fas fa-undo" :title="`Undo: ${lastStep}`" data-filter-card-undo @click="cardUndo.undo()">Undo <WKbd keys="Ctrl + Z" /></WButton>
          <!-- Go to rule opens the editor, and Save + reload reloads (Guy's M4). -->
          <WButton v-if="!canGoTo" size="sm" variant="ghost" @click="emit('open-editor')">Open editor</WButton>
          <WButton size="sm" variant="primary" :disabled="store.saving.value" data-filter-card-save @click="store.save({ reloadNow: true })">{{ config.reloadViaChat ? 'Save + reload' : 'Save' }} <WKbd keys="Ctrl + S" /></WButton>
        </div>
      </div>
    </template>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, reactive, ref, watch } from 'vue'
import { CSTEP_NAMES, CURRENCY_TYPE } from './currency-settings'
import { OWN_REST_TYPE } from './own-base'
import { useFold } from '../ui/fold'
import WFoldHead from '../ui/WFoldHead.vue'
import { useWindowKeys } from '../ui/window-keys'
import { hintsOff, isHintDone } from '../shared/hints'
import { configTaken } from '../shared/apply-config'
import { useCardUndo } from './card-undo'
import { cardShown, runCardKey, useCardKeys } from './card-keys'
import CardKeyBar from './CardKeyBar.vue'
import RareTryCard from './RareTryCard.vue'
import { ALTF_TOUR, ALTF_TOUR_STEPS } from './filter-tour'
import { WPanel, WBanner, WButton, WSegmented, WChip, WIcon, WKbd, openMenu, toast } from '../ui'
import TierItemChips from './TierItemChips.vue'
import { basePrice } from './economy'
import { isPoe2Loot, lootPriceText } from './loot-game'
import { POE2_LOOT } from './loot-numbers2'
import { baseTipRef } from './base-tip'
import { labelCss } from './label-style'
import { SAFETY_LOOK, SAFETY_RULE_TYPE } from './safety'
import { hasSpecialLabel, hideFromLabel, isPlainTier, levelStates, ladderLabel, levelOf, priceLadder, specialLabel, tierNeeds, verdictOf } from './item-panel'
import LabelPreview from './LabelPreview.vue'
import CondList from './CondList.vue'
import LevelGrid from './LevelGrid.vue'
import { maybeLabel as maybeLabelOf, unknownKeys } from './rule-conds'
import DropUniques from './DropUniques.vue'
import StyleEditor from './StyleEditor.vue'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { ItemFacts } from './item-facts'
import { matchItem, sameRule } from './match'
import type { MatchResult } from './match'
import { ruleLabel, tierName } from './parse'
import { tierLabel } from './names'
import { useTierMove } from './tier-move'
import type { Visibility } from './parse'
import { OWN_RULE_TYPE, blocksOf, conditionSignature, moveTargets, readStyle } from './edits'
import type { StylePatch } from './edits'
import { ownActions } from './look'
import { byPrice, findBase, groupName, pickBases } from './groups'
import GearRankStrip from './GearRankStrip.vue'
import WeightRankStrip from './WeightRankStrip.vue'
import { rankStep, setWeightRank, weightRow } from './weight-rank'
import { WEIGHT_LABEL, WEIGHT_TYPE } from './weight-settings'
import type { BaseRow } from './weights'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  facts: ItemFacts
  match: MatchResult
  // Set when the game's file is older and does otherwise with this item.
  gameMatch?: MatchResult | null
  areaLevel: number
}>()

const gameVerdict = computed(() => {
  const g = props.gameMatch
  if (!g) return ''
  const b = g.final?.block
  const rule = b ? placeOf(b) : 'no rule, the game default'
  if (g.visibility === 'Hide') return `is hidden: ${rule}`
  // Shown either way, so it's the look or sound that differs.
  if (props.match.visibility !== 'Hide' && sameRule(g, props.match)) return `shows with that version's look or sound: ${rule}`
  return `shows: ${rule}`
})

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'open-editor', at?: { type: string, tier: string }): void
  (e: 'area-level', v: number): void
}>()

const areaLevelModel = computed({
  get: () => props.areaLevel,
  // A cleared box gives '' (read as area level 0): ignore it.
  set: (v: number | string) => {
    const n = Number(v)
    if (v !== '' && Number.isFinite(n) && n >= 1 && n <= 86) emit('area-level', Math.round(n))
  }
})

// A Loot tab step rule (tier s0-s5) is one rule for many sections: name it by
// the item's section, as the card below finds it (a unique base read
// "Currency weights › S0").
const lootPlace = ref<{ cat: string, catName: string, name: string } | null>(null)
// The card below lists what the base can be: no second list.
const cardUniques = ref(false)
// The card below has the item's Loot row: it says where it lands and why.
const cardRow = ref(false)
const lootStep = (r: { type: string | null, tier: string | null }) => r.type === CURRENCY_TYPE && lootPlace.value ? /^s([0-5])$/.exec(r.tier ?? '') : null
// A normal map's or waystone's tier band rule is its Loot row's: named by
// the row, as Go to rule opens it ("Loot › Waystones, Waystone (Tier 2)").
const mapBand = (r: { type: string | null, tier: string | null }) => r.type === OWN_REST_TYPE && /^maps(up)?\d+$/.test(r.tier ?? '') && lootPlace.value
const placeOf = (r: { type: string | null, tier: string | null }) => {
  const m = lootStep(r)
  if (m) return `Loot › ${lootPlace.value!.catName}, ${CSTEP_NAMES[Number(m[1])]}`
  if (mapBand(r)) return `Loot › ${lootPlace.value!.catName}, ${lootPlace.value!.name}`
  return ruleLabel(r.type, r.tier)
}

// When the safety net is what shows the item, the panel still works on the
// NeverSink rule behind it: that's where tiers, moves and the look live.
const behind = computed<MatchResult | null>(() => {
  const doc = props.store.doc.value
  if (!doc || props.match.final?.block.type !== SAFETY_RULE_TYPE) return null
  return matchItem({ ...doc, blocks: doc.blocks.filter(b => b.type !== SAFETY_RULE_TYPE) }, { ...props.facts, areaLevel: props.areaLevel })
})
const ruleMatch = computed(() => behind.value?.final ? behind.value : props.match)
const final = computed(() => ruleMatch.value.final!.block)
const isOwn = computed(() => final.value.type === OWN_RULE_TYPE)
// Currency weights decides this item: its own card (Guy's picks B, S, W1).
// A normal map is the Loot tab's too (its Maps slider), though the rule
// that shows it is our own skeleton's or NeverSink's plain tier rule
// (WOKEPOET-777: a rare T16 opened the old card with tier keys).
const plainMap = computed(() => {
  const b = props.match.final?.block
  if (!b || !props.config.presets.currency.on) return false
  return (b.type === OWN_REST_TYPE && /^maps\d+$/.test(b.tier ?? '')) || (b.type === 'maps' && /^maps_[a-z]_t\d+$/.test(b.tier ?? ''))
})
const isCurrency = computed(() => props.match.final?.block.type === CURRENCY_TYPE || plainMap.value)
const CurrencyCard = defineAsyncComponent(() => import('./CurrencyCard.vue'))
const TourCard = defineAsyncComponent(() => import('../shared/TourCard.vue'))
// The first Alt+F's cards (Guy's F1): once, then never again.
const altfTour = ref(!hintsOff() && !isHintDone(ALTF_TOUR))
const base = computed(() => props.facts.baseType ?? '')

// ---- the item head ----
// "Briskwrap Rhoahide Coat": the name on top, the base under it.
const named = computed(() => {
  const f = props.facts
  const full = f.name || f.baseType || ''
  if ((f.rarity === 'Unique' || f.rarity === 'Rare') && f.baseType && full.endsWith(` ${f.baseType}`)) return { title: full.slice(0, -f.baseType.length - 1), sub: f.baseType }
  return { title: full, sub: '' }
})
const titleName = computed(() => named.value.title)
const subName = computed(() => named.value.sub)
// An identified unique has its own art; anything else (an unidentified unique too) its base's.
const uniqueArt = computed(() => props.facts.rarity === 'Unique' && !!named.value.sub)
const iconName = computed(() => uniqueArt.value ? named.value.title : (props.facts.baseType || props.facts.name))
const iconNs = computed(() => uniqueArt.value ? 'UNIQUE' as const : 'ITEM' as const)
const rarityKey = computed(() => ({ Unique: 'unique', Rare: 'rare', Magic: 'magic' } as Record<string, string>)[props.facts.rarity ?? ''] ?? '')
const helpOn = useFold('alt-f.help')
// The rule button: whose rule, and where.
const ruleWho = computed(() => {
  const s = verdict.value.source
  return s === 'own' ? 'Yours' : s === 'woke' ? 'Woke' : s === 'safety' ? 'Safety net' : 'NeverSink'
})
const rulePlace = computed(() => final.value.type?.startsWith('woke->') || isOwn.value ? placeOf(final.value) : `${groupName(final.value.type)} › ${currentLabel.value}`)

// ---- rules above that may catch it first ----
const maybeOpen = ref(false)
const maybeLabel = computed(() => maybeLabelOf(props.match.uncertain))
const maybeTip = computed(() => props.match.uncertain.map(u => `Might be caught earlier by ${placeOf(u.block)} (the copy doesn't say ${unknownKeys(u).join(', ')})`).join('\n'))
function openBlock (b: { type: string | null, tier: string | null }) {
  if (b.type && b.tier && !b.tier.startsWith('#')) emit('open-editor', { type: b.type, tier: b.tier })
  else emit('open-editor')
}

// The NeverSink rule behind an own rule, so moves and tier edits still work.
const ownEdit = computed(() => props.config.edits.find(e => e.kind === 'item' && e.id === final.value.editId) as Extract<typeof props.config.edits[number], { kind: 'item' }> | undefined)
// Says which block of the tier this item hit, for the own rule to copy.
const anchor = computed(() => isOwn.value ? ownEdit.value?.anchor : conditionSignature(final.value))
const origin = computed(() => isOwn.value && ownEdit.value
  ? { type: ownEdit.value.type, tier: ownEdit.value.tier }
  : { type: final.value.type ?? '', tier: final.value.tier ?? '' })

function tierInfo (tier: string) {
  const doc = props.store.doc.value!
  const all = blocksOf(doc, origin.value.type, tier)
  const live = all.filter(b => !b.disabled)
  const blocks = live.length ? live : all
  const first = blocks[0]
  const count = blocks.reduce((n, b) => n + (b.conditions.find(c => c.key === 'BaseType' && c.op === '==')?.values.length ?? 0), 0)
  return { tier, actions: first?.actions ?? [], visibility: first?.visibility ?? 'Show', count, look: readStyle(first ? ownActions(first) : []), off: !live.length }
}

const moveTiers = computed(() => {
  const doc = props.store.doc.value
  // A Loot tab item has the Loot card (its row and section); the step rules
  // s0-s5 are shared by every section, so their first block (Corpses...)
  // would name the item's tier wrongly.
  if (!doc || isOwn.value || isCurrency.value || !base.value) return []
  const hasBase = final.value.conditions.some(c => c.key === 'BaseType' && c.op === '==' && c.values.includes(base.value))
  if (!hasBase) return []
  return moveTargets(doc, origin.value.type).map(tierInfo)
})

const copyFrom = computed(() => {
  const doc = props.store.doc.value
  if (!doc || !origin.value.type) return []
  return moveTargets(doc, origin.value.type).map(t => tierInfo(t))
})

// Other rules that list this base by name (e.g. single vs stacked currency).
const alsoIn = computed(() => {
  const doc = props.store.doc.value
  if (!doc || !base.value) return []
  return findBase(doc, base.value)
    .filter(r => r.base === base.value && !(r.type === final.value.type && r.tier === final.value.tier))
    .slice(0, 4)
})

// ---- verdict and tier rows ----

const level = computed(() => levelOf(props.store.doc.value))
const verdict = computed(() => verdictOf(props.match, level.value))
// An identified rare whose base Rare weights ranks: it can be tried as an
// unidentified drop (Guy's E). The card opens on the item itself.
const canTry = computed(() => props.facts.rarity === 'Rare' && !!props.facts.identified && !!weightRow(props.store, props.config, props.facts, true))
const tryOn = ref(false)
watch(() => props.facts, () => { tryOn.value = false })
// Hidden by the rule we're sure of, but a showing rule above might catch it
// first (its item tier isn't in the copy): never claim "Hidden" then.
const maybeShown = computed(() => !verdict.value.shown && props.match.uncertain.some(u => u.block.visibility !== 'Hide'))
const open = reactive({ special: useFold('alt-f.special'), rule: useFold('alt-f.rule'), grid: useFold('alt-f.grid') })

type Row = ReturnType<typeof tierInfo> & { label: string, note: string, needs: string, current: boolean, status: string, statusClass: string }

function row (t: ReturnType<typeof tierInfo>, label: string): Row {
  const doc = props.store.doc.value!
  const first = blocksOf(doc, origin.value.type, t.tier).find(b => !b.disabled)
  const current = t.tier === final.value.tier
  const hidden = t.visibility === 'Hide'
  const from = first && !hidden && !t.off ? hideFromLabel(first, level.value) : null
  return {
    ...t,
    label,
    note: from ? `hidden from ${from}` : '',
    needs: hasSpecialLabel(t.tier) ? '' : tierNeeds(doc, origin.value.type, t.tier),
    current,
    status: current ? 'Now' : t.off ? 'Off here' : hidden ? 'Hidden' : 'Shows',
    statusClass: current ? 'w-accent' : t.off || hidden ? 'w-down' : 'w-up'
  }
}

const split = computed(() => {
  const doc = props.store.doc.value
  if (!doc) return { ladder: [] as Row[], special: [] as Row[], outside: null as Row | null, priced: false }
  const plain = moveTiers.value.filter(t => isPlainTier(doc, origin.value.type, t.tier))
  const ranked = priceLadder(origin.value.type, plain.map(t => t.tier))
  const ladderTiers = ranked ?? plain.map(t => t.tier)
  const ladder = ladderTiers.map((tier, i) => row(moveTiers.value.find(t => t.tier === tier)!, ranked ? ladderLabel(i, ladderTiers.length) : tierLabel(tier)))
  // Rules off at this strictness only add noise here.
  const others = moveTiers.value.filter(t => !ladderTiers.includes(t.tier) && (!t.off || t.tier === final.value.tier)).map(t => row(t, specialLabel(t.tier)))
  // The item sits in a tier off the ladder (early league, boss drops...):
  // it leads the list, so where it is now is never folded away.
  const outside = others.find(r => r.current) ?? null
  return { ladder, special: others.filter(r => r !== outside), outside, priced: ranked != null }
})
const ladderRows = computed(() => split.value.ladder)
const specialRows = computed(() => split.value.special)
const hasPriceLadder = computed(() => split.value.priced)

// Copy-look choices under the same plain names, price tiers first.
const copyRows = computed(() => {
  const named = [...ladderRows.value, ...specialRows.value].map(r => ({ tier: r.tier, look: r.look, label: r.label }))
  return named.length ? [...named, ...copyFrom.value.filter(t => !named.some(n => n.tier === t.tier))] : copyFrom.value
})

const gridRows = computed(() => {
  const doc = props.store.doc.value
  if (!doc) return []
  const rows = [...ladderRows.value]
  if (split.value.outside) rows.unshift(split.value.outside)
  return rows.map(r => {
    const all = blocksOf(doc, origin.value.type, r.tier)
    const first = all.find(b => !b.disabled) ?? all[0]
    return { ...r, key: r.tier, states: first ? levelStates(first, level.value) : [] }
  })
})

const whyLine = computed(() => {
  const v = verdict.value
  if (v.source === 'none') return 'No rule matches, so it drops with the game\'s default look.'
  if (v.source === 'safety') {
    const min = isPoe2Loot() ? lootPriceText(POE2_LOOT.safetyMinDiv * (props.store.prices.divine?.value ?? POE2_LOOT.divineFallback)) : `${props.config.safetyNet.minChaos}c`
    const net = `Your price safety net shows it: worth ${min} or more.`
    const b = behind.value?.final?.block
    if (!b || b.type === SAFETY_RULE_TYPE) return net
    return `${net} Without it: ${b.type?.startsWith('woke->') ? placeOf(b) : `NeverSink ${groupName(b.type)} › ${currentLabel.value}`}, ${behind.value!.visibility === 'Hide' ? 'hidden' : 'shown'}.`
  }
  if (v.source === 'own') return v.shown ? 'Your own rule for this item.' : 'Your own rule hides it.'
  if (v.source === 'woke') return `Woke rule: ${placeOf(final.value)}.`
  const tier = currentLabel.value
  return `NeverSink: ${groupName(final.value.type)} › ${tier}${v.hideFrom ? `, hidden from ${v.hideFrom} up` : ''}.`
})

function moveTo (tier: string) {
  if (tier === final.value.tier) return
  props.store.edit({ kind: 'move', type: origin.value.type, base: base.value, from: final.value.tier ?? '', to: tier })
}

const scope = ref<'item' | 'tier'>('item')
const scopeOptions = computed(() => {
  const count = tierBases.value.length
  return [
    { value: 'item', label: 'Just this item' },
    { value: 'tier', label: `Whole tier${count ? ` (${count} items)` : ''}` }
  ]
})

// ---- the tier's items: pick some, move them ----

// Every name the tier lists, most valuable first.
const tierBases = computed(() => {
  const doc = props.store.doc.value
  if (!doc || isOwn.value || !origin.value.type || !origin.value.tier) return []
  const all = blocksOf(doc, origin.value.type, origin.value.tier)
  const live = all.filter(b => !b.disabled)
  const names = new Set<string>()
  for (const b of live.length ? live : all) {
    for (const c of b.conditions) if (c.key === 'BaseType' && c.op === '==') c.values.forEach(v => names.add(v))
  }
  return byPrice([...names], priceOf)
})
const priceOf = (b: string) => basePrice(props.store.prices.lookup.value, origin.value.type, b)
const baseTip = (b: string) => baseTipRef(props.store.prices.breakdown.value, props.config.safetyNet.minChaos, origin.value.type, b)

const picked = ref<string[]>([])
const lastPicked = ref<string | null>(null)
// A move or an undo can take a picked item off the tier.
watch(tierBases, (list) => {
  if (picked.value.some(b => !list.includes(b))) picked.value = picked.value.filter(b => list.includes(b))
})
watch(() => `${origin.value.type}|${origin.value.tier}`, () => { picked.value = []; lastPicked.value = null })

function pickBase (b: string, e: MouseEvent) {
  picked.value = pickBases(tierBases.value, picked.value, b, e.shiftKey, lastPicked.value)
  lastPicked.value = b
}

// The tiers they can go to, under the names the rows above use.
const moveRows = computed(() => {
  const rows = [...(split.value.outside ? [split.value.outside] : []), ...ladderRows.value, ...specialRows.value]
  const doc = props.store.doc.value
  // The item matched a block that doesn't name it: the tiers are still there.
  if (!rows.length && doc && tierBases.value.length) {
    return moveTargets(doc, origin.value.type).filter(t => t !== origin.value.tier).map(t => row(tierInfo(t), tierLabel(t))).filter(r => !r.off)
  }
  return rows.filter(r => !r.current)
})

// Named as the rows above name the tiers.
const moveBases = useTierMove(props.store, {
  type: () => origin.value.type,
  from: () => origin.value.tier,
  label: (to) => moveRows.value.find(r => r.tier === to)?.label ?? tierLabel(to),
  after: () => { picked.value = [] }
})

function moveEntries (bases: () => string[]) {
  return moveRows.value.map(r => ({ label: r.label, labelStyle: labelCss(r.actions), icon: 'fas fa-share', action: () => { moveBases(bases(), r.tier) } }))
}

function bulkMoveMenu (e: MouseEvent) {
  const list = [...picked.value]
  openMenu(e, moveEntries(() => list))
}

function chipMenu (e: MouseEvent, b: string) {
  if (!moveRows.value.length) return
  e.preventDefault()
  openMenu(e, moveEntries(() => picked.value.includes(b) ? [...picked.value] : [b]))
}

// The rule's own style, before the look strip, so edits never compound.
const editLook = computed<StylePatch>(() => readStyle(ownActions(final.value)))
const editVisibility = computed<Visibility>(() => final.value.visibility)

function onPatch (patch: StylePatch) {
  if (scope.value === 'tier' && !isOwn.value) {
    props.store.edit({ kind: 'style', type: origin.value.type, tier: origin.value.tier, patch })
  } else {
    props.store.edit({ kind: 'item', type: origin.value.type, tier: origin.value.tier, base: base.value, visibility: editVisibility.value, patch, anchor: anchor.value })
  }
}

function onVisibility (v: Visibility) {
  if (scope.value === 'tier' && !isOwn.value) {
    props.store.edit({ kind: 'visibility', type: origin.value.type, tier: origin.value.tier, visibility: v })
  } else {
    props.store.edit({ kind: 'item', type: origin.value.type, tier: origin.value.tier, base: base.value, visibility: v, patch: {}, anchor: anchor.value })
  }
}

function removeOwnRule () {
  if (ownEdit.value) props.store.removeEdit(ownEdit.value.id)
}

// ---- one-key fixes (1-5) ----

function afterFix (text: string, undo: () => void) {
  toast(text, { undo: () => { undo(); props.store.save() } })
  // Saved now; outside town or hideout it waits for you to press Reload now.
  props.store.save()
}

// Lower/Raise walk the price tiers in rank order (t1, t2...) when the group
// has them, otherwise the tiers in file order.
// The keys walk the Value tier rows as shown when the item is on them.
const ladder = computed(() => {
  const rows = split.value.ladder
  if (rows.some(t => t.current)) return rows
  // Off the value ladder: up and down mean nothing, pick a row instead.
  return split.value.priced ? [] : moveTiers.value
})
const labelOf = (t: { tier: string, label?: string }) => t.label ?? tierLabel(t.tier)
const currentLabel = computed(() => [...ladderRows.value, ...specialRows.value, ...(split.value.outside ? [split.value.outside] : [])].find(r => r.current)?.label ?? tierName(final.value))
const tierIndex = computed(() => ladder.value.findIndex(t => t.tier === final.value.tier))
const shownNow = computed(() => props.match.visibility !== 'Hide')
const name = computed(() => base.value || props.facts.name)

// Rare weights decide it: the keys change its base's rank instead of tiers.
const wRow = computed(() => final.value.type === WEIGHT_TYPE ? weightRow(props.store, props.config, props.facts) : null)
function weightKeys (row: BaseRow) {
  const lower = rankStep(row.rank, 1)
  const higher = rankStep(row.rank, -1)
  return [
    { key: '1', label: "Don't care", title: `Rank ${row.name} as Don't care in Rare weights (a strong mark still shows it)`, disabled: row.rank === 'rj', run: () => setWeightRank(props.config, row, 'rj') },
    { key: '2', label: 'Lower rank', title: lower ? `${row.name}: ${WEIGHT_LABEL[row.rank]} → ${WEIGHT_LABEL[lower]}` : 'Already the lowest rank', disabled: !lower, run: () => lower && setWeightRank(props.config, row, lower) },
    { key: '3', label: 'Raise rank', title: higher ? `${row.name}: ${WEIGHT_LABEL[row.rank]} → ${WEIGHT_LABEL[higher]}` : 'Already the top rank', disabled: !higher, run: () => higher && setWeightRank(props.config, row, higher) }
  ]
}

const quick = computed(() => {
  const own = baseQuick.value
  return wRow.value ? [...weightKeys(wRow.value.row), ...own.slice(3)] : own
})
const baseQuick = computed(() => {
  const i = tierIndex.value
  const lower = i >= 0 ? ladder.value[i + 1] : undefined
  const higher = i > 0 ? ladder.value[i - 1] : undefined
  const canOwn = Boolean(base.value && origin.value.type && origin.value.tier)
  return [
    {
      key: '1',
      label: shownNow.value ? 'Hide' : 'Hidden',
      title: `Hide ${name.value} from now on (own rule, just this item)`,
      disabled: !canOwn || !shownNow.value,
      run: () => afterFix(`Hid ${name.value}`, props.store.editWithUndo({ kind: 'item', type: origin.value.type, tier: origin.value.tier, base: base.value, visibility: 'Hide', patch: {}, anchor: anchor.value }))
    },
    {
      key: '2',
      label: 'Lower',
      arrow: 'fas fa-arrow-down',
      title: lower ? `Move to ${labelOf(lower)}${lower.off ? ' (off at this strictness, so it goes where that tier\'s items go, usually hidden)' : ''}` : (split.value.outside ? 'Not on a value tier: pick one in the list' : 'Already in the lowest tier, or this rule doesn\'t list items by name'),
      disabled: !lower,
      run: () => lower && afterFix(`${name.value}: ${currentLabel.value} → ${labelOf(lower)}${lower.off ? ' (off at this strictness)' : ''}`, props.store.editWithUndo({ kind: 'move', type: origin.value.type, base: base.value, from: final.value.tier ?? '', to: lower.tier }))
    },
    {
      key: '3',
      label: 'Raise',
      arrow: 'fas fa-arrow-up',
      title: higher ? `Move to ${labelOf(higher)}${higher.off ? ' (off at this strictness, so it goes where that tier\'s items go, usually hidden)' : ''}` : (split.value.outside ? 'Not on a value tier: pick one in the list' : 'Already in the top tier, or this rule doesn\'t list items by name'),
      disabled: !higher,
      run: () => higher && afterFix(`${name.value}: ${currentLabel.value} → ${labelOf(higher)}${higher.off ? ' (off at this strictness)' : ''}`, props.store.editWithUndo({ kind: 'move', type: origin.value.type, base: base.value, from: final.value.tier ?? '', to: higher.tier }))
    },
    {
      key: '4',
      label: 'Own look',
      title: 'Change the look of just this item below',
      disabled: !canOwn,
      run: () => { scope.value = 'item'; lookSection.value?.scrollIntoView({ block: 'nearest', behavior: 'smooth' }) }
    },
    {
      key: '5',
      label: 'Always show',
      title: 'Own rule that shows this item at every strictness and after NeverSink updates',
      disabled: !canOwn || (isOwn.value && ownEdit.value?.visibility === 'Show'),
      run: () => afterFix(`${name.value} always shows`, props.store.editWithUndo({ kind: 'item', type: origin.value.type, tier: origin.value.tier, base: base.value, visibility: 'Show', patch: shownNow.value ? {} : SAFETY_LOOK, anchor: anchor.value, pin: true }))
    }
  ]
})

const lookSection = ref<HTMLElement | null>(null)
const panel = ref<InstanceType<typeof WPanel> | null>(null)
// Undo here only takes back what was changed on this card, for this item
// (card-undo.ts), never older steps of the editor's list.
const cardUndo = useCardUndo(props.store, () => [props.facts, props.config, configTaken.value])
const lastStep = cardUndo.last
const canUndo = computed(() => props.store.dirty.value && cardUndo.canUndo.value)
// Ctrl + Z / Ctrl + Y step through this card's changes, and Ctrl + S saves
// (Guy 2026-11-28).
const windowKeys = useWindowKeys(() => panel.value?.el, {
  undo: cardUndo.undo,
  redo: cardUndo.redo,
  save (repeat) {
    if (!repeat && props.store.dirty.value && !props.store.saving.value) props.store.save({ reloadNow: true }).catch(() => {})
  }
}, { shown: () => cardShown(panel.value?.el, props.config.wmWants === 'show') })

// The rule that decided the item, in the editor: the Drop tiers tab for the
// table's own rules, the rule itself for anything else.
// The rule behind the safety net, as "Show this rule in the editor" uses: the
// net's own rules aren't in the rule list.
const canGoTo = computed(() => {
  const b = ruleMatch.value.final?.block
  return !!(b?.type && b.tier && !b.tier.startsWith('#'))
})
const goToLabel = computed(() => {
  const b = ruleMatch.value.final?.block
  return b ? placeOf(b) : 'its rule'
})
// The card's own changes (card-undo.ts): the count, and the names on hover.
const unsavedCount = computed(() => {
  const n = cardUndo.steps.value.length
  return `${n} change${n === 1 ? '' : 's'}`
})
const unsavedList = computed(() => cardUndo.steps.value.slice(-12).join('\n'))
function goToRule () {
  const b = ruleMatch.value.final?.block
  if (!b?.type || !b.tier || b.tier.startsWith('#')) { emit('open-editor'); return }
  // A step rule, or a normal map's tier rule, opens the item's own row on the Loot tab.
  if (lootStep(b) || ((plainMap.value || /^map(\d+|floor)$/.test(b.tier ?? '')) && lootPlace.value)) { emit('open-editor', { type: CURRENCY_TYPE, tier: `cat:${lootPlace.value!.cat}:${lootPlace.value!.name}` }); return }
  // PoE 2's waystones have no Loot rows: any of our own map or waystone
  // rules opens the Waystones page (Guy 2026-12-15: Go to rule did little).
  if (b.type === OWN_REST_TYPE && /^maps/.test(b.tier)) { emit('open-editor', { type: CURRENCY_TYPE, tier: 'mapfloor' }); return }
  emit('open-editor', { type: b.type, tier: b.tier })
}

// Keys reach the overlay only while it has focus (card-keys.ts).
// A card key is the card's even when it can't act now (greyed out): it
// mustn't fall through to typing a search (TabBar's type-to-search).
const { focused } = useCardKeys(() => panel.value?.el, (key) => {
  // As unidentified has no keys of its own: the item's 1-5 wait for its tab.
  if (canTry.value && tryOn.value && key !== 'g' && key !== 'G') return /^[1-5]$/.test(key)
  if (key === 'g' || key === 'G') {
    if (canGoTo.value) goToRule()
    return true
  }
  return runCardKey(quick.value, key)
}, () => props.config.wmWants === 'show')

</script>

<style module>
.chg { text-decoration: underline dotted; text-underline-offset: 3px; cursor: help; }
.body {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 10px var(--w-pad);
}
.itemName {
  font-family: var(--w-head);
  font-size: var(--w-fs-lg);
  line-height: 1.15;
  /* A long name takes a second line, then ends in "…". */
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  overflow: hidden;
}
.unique { color: #af6025; }
.rare { color: #ffff77; }
.magic { color: #8888ff; }
.itemIcon { --w-icon-lg: 40px; flex: none; object-fit: contain; }
/* The (i) icons show only while the title's help switch is on. */
.body:not([data-altf-help-on]) :global(.w-info) { display: none; }
.helpOn { color: var(--w-accent); }
.maybe { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; margin-top: -4px; }
.maybeChip {
  display: inline-flex; align-items: center; gap: 5px;
  padding: 2px 9px; border-radius: 999px;
  border: 1px solid color-mix(in srgb, var(--w-warn) 55%, transparent);
  background: color-mix(in srgb, var(--w-warn) 12%, transparent);
  color: var(--w-warn); font-size: var(--w-fs-xs); font-weight: 600; cursor: pointer;
}
.section {
  display: flex;
  flex-direction: column;
  gap: 5px;
}
.label {
  padding: 0;
}
.tierRow {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 3px 8px;
  background: var(--w-panel-2);
  border: 1px solid var(--w-line-soft);
  border-radius: var(--w-r-sm);
  color: var(--w-fg);
  text-align: left;
  cursor: pointer;
}
.tierRow:hover {
  border-color: var(--w-line-strong);
}
.current {
  background: var(--w-accent-soft);
  border-color: var(--w-line-strong);
}
.tierName {
  width: 5.5rem;
  flex-shrink: 0;
  font-size: var(--w-fs-sm);
  color: var(--w-fg);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.verdict {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px 10px;
  background: var(--w-panel-2);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
}
.fold {
  display: flex;
  flex-direction: column;
  gap: 5px;
  border-top: 1px solid var(--w-line-soft);
  padding-top: 6px;
}
.foldHead {
  color: var(--w-dim);
  font-size: var(--w-fs-sm);
}
.foldHead:hover {
  color: var(--w-fg);
}
.specialName {
  font-size: var(--w-fs-sm);
  color: var(--w-fg);
  min-width: 0;
}
.specialName small, .tierName small {
  display: block;
  white-space: normal;
  color: var(--w-faint);
  font-size: var(--w-fs-xs);
  line-height: 1.15;
}
.ruleBtn {
  display: inline-flex; align-items: center; gap: 5px; min-width: 0; max-width: 100%; margin-left: auto;
  padding: 3px 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm);
  background: var(--w-panel-3); color: var(--w-fg); font-size: var(--w-fs-xs); cursor: pointer;
}
.ruleBtn:hover { border-color: var(--w-line-strong); }
.goTo {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  flex: none;
  padding: 5px 10px;
  border-radius: var(--w-r-sm);
  border: 1px solid #e0b860;
  background: rgb(224 184 96 / 16%);
  color: #f3d48a;
  font-size: var(--w-fs-sm, 13px);
  cursor: pointer;
}
.goTo:hover { background: rgb(224 184 96 / 26%); }
.cap {
  font-family: var(--w-mono);
  font-weight: 600;
  font-size: var(--w-fs-xs);
  padding: 0 5px;
  border: 1px solid var(--w-line-strong);
  border-bottom-width: 2px;
  border-radius: var(--w-r-sm);
}
.bulkBar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  padding: 4px 6px;
  background: var(--w-panel-3);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
}
.num {
  width: 3.2rem;
  background: var(--w-panel-2);
  color: var(--w-fg);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  padding: 1px 4px;
}
.tabs { display: flex; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); overflow: hidden; }
.tabs button { flex: 1; height: 1.9rem; border: 0; background: transparent; color: var(--w-text-dim); font: inherit; font-size: var(--w-fs-sm, 13px); font-weight: 600; cursor: pointer; }
.tabs button + button { border-left: 1px solid var(--w-line); }
.tabSub { font-weight: 400; color: var(--w-dim); }
.tabs button[aria-selected='true'] { background: rgb(224 184 96 / 16%); color: #f3d48a; }
</style>
