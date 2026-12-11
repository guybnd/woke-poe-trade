<template>
  <!-- Alt+F in PoE 2: the item's label as the filter shows it, the rule that
       takes it, and its group's ruler with that step open. -->
  <WPanel ref="panel" :keys="windowKeys.help" title="Filter rule for this item" icon="wisdom" width="26rem" max-height="85vh" :resizable="false" data-loot2-card>
    <!-- The first Alt+F's cards (altf-tour.ts), as PoE 1's. -->
    <TourCard v-if="tourOn" :steps="POE2_ALTF_TOUR_STEPS" :tour="POE2_ALTF_TOUR" label="Alt+F tour" scope="[data-loot2-card] " need-first data-altf-tour @end="tourOn = false" />
    <div :class="$style.body">
      <div :class="$style.label" data-no-item-tip="the item's own label, its name is a sample">
        <LabelPreview :text="facts.name || facts.baseType || 'Item'" :actions="match?.actions ?? []" :visibility="match?.visibility ?? 'Show'" :scale="1.4" />
      </div>
      <!-- The item's own poe.ninja price (PoE 1's card has it in its rows). -->
      <div v-if="chaos != null" class="flex items-center gap-2 text-sm" data-loot2-price>
        <span class="w-dim">Worth</span>
        <WPrice :chaos="chaos" :divine="ninja.xchgRate.value" />
        <span class="w-faint text-xs">poe.ninja{{ stackNote }}</span>
      </div>
      <div v-if="!store.doc.value" class="text-xs w-dim">
        <WSkeleton v-if="store.loading.value" :rows="2" />
        <template v-else>{{ store.error.value ?? 'No filter loaded yet.' }}</template>
      </div>
      <template v-else-if="block && section">
        <div class="text-sm" data-loot2-rule>
          <b>{{ match?.visibility === 'Hide' ? 'Hidden' : 'Shown' }}</b> by {{ section.name }} › {{ step?.name ?? block.tier }}
          <span v-if="state.vis[`${block.type}|${block.tier}`]" class="w-faint text-xs">(your change)</span>
        </div>
        <Loot2Section :key="`${section.type}:${block.tier}`" :section="section" :store="store" :state="state" :focus-tier="block.tier" :needle-item="base" />
        <div v-if="canMove" class="flex items-center gap-2">
          <WButton size="sm" variant="ghost" icon="fas fa-arrows-alt-h" data-loot2-move data-no-item-tip="a button; the label above carries the item" @click="moveMenu">Move {{ base }} to…</WButton>
        </div>
      </template>
      <div v-else-if="ownRule" class="text-sm" data-loot2-own-hit>
        <b>{{ match?.visibility === 'Hide' ? 'Hidden' : 'Shown' }}</b> by your rule “{{ ownRule.name }}”, above NeverSink's.
      </div>
      <div v-else-if="block?.type === BUILD_RULE_TYPE" class="text-sm" data-loot2-build-rule>
        <b>{{ match?.visibility === 'Hide' ? 'Hidden' : 'Shown' }}</b> by your PoB build's rule: {{ block.comment?.replace(/^.*woke: /, '').replace(/ \(build:.*$/, '') }}.
        <span class="w-faint text-xs">Turn it off in PoB builds › Filter.</span>
      </div>
      <div v-else-if="block" class="text-sm">
        {{ match?.visibility === 'Hide' ? 'Hidden' : 'Shown' }} by a rule with no NeverSink tag (line {{ block.line }}).
      </div>
      <div v-else class="text-sm">No rule takes it: the game shows its plain label.</div>
      <div v-if="match?.uncertain.length" class="text-xs w-dim" data-loot2-unsure>
        {{ match.uncertain.length }} rule{{ match.uncertain.length === 1 ? '' : 's' }} above might take it instead: the item text doesn't say {{ unsureKeys }}.
      </div>

      <!-- PoE 1's quick fixes 1-5 (card-keys.ts): hide, lower, raise, its own rule, always show. -->
      <template v-if="store.doc.value && base">
        <CardKeyBar :keys="quick" :focused="focused" data-loot2-keys />
        <div v-if="!focused" class="text-xs w-faint" style="margin-top: -4px;">Move the mouse onto this card, then press 1-5.</div>
      </template>

      <!-- A rare's rank on the Gear page (PoE 1's gear rank strip). -->
      <div v-if="rank" :class="$style.strip" data-loot2-rank>
        <div class="flex items-center gap-2">
          <span class="w-group-label">Gear rank</span>
          <span class="text-xs w-dim grow">{{ rank.mine ? `Yours. NeverSink's: ${rankName(rank.ns)}` : "NeverSink's" }}</span>
        </div>
        <div class="flex flex-wrap gap-1">
          <button v-for="r in RANKS" :key="r" type="button" :class="[$style.lane, rank.rank === r && $style.laneOn]" :aria-pressed="rank.rank === r" :data-loot2-rank-pick="r"
            :title="rank.rank === r ? `${base} is ${rankName(r)} now` : `Rank ${base} ${rankName(r)} on the Gear page, at every strictness${r === rank.ns ? ' (NeverSink\'s own)' : ''}`"
            @click="setRank(r)">{{ rankName(r) }}</button>
        </div>
      </div>

      <!-- An unidentified unique: what it can be (PoE 1's "Can be"). -->
      <UniquesOnBase v-if="canBe.length" :rows="canBe" title="Can be" :divine="ninja.xchgRate.value ?? null" :limit="6" :reset-key="base" data-loot2-can-be />

      <!-- Why: the rule's conditions, ticked and crossed (PoE 1's Rule fold). -->
      <div v-if="match?.final" :class="$style.fold" data-loot2-conds>
        <WFoldHead fold="alt-f2.rule" :start-open="true" :class="$style.foldHead">
          <span class="w-trunc">Why: {{ place }}</span><span class="w-faint ml-auto">{{ match.final.block.added ? 'added' : `line ${match.final.block.line}` }}</span>
        </WFoldHead>
        <CondList v-if="open.rule" :conditions="match.final.conditions" :base="base" hover />
      </div>

      <!-- Where it lands at each strictness: each level's own file, with your changes. -->
      <div v-if="match?.final && state.ns.version" :class="$style.fold" data-loot2-grid>
        <WFoldHead fold="alt-f2.grid" :start-open="true" :class="$style.foldHead"><span>By strictness</span></WFoldHead>
        <template v-if="open.grid">
          <LevelGrid v-if="gridRow" :rows="[gridRow]" :level="state.ns.level" />
          <WSkeleton v-else :rows="1" />
          <div class="text-xs w-faint">● shows · ○ hidden{{ gridRow?.states.includes('off') ? " · – couldn't read that level" : '' }}.{{ hideAt ? ` Hidden from ${hideAt} up.` : '' }}</div>
        </template>
      </div>
    </div>
    <template #footer>
      <WButton size="sm" variant="ghost" @click="emit('open-editor', block?.type && block.tier ? { type: block.type, tier: block.tier } : undefined)">Open editor</WButton>
      <span class="grow" />
      <!-- Undo takes back only this card's changes for this item (card-undo.ts). -->
      <WButton v-if="canUndo" size="sm" variant="ghost" icon="fas fa-undo" :title="`Undo: ${cardUndo.last.value}`" data-loot2-undo @click="undoCard()">Undo <WKbd keys="Ctrl + Z" /></WButton>
      <WButton v-if="store.dirty.value && state.savedSig != null" size="sm" variant="primary" data-loot2-save @click="saveAndReload">Save and reload</WButton>
      <WButton size="sm" variant="ghost" @click="emit('close')">Close</WButton>
    </template>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, reactive, ref } from 'vue'
import { WButton, WKbd, WPanel, WPrice, WSkeleton, openMenu, toast } from '../../ui'
import { useWindowKeys } from '../../ui/window-keys'
import { useCardUndo } from '../card-undo'
import { cardShown, runCardKey, useCardKeys } from '../card-keys'
import type { CardKey } from '../card-keys'
import CardKeyBar from '../CardKeyBar.vue'
import { readStyle } from '../edits'
import { ownActions } from '../look'
import { SAFETY_LOOK } from '../safety'
import WFoldHead from '../../ui/WFoldHead.vue'
import { useFold } from '../../ui/fold'
import { ITEM_BY_REF } from '@/assets/data'
import type { ParsedItem } from '@/parser'
import { usePoeninja } from '@/web/background/Prices'
import { exactDetailsId } from '@/web/price-check/trends/getDetailsId'
import UniquesOnBase from '../../shared/UniquesOnBase.vue'
import type { UniqueOnBaseRow } from '../../shared/UniquesOnBase.vue'
import { uniquesOnBase } from '../../shared/uniques-on-base'
import CondList from '../CondList.vue'
import LevelGrid from '../LevelGrid.vue'
import { RANKS, nsRanks, rankName } from './gear2'
import { poe2Lists } from './data2'
import { canBe2, gearRank2, hiddenFrom, itemLevelRow, placeOf2, savingCardUndo, stepNeighbours2, undoItemRule2, withItemRule2 } from './card2'
import { useLevelGrid2 } from './level-grid2'
import { hintsOff, isHintDone } from '../../shared/hints'
import { POE2_ALTF_TOUR, POE2_ALTF_TOUR_STEPS } from './altf-tour'
import LabelPreview from '../LabelPreview.vue'
import Loot2Section from './Loot2Section.vue'
import { canTakeItems, homeStepIn } from './store'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'
import { BUILD_RULE_TYPE } from '../build-rules'
import type { ItemFacts2 } from './match'
import { RULE_TYPE, ruleFor, ruleTier } from '../rules'

const props = defineProps<{
  store: Loot2Store
  state: Poe2LootState
  facts: ItemFacts2
  // The copied item, for its poe.ninja price.
  item?: ParsedItem | null
  // What Undo's list is for: the Alt+F press, not its facts (a zone change
  // gives facts a new area level, and must not wipe Undo).
  undoKey?: unknown
  // The card is on screen (not hidden behind another window, or by the
  // overlay's hide UI): keys and Ctrl + Z are only for a card you can see.
  shown?: boolean
}>()
const emit = defineEmits<{ 'close': [], 'open-editor': [at?: { type: string, tier: string }] }>()

const TourCard = defineAsyncComponent(() => import('../../shared/TourCard.vue'))
const tourOn = ref(!hintsOff() && !isHintDone(POE2_ALTF_TOUR))

const match = computed(() => props.store.match(props.facts))
const block = computed(() => match.value?.final?.block ?? null)
const section = computed(() => block.value?.type ? props.store.sections.value.find(s => s.type === block.value!.type) ?? null : null)
const step = computed(() => section.value?.steps.find(s => s.tier === block.value?.tier) ?? null)
// One of your own rules took it (they sit above NeverSink's).
const ownRule = computed(() => block.value?.type === RULE_TYPE ? ruleFor(props.state.rules, block.value.tier) ?? null : null)
const base = computed(() => props.facts.filterBase ?? props.facts.baseType ?? '')
// Movable when its group lists it by name (currency, runes, uniques...).
const canMove = computed(() => !!section.value && !!base.value && !!homeStepIn(section.value, base.value))
// ---- the price ----
const ninja = usePoeninja()
ninja.queuePricesFetch()
const chaos = computed(() => {
  ninja.updatedAt.value?.toString()
  const it = props.item
  if (!it) return null
  try {
    const id = exactDetailsId(it)
    const p = id ? ninja.findPriceByQuery(id)?.chaos ?? null : null
    return p != null && p > 0 ? p : null
  } catch { return null }
})
const stackNote = computed(() => (props.facts.stackSize ?? 1) > 1 ? ', each' : '')

// ---- why, and by strictness ----
// Open the first time (the card is thin without them); then as you left them.
const open = reactive({ rule: useFold('alt-f2.rule', true), grid: useFold('alt-f2.grid', true) })
const place = computed(() => placeOf2(match.value, props.store.sections.value, props.state.rules))

const levelMatches = useLevelGrid2(props.store, () => props.state, () => props.facts, () => open.grid)
const gridRow = computed(() => itemLevelRow(levelMatches.value, props.store.sections.value, props.state.rules))
const hideAt = computed(() => hiddenFrom(gridRow.value, props.state.ns.level))

// ---- a rare's gear rank ----
const NOT_GEAR = new Set(['Charms', 'Life Flasks', 'Mana Flasks'])
const rank = computed(() => {
  const b = base.value
  const src = props.store.source.value
  if (props.facts.rarity !== 'Rare' || !b || !src) return null
  const lists = poe2Lists()
  const isGear = lists != null && [...lists.gear.entries()].some(([cls, bases]) => !NOT_GEAR.has(cls) && bases.includes(b))
  return isGear ? gearRank2(b, nsRanks(src), props.state.gearRanks) : null
})
function setRank (r: number) {
  const now = rank.value
  if (!now || now.rank === r) return
  // NeverSink's own rank: no change of yours to keep.
  props.store.setGearRank(base.value, r === now.ns ? null : r)
}

// ---- an unidentified unique: what it can be ----
const canBe = computed<UniqueOnBaseRow[]>(() => {
  ninja.updatedAt.value?.toString()
  const b = props.facts.baseType
  if (props.facts.rarity !== 'Unique' || props.facts.identified || !b) return []
  return canBe2(uniquesOnBase(b), name => ninja.findPriceByName('UNIQUE', name)?.chaos ?? null).map(u => ({
    key: u.name,
    name: u.name,
    refName: u.name,
    price: u.chaos == null ? null : { low: u.chaos, high: u.chaos },
    // A click price checks it, on this base.
    check: true,
    info: ITEM_BY_REF('UNIQUE', u.name)?.find(i => i.unique?.base === b)
  }))
})

const unsureKeys = computed(() => [...new Set(match.value?.uncertain.flatMap(u => u.conditions.filter(c => c.result === null).map(c => c.condition.key)) ?? [])].join(', '))

function moveMenu (e: MouseEvent) {
  const sec = section.value
  if (!sec) return
  const entries = sec.steps
    .filter(s => s.tier !== block.value?.tier && canTakeItems(s))
    .map(s => ({ label: `${s.name}${s.visibility === 'Hide' ? ' (hidden)' : ''}`, action: () => props.store.moveItem(sec.type, base.value, s.tier) }))
  openMenu(e, entries)
}

// ---- quick keys 1-5, as PoE 1's card ----
const shownNow = computed(() => match.value?.visibility !== 'Hide')
const name = computed(() => base.value || props.facts.name)
// The look it has now, for its own rule (own rules sit above NeverSink's, so
// a Show rule with no look would drop it).
const lookNow = () => block.value && block.value.visibility !== 'Hide' ? readStyle(ownActions(block.value)) : {}
const near = computed(() => canMove.value && section.value && block.value?.tier ? stepNeighbours2(section.value, block.value.tier) : { higher: null, lower: null })
// Its own rule, with an undo that takes back that rule only.
function putOwnRule (visibility: 'Show' | 'Hide', patch: object): { id: number, undo: () => void } {
  const got = withItemRule2(props.state.rules, props.store.nextRuleId(), props.facts, base.value, visibility, patch)
  const was = props.state.rules.find(r => r.id === got.id) ?? null
  props.state.rules = got.rules
  return { id: got.id, undo: () => { props.state.rules = undoItemRule2(props.state.rules, got.id, was) } }
}
// A key's change is saved (and reloaded) at once, when the filter was saved
// before. The toast's Undo takes back that change and nothing else, even
// after other changes or another Alt+F (PoE 1's editWithUndo does the same);
// Ctrl + Z steps back through the card's own list.
function afterFix (text: string, undo: () => void) {
  toast(text, { undo: () => { undo(); if (props.state.savedSig != null) saveAndReload().catch(() => {}) } })
  if (props.state.savedSig != null) saveAndReload().catch(() => {})
}
const quick = computed<CardKey[]>(() => {
  const b = base.value
  const sec = section.value
  const { higher, lower } = near.value
  const mine = ownRule.value
  return [
    {
      key: '1',
      label: shownNow.value ? 'Hide' : 'Hidden',
      title: `Hide ${name.value} from now on (its own rule, at every strictness)`,
      disabled: !b || !shownNow.value,
      run: () => { afterFix(`Hid ${name.value}`, putOwnRule('Hide', {}).undo) }
    },
    {
      key: '2',
      label: 'Lower',
      title: lower ? `Move ${b} to ${sec?.name} › ${lower.name}` : (canMove.value ? 'Already in the lowest step' : 'Its rule doesn\'t list items by name: give it its own rule (4)'),
      disabled: !lower,
      run: () => { if (lower && sec) { const was = step.value?.name; afterFix(`${b}: ${was} → ${lower.name}`, props.store.applyEdit({ kind: 'move', type: sec.type, base: b, to: lower.tier })) } }
    },
    {
      key: '3',
      label: 'Raise',
      title: higher ? `Move ${b} to ${sec?.name} › ${higher.name}` : (canMove.value ? 'Already in the top step' : 'Its rule doesn\'t list items by name: give it its own rule (4)'),
      disabled: !higher,
      run: () => { if (higher && sec) { const was = step.value?.name; afterFix(`${b}: ${was} → ${higher.name}`, props.store.applyEdit({ kind: 'move', type: sec.type, base: b, to: higher.tier })) } }
    },
    {
      key: '4',
      label: 'Own rule',
      title: `Give ${name.value} its own rule with the look it has now, and open it in Your rules`,
      disabled: !b || !!mine,
      run: () => {
        const { id } = putOwnRule(shownNow.value ? 'Show' : 'Hide', lookNow())
        const r = props.state.rules.find(x => x.id === id)
        emit('open-editor', { type: RULE_TYPE, tier: r ? ruleTier(r) : `r${id}` })
      }
    },
    {
      key: '5',
      label: 'Always show',
      title: 'Its own rule that shows this item at every strictness and after NeverSink updates',
      disabled: !b || (!!mine && mine.visibility !== 'Hide'),
      run: () => { afterFix(`${name.value} always shows`, putOwnRule('Show', shownNow.value ? lookNow() : SAFETY_LOOK).undo) }
    }
  ]
})

// ---- Undo, Ctrl + Z ----
const panel = ref<InstanceType<typeof WPanel> | null>(null)
// Only what was changed on this card, for this item (card-undo.ts, PoE 1's).
const cardUndo = useCardUndo(props.store.cardUndoHost, () => props.undoKey ?? props.facts)
const shownNow2 = () => props.shown !== false
// Saves and reloads after an undo when the filter was saved before (card2.ts).
const { canUndo, undo: undoCard, redo: redoCard } = savingCardUndo(cardUndo, () => props.state.savedSig != null, () => { saveAndReload().catch(() => {}) })
const windowKeys = useWindowKeys(() => panel.value?.el, {
  undo: undoCard,
  redo: redoCard,
  save (repeat) {
    if (!repeat && props.store.dirty.value && !props.store.saving.value && props.state.savedSig != null) saveAndReload().catch(() => {})
  }
}, { shown: () => cardShown(panel.value?.el, shownNow2()) })
const { focused } = useCardKeys(() => panel.value?.el, key => runCardKey(quick.value, key), shownNow2)

async function saveAndReload () {
  const res = await props.store.save()
  if (res && !res.created) props.store.reloadIfAllowed()
}
</script>

<style module>
.body { display: flex; flex-direction: column; gap: 8px; padding: 8px; }
.fold { display: flex; flex-direction: column; gap: 5px; border-top: 1px solid var(--w-line-soft); padding-top: 6px; }
.foldHead { color: var(--w-dim); font-size: var(--w-fs-sm); }
.foldHead:hover { color: var(--w-fg); }
.strip { display: flex; flex-direction: column; gap: 5px; }
.lane { padding: 2px 10px; font-size: var(--w-fs-xs); color: var(--w-dim); background: var(--w-panel-2); border: 1px solid var(--w-line-soft); border-radius: var(--w-r-sm); cursor: pointer; }
.lane:hover { color: var(--w-fg); border-color: var(--w-line-strong); }
.laneOn { background: var(--w-accent-soft); border-color: var(--w-accent); color: var(--w-fg); }
.label { display: flex; justify-content: center; padding: 6px; border-radius: var(--w-r-sm); background: var(--w-panel-2); }
</style>
