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

    <!-- The first Alt+F's cards (filter-tour.ts). -->
    <TourCard v-if="altfTour" :steps="ALTF_TOUR_STEPS" :tour="ALTF_TOUR" label="Alt+F tour" :scope="`#widget-${config.wmId} `" need-first data-altf-tour @end="altfTour = false" />
    <div :class="$style.body" :data-altf-card="name">
      <div class="flex items-center gap-2">
        <!-- The item: its art, its name in its rarity's colour, its base under it. -->
        <WIcon :item="iconName" :ns="iconNs" size="lg" :class="$style.itemIcon" data-altf-icon />
        <span class="grow min-w-0 flex flex-col" data-no-item-tip="the item the player is checking, which they are hovering in game">
          <span :class="[$style.itemName, rarityKey && $style[rarityKey]]" data-altf-name>{{ titleName }}</span>
          <span v-if="subName" class="text-xs w-dim w-trunc" data-altf-base>{{ subName }}</span>
        </span>
        <!-- Area level: small, beside Go to rule. -->
        <label v-if="!onRow && !byScore" class="flex items-center gap-1 text-xs w-dim" title="Area level: AreaLevel conditions use it. It follows the last map or zone you entered.">
          AL
          <input class="w-input" v-model.number="areaLevelModel" type="number" min="1" max="86" :class="$style.num" aria-label="Area level">
        </label>
        <button v-if="goTo" type="button" :class="$style.goTo" class="w-focusable" :title="`Open the editor on ${goTo.label} (G)`" :aria-busy="opening || undefined" data-altf-goto @click="goToRule">
          <span :class="$style.cap" :style="focused ? '' : 'opacity: .55'">G</span> {{ opening ? 'Loading prices…' : 'Go to rule ›' }}
        </button>
      </div>

      <div :class="$style.verdict" data-altf-answer>
        <div class="flex items-center gap-2">
          <span :class="[$style.big, maybe ? $style.maybe : visible || verdict === 'Faint' ? 'w-up' : 'w-down']" data-altf-verdict>{{ verdict }}</span>
          <LabelPreview data-altf-label :text="labelText" :actions="match.actions" :style-override="look ?? undefined" :visibility="visible ? 'Show' : 'Hide'" :extras="!look" :scale="look ? 0.6 : 1.15" />
        </div>
        <div class="text-xs w-dim" data-altf-why>{{ why }}</div>
        <!-- Rules above that may catch it first, when the copy doesn't say (Vaal...). -->
        <div v-if="match.uncertain.length" :class="$style.maybe" class="text-xs" :title="maybeTip" data-altf-maybe>{{ maybeLabel(match.uncertain) }}</div>
        <div class="text-xs" data-altf-price>{{ price }}</div>
      </div>

      <div v-if="match.final" class="flex flex-col gap-1">
        <CardKeyBar :keys="steps" :hide="hide" :auto="auto" :focused="focused" />
        <div v-if="!focused" class="text-xs w-faint">Move the mouse onto this card, then press {{ steps.length > 1 ? `1-${steps.length}` : '1' }}, or 0 to hide it.</div>
      </div>
    </div>

    <template #footer>
      <!-- Short of room, the status takes a line of its own ("Uns…" said nothing). -->
      <div class="flex flex-wrap items-center gap-x-2 gap-y-1 w-full">
        <!-- The editor's footer: Unsaved · N changes, the list on hover. -->
        <span class="text-xs grow min-w-0 max-w-full truncate" :class="store.error.value ? '' : 'w-dim'" :style="store.error.value ? 'color: var(--w-down)' : ''" :title="canUndo && unsavedList ? unsavedList : undefined" data-filter-card-status>
          <template v-if="store.error.value">{{ store.error.value }}</template>
          <template v-else-if="canUndo">Unsaved · <u :class="$style.chg">{{ unsavedCount }}</u></template>
          <template v-else-if="store.dirty.value">Unsaved changes</template>
          <template v-else>{{ store.pendingReload.value ? 'Saved, not in the game until you reload' : (store.lastSaved.value ? 'Saved' : '') }}</template>
        </span>
        <!-- The buttons stay on one line together. -->
        <div class="flex items-center gap-2 ml-auto">
          <!-- Undo with its key, while there's a change. -->
          <WButton v-if="canUndo" size="sm" variant="ghost" icon="fas fa-undo" :title="`Undo: ${lastStep}`" data-filter-card-undo @click="cardUndo.undo()">Undo <WKbd keys="Ctrl + Z" /></WButton>
          <!-- Go to rule opens the editor, and Save + reload reloads. -->
          <WButton v-if="!goTo" size="sm" variant="ghost" @click="emit('open-editor')">Open editor</WButton>
          <WButton size="sm" variant="primary" :disabled="store.saving.value" data-filter-card-save @click="store.save({ reloadNow: true })">{{ config.reloadViaChat ? 'Save + reload' : 'Save' }} <WKbd keys="Ctrl + S" /></WButton>
        </div>
      </div>
    </template>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, onMounted, onUnmounted, ref, shallowRef } from 'vue'
import { useWindowKeys } from '../ui/window-keys'
import { hintsOff, isHintDone } from '../shared/hints'
import { configTaken } from '../shared/apply-config'
import { useCardUndo } from './card-undo'
import { cardShown, runCardKey, useCardKeys } from './card-keys'
import CardKeyBar from './CardKeyBar.vue'
import { ALTF_TOUR, ALTF_TOUR_STEPS } from './filter-tour'
import { WPanel, WBanner, WButton, WIcon, WKbd } from '../ui'
import LabelPreview from './LabelPreview.vue'
import { keyWord, maybeLabel, unknownKeys } from './rule-conds'
import { loadAffixTable } from './id-mods'
import { useItemCard } from './item-card'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { ItemFacts } from './item-facts'
import { sameRule } from './match'
import type { MatchResult } from './match'

const TourCard = defineAsyncComponent(() => import('../shared/TourCard.vue'))

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  facts: ItemFacts
  match: MatchResult
  // Set when the game's file is older and does otherwise with this item.
  gameMatch?: MatchResult | null
  areaLevel: number
}>()

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'open-editor', at?: { type: string, tier: string }): void
  (e: 'area-level', v: number): void
}>()

// Identified rares are scored by their mods.
onMounted(() => { loadAffixTable() })
const { name, verdict, visible, maybe, why, price, steps, hide, auto, look, goTo, goToWaits, placeOf, onRow, byScore } = useItemCard(props)
const labelText = computed(() => look.value && (props.facts.stackSize ?? 1) > 1 ? `${props.facts.stackSize}x ${name.value}` : name.value)
const maybeTip = computed(() => props.match.uncertain.map(u => `Might be caught earlier by ${placeOf(u.block)} (the copy doesn't say: ${[...new Set(unknownKeys(u).map(keyWord))].join(', ')})`).join('\n'))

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

const areaLevelModel = computed({
  get: () => props.areaLevel,
  // A cleared box gives '' (read as area level 0): ignore it.
  set: (v: number | string) => {
    const n = Number(v)
    if (v !== '' && Number.isFinite(n) && n >= 1 && n <= 86) emit('area-level', Math.round(n))
  }
})

// The first Alt+F's cards: once, then never again.
const altfTour = ref(!hintsOff() && !isHintDone(ALTF_TOUR))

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

const panel = ref<InstanceType<typeof WPanel> | null>(null)
// Undo here only takes back what was changed on this card, for this item
// (card-undo.ts), never older steps of the editor's list.
const cardUndo = useCardUndo(props.store, () => [props.facts, props.config, configTaken.value])
const lastStep = cardUndo.last
const canUndo = computed(() => props.store.dirty.value && cardUndo.canUndo.value)
// Ctrl + Z / Ctrl + Y step through this card's changes, and Ctrl + S saves.
const windowKeys = useWindowKeys(() => panel.value?.el, {
  undo: cardUndo.undo,
  redo: cardUndo.redo,
  save (repeat) {
    if (!repeat && props.store.dirty.value && !props.store.saving.value) props.store.save({ reloadNow: true }).catch(() => {})
  }
}, { shown: () => cardShown(panel.value?.el, props.config.wmWants === 'show') })

// The card's own changes (card-undo.ts): the count, and the names on hover.
const unsavedCount = computed(() => {
  const n = cardUndo.steps.value.length
  return `${n} change${n === 1 ? '' : 's'}`
})
const unsavedList = computed(() => cardUndo.steps.value.slice(-12).join('\n'))
// The item a Go to rule press waits for prices for, to know its row.
const waitsFor = shallowRef<typeof props.facts | null>(null)
const opening = computed(() => waitsFor.value != null && waitsFor.value === props.facts)
let gone = false
onUnmounted(() => { gone = true })
async function goToRule () {
  if (opening.value) return
  if (goToWaits.value) {
    const { facts } = props
    waitsFor.value = facts
    try {
      const { pricesIn } = await import('./loot-place')
      await pricesIn(props.store)
    } finally { if (waitsFor.value === facts) waitsFor.value = null }
    // Closed, or another item checked meanwhile.
    if (gone || facts !== props.facts || !cardShown(panel.value?.el, props.config.wmWants === 'show')) return
  }
  emit('open-editor', goTo.value?.at)
}

// Keys reach the overlay only while it has focus (card-keys.ts). A card key
// is the card's even when it can't act now (greyed out): it mustn't fall
// through to typing a search (TabBar's type-to-search).
const { focused } = useCardKeys(() => panel.value?.el, (key) => {
  if (key === 'g' || key === 'G') {
    if (goTo.value) goToRule().catch(() => {})
    return true
  }
  return runCardKey([hide.value, ...steps.value], key) || /^[0-5]$/.test(key)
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
.big { font-size: var(--w-fs-lg); white-space: nowrap; }
.maybe { color: var(--w-warn); }
.verdict {
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 8px 10px;
  background: var(--w-panel-2);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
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
.num {
  width: 3.2rem;
  background: var(--w-panel-2);
  color: var(--w-fg);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  padding: 1px 4px;
}
</style>
