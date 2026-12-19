<template>
  <div ref="root" class="flex flex-col gap-2" data-deck="history">
    <!-- x-states: art or an icon, a short line, the fix as a button. -->
    <WEmpty v-if="store.error.value" icon="fas fa-exclamation-triangle" data-deck="history-error">
      <span :title="`Couldn't read your deck sessions: ${store.error.value}`">Couldn't read your sessions</span>
      <template #actions><WButton size="sm" icon="fas fa-redo" @click="store.load(true)">Try again</WButton></template>
    </WEmpty>
    <WSkeleton v-else-if="!store.loaded.value" :rows="4" />
    <template v-else-if="!open">
      <WEmpty v-if="!list.length" :art="{ item: STACKED_DECK }" data-deck="history-empty">
        <div>No saved sessions yet</div>
        <div class="text-xs w-faint" title="Stacked Deck sessions show here once one ends: 15 minutes after its last card, or with New session.">
          <i class="far fa-clock" /> saved when a session ends
        </div>
      </WEmpty>
      <template v-else>
        <div :class="$style.totals">
          <span class="w-dim">{{ list.length }} {{ list.length === 1 ? 'session' : 'sessions' }} · {{ allDecks.toLocaleString('en-US') }} decks</span>
          <span class="w-num font-semibold" :class="tone(allResult)">{{ allResult != null ? signed(allResult) : '—' }}</span>
        </div>
        <div>
          <div class="w-row w-row--head px-0" :class="$style.grid">
            <span>When</span><span class="text-right">Decks</span><span>Best card</span><span class="text-right">{{ unit === 'div' ? 'div' : 'c' }}</span>
          </div>
          <!-- sd-past: the best card's art, and a faint bar behind each
               result scaled to the biggest session (green won, red lost). -->
          <button v-for="row in rows" :key="row.r.id" type="button" class="w-row px-0 w-full text-left w-focusable" :class="$style.grid"
            title="Saved session" data-tip-acts="click:Open" data-tip-keys="Delete" data-deck="past-row"
            @click="openId = row.r.id" @keydown.delete.prevent="remove(row.r)">
            <span class="w-trunc w-dim">{{ formatSessionDate(row.r.startedAt) }}</span>
            <span class="text-right w-num">{{ row.r.decks.toLocaleString('en-US') }}</span>
            <span v-if="row.t.top" v-item-tip="{ name: row.t.top.name, type: 'DivinationCard' }" :class="$style.best">
              <WIcon :src="cardArt(row.t.top.name)" fallback="fas fa-clone" /><span class="w-trunc">{{ row.t.top.name }}</span>
            </span>
            <span v-else class="w-dim">—</span>
            <span class="text-right w-num" :class="[$style.res, tone(row.t.result)]">
              <i v-if="row.t.result != null" :class="[$style.bar, row.t.result >= 0 ? $style.barUp : $style.barDown]" :style="{ width: barWidth(row.t.result) }" data-deck="result-bar" />
              <span :class="$style.resNum">{{ row.t.result != null ? signed(row.t.result, row.r) : '—' }}</span>
            </span>
          </button>
        </div>
        <OwnAverageLine :records="store.records.value" :price="price" :deck-chaos="deckChaos" :divine="divine" />
      </template>
    </template>
    <template v-else>
      <div class="flex justify-between gap-2 items-baseline">
        <span class="min-w-0 w-trunc">
          <WBackLink to="Sessions" @back="openId = null" />
          <span class="font-medium">{{ formatSessionDate(open.startedAt) }}</span>
          <span class="w-dim"> · {{ formatDuration(open.endedAt - open.startedAt) }}</span>
        </span>
        <WButton size="sm" variant="ghost" icon="fas fa-trash" title="Remove this session. You can undo" @click="remove(open)">Remove</WButton>
      </div>
      <DeckSummary :draws="open.draws" :price="savedPrice(open)" :held="savedHeld(open)" :deck-chaos="open.deckChaos" :divine="open.divine" :filter="filter" :luck="openLuck" :edits="open.edits" editable
        @price="(name, chaos) => editCard(open!, name, { each: chaos ?? undefined })" @out="(name, on) => leaveOut(open!, name, on)" />
      <div class="text-xs w-faint">At the prices when the session ended.</div>
    </template>
  </div>
</template>

<script setup lang="ts">
// Session analytics' Stacked decks tab: every saved deck session.
import { computed, shallowRef } from 'vue'
import { WButton, WEmpty, WIcon, WSkeleton, lineToast, toast, vItemTip } from '../ui'
import { ninjaIcon } from '../ui/game-icons'
import WBackLink from '../ui/WBackLink.vue'
import { useWindowKeys } from '../ui/window-keys'
import { formatChaos, formatDuration, formatSigned } from '../ui/format'
import { formatSessionDate, inRange } from '../analytics/stats'
import type { AnalyticsRange, AnalyticsUnit } from '../analytics/types'
import DeckSummary from './DeckSummary.vue'
import OwnAverageLine from './OwnAverageLine.vue'
import { AppConfig } from '@/web/Config'
import { STACKED_DECK, STACKED_DECKS_TYPE, cardFilterOf, recordPrice, savedOrToday, setCardEdit, totals } from './deck'
import type { CardEdit, DeckRecord, StackedDecksWidget } from './deck'
import { luckFor, useDeckPrices } from './prices'
import { dropRateHeld, withoutHeld } from './guard'
import { dropChance } from './weights'
import { useDeckStore } from './store'

const props = defineProps<{
  range: AnalyticsRange
  unit: AnalyticsUnit
  league: string
  now: number
}>()

const store = useDeckStore()
store.load(true)
const { price, held, deckChaos, divine, fetch } = useDeckPrices()
// Each saved session at its own prices, less any that look fake today (guard.ts).
// Today's fake-price check, or the session's own saved price when it's more
// than a card that common can be worth (saved before the drop-rate check).
function heldFor (r: DeckRecord) {
  const saved = recordPrice(r)
  const now = held.value
  // The saved price first: today's fake can be far above it, and then
  // withoutHeld would keep a saved fake.
  return (name: string) => dropRateHeld(saved(name), dropChance(name), r.deckChaos) ?? now(name)
}
const savedPrice = (r: DeckRecord) => withoutHeld(recordPrice(r), heldFor(r))
// The fake prices this session was saved with.
function savedHeld (r: DeckRecord) {
  const saved = recordPrice(r)
  const heldOf = heldFor(r)
  return (name: string) => {
    const h = heldOf(name)
    const chaos = saved(name)
    // null: saved after the check held it (or not on poe.ninja then).
    return h && (chaos == null || chaos >= h.ninja / 2) ? h : null
  }
}
fetch()

const list = computed(() => store.records.value.filter(r =>
  (props.range === 'all' || r.league === props.league) && inRange(r.endedAt, props.range, props.now)))
// The tracker's cheap-card setting, so results match its window.
const filter = computed(() => cardFilterOf(AppConfig().widgets.find(w => w.wmType === STACKED_DECKS_TYPE) as StackedDecksWidget | undefined))
const rows = computed(() => list.value.map(r => ({ r, t: totals(r.draws, savedPrice(r), r.deckChaos, filter.value, undefined, r.edits) })))
const cardArt = (name: string) => ninjaIcon('DivinationCard', name) ?? undefined
// The result bars: each row against the biggest win or loss in the list, in chaos.
const biggest = computed(() => Math.max(1, ...rows.value.map(x => Math.abs(x.t.result ?? 0))))
const barWidth = (chaos: number) => `${Math.max(4, Math.round(Math.abs(chaos) / biggest.value * 100))}%`
const allDecks = computed(() => list.value.reduce((n, r) => n + r.decks, 0))
// Each session in divines at its own rate.
const allResult = computed(() => {
  let sum = 0
  for (const { r, t } of rows.value) {
    if (t.result == null) return null
    sum += props.unit === 'div' ? t.result / (r.divine ?? divine.value ?? NaN) : t.result
  }
  return Number.isFinite(sum) ? sum : null
})

function signed (v: number, r?: DeckRecord) {
  // allResult is already in the unit; a row is in chaos.
  const n = r && props.unit === 'div' ? v / (r.divine ?? divine.value ?? NaN) : v
  if (!Number.isFinite(n)) return '—'
  return formatSigned(n, x => props.unit === 'div' ? formatChaos(x, 1, 'div') : formatChaos(x, null, 'chaos'))
}
const tone = (v: number | null) => v == null ? '' : v >= 0 ? 'w-up' : 'w-down'

const openId = shallowRef<string | null>(null)
const root = shallowRef<HTMLElement | null>(null)
useWindowKeys(() => root.value, { back: () => { openId.value = null } })
const open = computed(() => store.records.value.find(r => r.id === openId.value) ?? null)
const openLuck = computed(() => {
  const r = open.value
  if (!r) return null
  const px = savedPrice(r)
  // Got is at the session's own prices; the expectation needs every card.
  return luckFor(r.draws, totals(r.draws, px, null, null, undefined, r.edits).got, r.id, savedOrToday(px, price.value), store.records.value)
})

// Your price for a card, or a card left out, on a saved session.
function editCard (r: DeckRecord, name: string, patch: CardEdit) {
  const now = store.records.value.find(x => x.id === r.id) ?? r
  store.save({ ...now, edits: setCardEdit(now.edits, name, patch) }).catch((err: Error) => { toast(`Couldn't save it: ${err.message}`) })
}
function leaveOut (r: DeckRecord, name: string, on: boolean) {
  editCard(r, name, { out: on })
  lineToast(on ? 'out' : 'in', name, () => { editCard(r, name, { out: !on }) })
}

function remove (r: DeckRecord) {
  openId.value = null
  store.remove(r.id).catch((err: Error) => { toast(`Couldn't delete it: ${err.message}`) })
  toast('Deck session deleted', {
    undo: () => { store.save(r).catch(() => {}) }
  })
}
</script>

<style module>
.grid { grid-template-columns: 8.5rem 3.5rem minmax(0, 1fr) 4.5rem; }
.best { display: flex; align-items: center; gap: 4px; min-width: 0; }
.res { position: relative; display: flex; justify-content: flex-end; align-items: center; }
/* Grows from the right, behind the number. */
.bar { position: absolute; right: 0; top: 2px; bottom: 2px; border-radius: 2px; opacity: 0.22; pointer-events: none; }
.barUp { background: var(--w-up); }
.barDown { background: var(--w-down); }
.resNum { position: relative; }
.totals { display: flex; justify-content: space-between; align-items: baseline; gap: 8px; }
</style>
