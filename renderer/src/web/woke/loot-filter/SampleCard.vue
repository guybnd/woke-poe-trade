<template>
  <WPanel ref="panel" :keys="windowKeys.help" title="Filter rule for this item" size-key="sample" width="27rem" max-height="85vh">
    <template #actions>
      <span class="w-faint text-xs">{{ store.doc.value?.version ?? '' }}</span>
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
    <div :class="$style.body">
      <div class="flex items-center gap-2">
        <span :class="$style.itemName" class="w-trunc grow" data-no-item-tip="the item the player is checking, which they are hovering in game">{{ facts.name || facts.baseType }}</span>
        <button v-if="cardRow && canGoTo" type="button" :class="$style.goTo" class="w-focusable" :title="`Open the editor on ${goToLabel} (G)`" data-currency-card-goto @click="goToRule">
          <span :class="$style.cap" :style="focused ? '' : 'opacity: .55'">G</span> Go to rule ›
        </button>
        <label v-else class="flex items-center gap-1 text-xs w-dim" title="AreaLevel conditions use this. It follows the last map or zone you entered.">
          Area lvl
          <input class="w-input" v-model.number="areaLevelModel" type="number" min="1" max="86" :class="$style.num">
        </label>
      </div>

      <!-- A Loot tab row's card says all of this itself (Guy's M4). -->
      <div v-if="!cardRow" :class="$style.verdict">
        <div class="flex items-center gap-2">
          <span v-if="maybeShown" :style="{ fontSize: 'var(--w-fs-lg)', color: 'var(--w-warn)' }" title="A rule above may show it, but the copy doesn't say enough to be sure">? Probably shows</span>
          <span v-else :class="verdict.shown ? 'w-up' : 'w-down'" :style="{ fontSize: 'var(--w-fs-lg)' }">{{ verdict.shown ? '✓ Shows' : '✗ Hidden' }}</span>
          <LabelPreview :text="facts.baseType ?? facts.name" :actions="match.actions" :visibility="match.visibility" :scale="1.15" />
          <span class="grow" />
          <button v-if="canGoTo" type="button" :class="$style.goTo" class="w-focusable" :title="`Open the editor on ${goToLabel} (G)`" @click="goToRule">
            <span :class="$style.cap" :style="focused ? '' : 'opacity: .55'">G</span> Go to rule ›
          </button>
        </div>
        <div class="text-xs w-dim">{{ whyLine }}</div>
        <div v-for="u in match.uncertain.slice(0, 2)" :key="u.block.index" class="text-xs" style="color: var(--w-warn);">
          Might be caught earlier by {{ placeOf(u.block) }} (can't tell {{ unknownKeys(u).join(', ') }} from the copy).
        </div>
      </div>
      <template v-else>
        <div v-for="u in match.uncertain.slice(0, 2)" :key="u.block.index" class="text-xs" style="color: var(--w-warn);">
          Might be caught earlier by {{ placeOf(u.block) }} (can't tell {{ unknownKeys(u).join(', ') }} from the copy).
        </div>
      </template>

      <CurrencyCard v-if="isCurrency" :store="store" :config="config" :name="facts.baseType ?? facts.name" :stack="facts.stackSize ?? 1"
        :gem="/ Gems$/.test(facts.itemClass ?? '') ? { level: facts.gemLevel ?? 1, quality: facts.quality ?? 0, corrupted: !!facts.corrupted } : null" :rule="match.final?.block.conditions ?? null" :facts="facts"
        :tier="plainMap ? 'mapfloor' : match.final?.block.tier ?? null" :note="match.final?.block.comment ?? null"
        @open-tab="(cat, name) => emit('open-editor', { type: CURRENCY_TYPE, tier: `cat:${cat}:${name}` })"
        @open-rule="tier => emit('open-editor', { type: CURRENCY_TYPE, tier })" @place="p => lootPlace = p" @uniques="v => cardUniques = v" @row="v => cardRow = v" />
      <div v-if="match.final && !isCurrency" :class="$style.keys" role="toolbar" aria-label="Quick fixes">
        <button v-for="q in quick" :key="q.key" type="button" class="w-focusable" :class="[$style.key, { [$style.keyOff]: q.disabled }]"
          :disabled="q.disabled" :title="q.title" @click="q.run()">
          <span :class="$style.cap" :style="focused ? '' : 'opacity: .55'">{{ q.key }}</span>
          <span>{{ q.label }}</span>
        </button>
      </div>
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
            <table :class="$style.grid">
              <thead>
                <tr>
                  <th />
                  <th v-for="(s, l) in LEVEL_SHORT" :key="s" :class="{ [$style.now]: l === level }" :title="LEVEL_NAMES[l]">{{ s }}</th>
                </tr>
              </thead>
              <tbody>
                <tr v-for="r in gridRows" :key="r.tier" :class="{ [$style.gridCur]: r.current }">
                  <td>{{ r.label }}<span v-if="r.current" class="w-accent"> ◂</span></td>
                  <td v-for="(st, l) in r.states" :key="l" :class="{ [$style.now]: l === level }" :title="`${LEVEL_NAMES[l]}: ${st === 'shows' ? 'shows' : st === 'hidden' ? 'hidden' : 'rule off'}`">
                    <span :class="[$style.dot, st === 'hidden' && $style.dotHidden, st === 'off' && $style.dotOff]" />
                  </td>
                </tr>
              </tbody>
            </table>
            <div class="text-xs w-faint">● shows · ○ hidden · – rule off at that level.{{ verdict.source === 'safety' ? ' Your safety net shows it at every level.' : '' }}</div>
          </template>
        </div>

        <div v-if="!ladderRows.length && !isOwn && !final.tier?.startsWith('#') && final.type !== SAFETY_RULE_TYPE && final.type !== WEIGHT_TYPE && !isCurrency" class="text-xs w-dim">
          This rule doesn't list items by name, so it can't move tiers. Change its look, or give the item its own rule.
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

        <div v-if="!cardRow" :class="$style.fold">
          <WFoldHead fold="alt-f.rule" :class="$style.foldHead">
            <span>Rule: {{ final.type?.startsWith('woke->') || isOwn ? placeOf(final) : `${groupName(final.type)} › ${currentLabel}` }}</span><span class="w-faint ml-auto">{{ final.added ? 'added' : `line ${final.line}` }}</span>
          </WFoldHead>
          <template v-if="open.rule">
            <div :class="$style.conds">
              <div v-for="(c, i) in ruleMatch.final!.conditions" :key="i" class="w-trunc">
                <span :class="tri(c.result).cls">{{ tri(c.result).icon }}</span>
                {{ conditionText(c.condition) }}
              </div>
            </div>
            <div v-if="match.layers.length" class="text-xs w-dim">
              Also styled by: {{ match.layers.map(l => placeOf(l.block)).join(', ') }}
            </div>
            <WButton v-if="final.type && final.tier && !final.tier.startsWith('#')" size="sm" variant="ghost" icon="fas fa-external-link-alt" style="align-self: flex-start;"
              @click="emit('open-editor', { type: final.type, tier: final.tier })">Show this rule in the editor</WButton>
          </template>
        </div>

        <div v-if="alsoIn.length && !cardRow" :class="$style.fold">
          <WFoldHead fold="alt-f.also" :class="$style.foldHead"><span>Also listed in {{ alsoIn.length }} other {{ alsoIn.length === 1 ? 'rule' : 'rules' }}</span></WFoldHead>
          <div v-if="open.also" class="flex flex-wrap items-center gap-1">
            <WChip v-for="a in alsoIn" :key="a.type + a.tier" clickable @click="emit('open-editor', { type: a.type, tier: a.tier })">{{ placeOf(a) }}</WChip>
          </div>
        </div>

        <div v-if="!isCurrency" ref="lookSection" :class="$style.section">
          <div class="w-group-label" :class="$style.label">Change the look</div>
          <WSegmented v-if="!isOwn" v-model="scope" :options="scopeOptions" />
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
            @patch="onPatch" @visibility="onVisibility" />
          <WButton v-if="isOwn" size="sm" variant="ghost" icon="fas fa-undo" @click="removeOwnRule">Remove my own rule for this item</WButton>
        </div>
      </template>
    </div>

    <template #footer>
      <div class="flex items-center gap-2 w-full">
        <!-- The editor's footer (Guy's layout A): Unsaved · N changes, the list on hover. -->
        <span class="text-xs grow min-w-0 truncate" :class="store.error.value ? '' : 'w-dim'" :style="store.error.value ? 'color: var(--w-down)' : ''" :title="store.dirty.value && unsavedList ? unsavedList : undefined" data-filter-card-status>
          <template v-if="store.error.value">{{ store.error.value }}</template>
          <template v-else-if="store.dirty.value">Unsaved · <u :class="$style.chg">{{ unsavedCount }}</u></template>
          <template v-else>{{ store.pendingReload.value ? 'Saved, not in the game until you reload' : (store.lastSaved.value ? 'Saved' : '') }}</template>
        </span>
        <!-- Undo with its key, while there's a change (Guy's U2, 2026-11-29). -->
        <WButton v-if="canUndo" size="sm" variant="ghost" icon="fas fa-undo" :title="`Undo: ${lastStep}`" data-filter-card-undo @click="cardUndo.undo()">Undo <WKbd keys="Ctrl + Z" /></WButton>
        <!-- Go to rule opens the editor, and Save + reload reloads (Guy's M4). -->
        <WButton v-if="!canGoTo" size="sm" variant="ghost" @click="emit('open-editor')">Open editor</WButton>
        <WButton size="sm" variant="primary" :disabled="store.saving.value" data-filter-card-save @click="store.save({ reloadNow: true })">{{ config.reloadViaChat ? 'Save + reload' : 'Save' }} <WKbd keys="Ctrl + S" /></WButton>
      </div>
    </template>
  </WPanel>
</template>

<script setup lang="ts">
import { conditionWords } from './ladder'
import { computed, defineAsyncComponent, onMounted, onUnmounted, reactive, ref, watch } from 'vue'
import { CSTEP_NAMES, CURRENCY_TYPE } from './currency-settings'
import { OWN_REST_TYPE } from './own-base'
import { useFold } from '../ui/fold'
import WFoldHead from '../ui/WFoldHead.vue'
import { useWindowKeys } from '../ui/window-keys'
import { hintsOff, isHintDone } from '../shared/hints'
import { useCardUndo } from './card-undo'
import { ALTF_TOUR, ALTF_TOUR_STEPS } from './filter-tour'
import { WPanel, WBanner, WButton, WSegmented, WChip, WKbd, openMenu, toast } from '../ui'
import TierItemChips from './TierItemChips.vue'
import { basePrice } from './economy'
import { baseTipRef } from './base-tip'
import { labelCss } from './label-style'
import { SAFETY_LOOK, SAFETY_RULE_TYPE } from './safety'
import { hasSpecialLabel, hideFromLabel, isPlainTier, levelStates, ladderLabel, levelOf, priceLadder, specialLabel, tierNeeds, verdictOf } from './item-panel'
import LabelPreview from './LabelPreview.vue'
import DropUniques from './DropUniques.vue'
import StyleEditor from './StyleEditor.vue'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { ItemFacts } from './item-facts'
import { matchItem, sameRule } from './match'
import type { BlockMatch, MatchResult, Tri } from './match'
import { formatCondition, ruleLabel, tierName } from './parse'
import { tierLabel } from './names'
import { useTierMove } from './tier-move'
import type { FilterCondition, Visibility } from './parse'
import { LEVEL_NAMES, LEVEL_SHORT } from './strictness'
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
const placeOf = (r: { type: string | null, tier: string | null }) => {
  const m = lootStep(r)
  return m ? `Loot › ${lootPlace.value!.catName}, ${CSTEP_NAMES[Number(m[1])]}` : ruleLabel(r.type, r.tier)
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
// Hidden by the rule we're sure of, but a showing rule above might catch it
// first (its item tier isn't in the copy): never claim "Hidden" then.
const maybeShown = computed(() => !verdict.value.shown && props.match.uncertain.some(u => u.block.visibility !== 'Hide'))
const open = reactive({ special: useFold('alt-f.special'), rule: useFold('alt-f.rule'), also: useFold('alt-f.also'), grid: useFold('alt-f.grid') })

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
    return { ...r, states: first ? levelStates(first, level.value) : [] }
  })
})

const whyLine = computed(() => {
  const v = verdict.value
  if (v.source === 'none') return 'No rule matches, so it drops with the game\'s default look.'
  if (v.source === 'safety') {
    const net = `Your price safety net shows it: worth ${props.config.safetyNet.minChaos}c or more.`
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
      title: lower ? `Move to ${labelOf(lower)}${lower.off ? ' (off at this strictness, so it goes where that tier\'s items go, usually hidden)' : ''}` : (split.value.outside ? 'Not on a value tier: pick one in the list' : 'Already in the lowest tier, or this rule doesn\'t list items by name'),
      disabled: !lower,
      run: () => lower && afterFix(`${name.value}: ${currentLabel.value} → ${labelOf(lower)}${lower.off ? ' (off at this strictness)' : ''}`, props.store.editWithUndo({ kind: 'move', type: origin.value.type, base: base.value, from: final.value.tier ?? '', to: lower.tier }))
    },
    {
      key: '3',
      label: 'Raise',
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
const cardUndo = useCardUndo(props.store, () => [props.facts, props.config])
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
})
const focused = ref(document.hasFocus())
const onFocus = () => { focused.value = true }
// The last click landed in another overlay window: keys are for that one now.
let clickedAway = false
// A chip's menu (StateChip) is drawn outside the card but belongs to it.
const onPointer = (e: PointerEvent) => { clickedAway = !panel.value?.el?.contains(e.target as Node) && !(e.target as Element | null)?.closest?.('[data-state-chip-menu]') }
const onBlur = () => { focused.value = false }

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
// Since the last save, the editor's list (store.unsavedSteps): the count, and the names on hover.
const unsavedCount = computed(() => {
  const n = props.store.unsavedSteps.value.length || 1
  return `${n} change${n === 1 ? '' : 's'}`
})
const unsavedList = computed(() => props.store.unsavedSteps.value.slice(0, 12).map(x => x.label).join('\n'))
function goToRule () {
  const b = ruleMatch.value.final?.block
  if (!b?.type || !b.tier || b.tier.startsWith('#')) { emit('open-editor'); return }
  // A step rule, or a normal map's tier rule, opens the item's own row on the Loot tab.
  if (lootStep(b) || ((plainMap.value || /^map(\d+|floor)$/.test(b.tier ?? '')) && lootPlace.value)) { emit('open-editor', { type: CURRENCY_TYPE, tier: `cat:${lootPlace.value!.cat}:${lootPlace.value!.name}` }); return }
  emit('open-editor', { type: b.type, tier: b.tier })
}

// Keys reach the overlay only while it has focus, so they never drink a flask.
function onKey (e: KeyboardEvent) {
  if (e.ctrlKey || e.altKey || e.metaKey || e.repeat) return
  const t = e.target as HTMLElement | null
  if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable)) return
  // Only for this card: a key pressed in another overlay window mustn't edit
  // and save the filter for an item you looked at earlier.
  if (clickedAway || (t && t !== document.body && t !== document.documentElement && !panel.value?.el?.contains(t))) return
  // A card key is the card's even when it can't act now (greyed out): it
  // mustn't fall through to typing a search (TabBar's type-to-search).
  if (e.key === 'g' || e.key === 'G') {
    e.preventDefault()
    if (canGoTo.value) goToRule()
    return
  }
  const q = quick.value.find(x => x.key === e.key)
  if (!q) return
  e.preventDefault()
  if (!q.disabled) q.run()
}
onMounted(() => {
  window.addEventListener('keydown', onKey)
  window.addEventListener('focus', onFocus)
  window.addEventListener('blur', onBlur)
  window.addEventListener('pointerdown', onPointer, true)
})
onUnmounted(() => {
  window.removeEventListener('keydown', onKey)
  window.removeEventListener('focus', onFocus)
  window.removeEventListener('blur', onBlur)
  window.removeEventListener('pointerdown', onPointer, true)
})

function tri (r: Tri) {
  if (r === true) return { icon: '✓', cls: 'w-up' }
  if (r === false) return { icon: '✗', cls: 'w-down' }
  return { icon: '?', cls: 'w-faint' }
}

function conditionText (c: FilterCondition): string {
  if (c.key === 'BaseType' && c.values.length > 3) {
    const hit = c.values.find(v => v === base.value || base.value.includes(v))
    return `Item: ${hit ? `${hit} and ` : ''}${hit ? c.values.length - 1 : c.values.length} more`
  }
  // Every mod name, so the card shows which of the item's mods hit.
  return c.key === 'HasExplicitMod' ? formatCondition(c) : conditionWords(c)
}

function unknownKeys (m: BlockMatch): string[] {
  return [...new Set(m.conditions.filter(c => c.result === null).map(c => c.condition.key))]
}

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
}
.section {
  display: flex;
  flex-direction: column;
  gap: 5px;
}
.label {
  padding: 0;
}
.conds {
  font-family: var(--w-mono);
  font-size: var(--w-fs-xs);
  color: var(--w-dim);
  line-height: 1.6;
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
.grid {
  border-collapse: collapse;
  font-size: var(--w-fs-xs);
}
.grid th {
  font-weight: normal;
  font-family: var(--w-mono);
  color: var(--w-faint);
  padding: 1px 0;
}
.grid td {
  text-align: center;
  padding: 3px 0;
  border-top: 1px solid var(--w-line-soft);
}
.grid td:first-child {
  text-align: left;
  padding-right: 6px;
  white-space: nowrap;
  color: var(--w-fg);
}
.grid .now {
  background: var(--w-accent-soft);
  color: var(--w-accent);
}
.gridCur td {
  background: var(--w-panel-2);
}
.dot {
  display: inline-block;
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--w-up);
}
.dotHidden {
  background: transparent;
  border: 1px solid var(--w-faint);
}
.dotOff {
  width: 8px;
  height: 1px;
  border-radius: 0;
  background: var(--w-faint);
}
.keys {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 4px;
}
.key {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  padding: 4px 2px;
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  background: var(--w-panel-2);
  color: var(--w-fg);
  font-size: var(--w-fs-xs);
  cursor: pointer;
}
.key:hover:not(:disabled) {
  border-color: var(--w-accent);
}
.keyOff {
  opacity: 0.4;
  cursor: default;
}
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
</style>
