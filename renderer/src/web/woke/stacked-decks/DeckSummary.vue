<template>
  <div :class="$style.root">
    <!-- Round-2 polish sd-strip: a stat strip with Result as the big number;
         "without top card" is a small line with the card's art. -->
    <div data-deck="stats">
      <WStatStrip :cells="cells">
        <template #result><span data-stat="result" :class="tone(t.result)">{{ t.result != null ? signed(t.result) : '—' }}</span></template>
        <template #opened><span data-stat="opened">{{ t.decks.toLocaleString('en-US') }}</span></template>
        <template #spent><span data-stat="spent">{{ t.spent != null ? money(t.spent) : '—' }}</span></template>
        <template #got><span data-stat="got">{{ money(t.got) }}</span></template>
      </WStatStrip>
      <div v-if="t.top" :class="$style.without" data-deck="without-top">
        <span class="w-dim">without</span>
        <span v-item-tip="{ name: t.top.name, type: 'DivinationCard' }" :class="$style.topIcon"><WIcon :src="topArt" fallback="fas fa-clone" /></span>
        <span class="w-num" data-stat="without-top" :class="tone(t.withoutTop)" :title="`The result without one ${t.top.name}`">{{ t.withoutTop != null ? signed(t.withoutTop) : '—' }}</span>
      </div>
    </div>
    <!-- sd-notes: the price notes as chips, each sentence in its hover. -->
    <div v-if="deckChaos == null || notes.unlisted || notes.held" :class="$style.notes" data-deck="notes">
      <span v-if="deckChaos == null" :class="$style.wait" title="No Stacked Deck price yet: Spent and Result wait for poe.ninja." data-deck="deck-wait">
        <i class="fas fa-clock" /> deck price waits
      </span>
      <span v-if="notes.unlisted" class="w-chip" :title="unlistedTitle" data-deck="unlisted-note">
        <i class="fas fa-minus" /> <span class="w-num">{{ notes.unlisted }}</span> unlisted = 0
      </span>
      <span v-if="notes.held" class="w-chip" :title="heldTitle" data-deck="held-note">
        <i class="fas fa-pause-circle" /> <span class="w-num">{{ notes.held }}</span> held
      </span>
    </div>
    <!-- C: count the cheap cards or not, right on the window. -->
    <div v-if="switchable && filter && filter.under > 0" :class="$style.switch" data-deck="cheap-switch">
      <span class="w-dim">Under {{ cutOff }}</span>
      <WSegmented :model-value="filter.count ? 'in' : 'out'" :options="COUNT_OPTIONS" @update:model-value="v => emit('count', v === 'in')" />
    </div>

    <ResultChart v-if="chart.length >= 2" :values="chart" :width="chartWidth" :label="`Running result after ${t.decks} decks`" />

    <!-- sd-luck: a gauge from unlucky to lucky with expected (the middle)
         and got marked; the numbers under it, the sentence in the hover. -->
    <div v-if="luck" :class="$style.luck" data-deck="luck">
      <div v-if="rank" :class="$style.gauge" :title="luckText(luck.percentile!)" data-deck="luck-gauge">
        <span :class="$style.caps">Luck</span>
        <span :class="$style.track">
          <i :class="$style.exp" style="left: 50%" />
          <i :class="[$style.got, rank.lucky ? $style.gotUp : $style.gotDown]" :style="{ left: `${Math.round(luck.percentile! * 100)}%` }" data-deck="luck-got" />
        </span>
        <span class="w-num" :class="rank.lucky ? 'w-up' : 'w-down'" data-deck="luck-rank">{{ rank.text }}</span>
      </div>
      <div :class="$style.legend">
        <span><i :class="[$style.key, $style.exp]" /> <span class="w-dim">expected</span> <span class="w-num">{{ money(luck.expectedPerDeck) }}</span></span>
        <span><i :class="[$style.key, $style.got, luck.gotPerDeck >= luck.expectedPerDeck ? $style.gotUp : $style.gotDown]" /> <span class="w-dim">got</span> <span class="w-num" :class="luck.gotPerDeck >= luck.expectedPerDeck ? 'w-up' : 'w-down'">{{ money(luck.gotPerDeck) }}</span> <span class="w-dim">a deck</span></span>
        <WInfo :text="luckInfo" />
      </div>
    </div>

    <div v-if="shown.length || t.cheap.length" :class="$style.table">
      <CardLine v-for="r in shown" :key="r.name" :row="r" :divine="divine" :held="heldOf(r.name)" :title="priceTitle(r.name, r.each)" :editable="editable" data-deck="card"
        @price="emit('price', r.name, $event)" @out="emit('out', r.name, $event)" />
      <div v-if="t.rows.length > shown.length" class="text-xs w-faint" :class="$style.more">and {{ t.rows.length - shown.length }} more cards</div>
      <!-- Cards under the cut-off, folded into one line (A). -->
      <template v-if="t.cheap.length">
        <button type="button" :class="[$style.row, $style.fold]" data-deck="cheap" :aria-expanded="cheapOpen"
          :title="cheapTitle" :data-tip-acts="cheapOpen ? 'click:Fold' : 'click:Show the cards'" @click="cheapOpen = !cheapOpen">
          <WFoldCaret :open="cheapOpen" />
          <span class="w-trunc">{{ t.cheapQty.toLocaleString('en-US') }} {{ t.cheapQty === 1 ? 'card' : 'cards' }} under {{ cutOff }}{{ filter && !filter.count ? ' · not counted' : '' }}</span>
          <span />
          <span class="w-num text-right">{{ money(t.cheapChaos) }}</span>
          <span />
        </button>
        <template v-if="cheapOpen">
          <CardLine v-for="r in t.cheap" :key="r.name" :row="r" :divine="divine" :held="heldOf(r.name)" :title="priceTitle(r.name, r.each)" :editable="editable" cheap data-deck="cheap-card"
            @price="emit('price', r.name, $event)" @out="emit('out', r.name, $event)" />
        </template>
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
// One session's numbers (B1): Opened, Spent, Got, Result and without the top
// card, the running result, luck against the community weights (C3), and
// the cards by total value.
import { computed } from 'vue'
import { useFold } from '../ui/fold'
import { WIcon, WInfo, WSegmented, vItemTip } from '../ui'
import WStatStrip from '../ui/WStatStrip.vue'
import type { StatCell } from '../ui/WStatStrip.vue'
import { ninjaIcon } from '../ui/game-icons'
import { formatChaos, formatSigned } from '../ui/format'
import ResultChart from './ResultChart.vue'
import { MIN_CALIBRATION_DECKS, luckRank, luckText, runningResult, totals } from './deck'
import type { CardEdits, CardFilter, PriceOf } from './deck'
import CardLine from './CardLine.vue'
import { WEIGHTS_CREDIT, dropChance, isCommonCard } from './weights'
import type { HeldPrice, Luck } from './prices'
import { heldWhy } from '../shared/price-trust'
import WFoldCaret from '../ui/WFoldCaret.vue'

const props = withDefaults(defineProps<{
  draws: string[]
  price: PriceOf
  deckChaos: number | null
  divine: number | null
  luck?: Luck | null
  // Cards listed (the rest are summed up in one line). 0: all.
  limit?: number
  chartWidth?: number
  // Cheap cards fold into one line (and maybe leave the totals). null: all listed.
  filter?: CardFilter | null
  // Shows the counted / not counted switch (emits `count`).
  switchable?: boolean
  // poe.ninja's price for a card when a fake-price check set it aside.
  held?: ((name: string) => HeldPrice | null) | null
  // Your prices and left-out cards; editable lets you change them.
  edits?: CardEdits | null
  editable?: boolean
}>(), { luck: null, limit: 0, chartWidth: 280, filter: null, switchable: false, held: null, edits: null, editable: false })
const emit = defineEmits<{
  (e: 'count', v: boolean): void
  // Your price for one card, in chaos; null: poe.ninja's again.
  (e: 'price', name: string, chaos: number | null): void
  (e: 'out', name: string, on: boolean): void
}>()
const COUNT_OPTIONS = [{ value: 'in', label: 'Hidden, counted' }, { value: 'out', label: 'Not counted' }]

const t = computed(() => totals(props.draws, props.price, props.deckChaos, props.filter, name => isCommonCard(name) && !heldOf(name), props.edits))
const NO_PRICE = 'poe.ninja leaves out cards that trade too rarely to price. Common ones fold with the cheap cards. Counted as 0.'
const heldOf = (name: string) => props.held?.(name) ?? null
// Cards without a price, apart from those a fake-price check set aside, and those.
const notes = computed(() => {
  let unlisted = 0
  let held = 0
  let anyPriced = false
  for (const r of [...t.value.rows, ...t.value.cheap]) {
    // Left out, or your price: these notes don't apply.
    if (r.out) continue
    if (heldOf(r.name) && !r.mine) held += r.qty
    else if (r.each == null) unlisted += r.qty
    else anyPriced = true
  }
  return { unlisted, held, anyPriced }
})
// The notes' sentences, kept whole in their chips' hovers.
const unlistedTitle = computed(() => {
  const n = notes.value.unlisted
  const line = notes.value.anyPriced
    ? `${n} ${n === 1 ? "card isn't on poe.ninja (too few trades)" : "cards aren't on poe.ninja (too few trades)"} and count as 0.`
    : `${n} ${n === 1 ? 'card has no poe.ninja price' : 'cards have no poe.ninja price'} and count as 0.`
  return notes.value.anyPriced ? `${line}\n${NO_PRICE}` : line
})
const heldTitle = computed(() => {
  const n = notes.value.held
  return `${n} ${n === 1 ? 'card has a poe.ninja price that looks fake' : 'cards have poe.ninja prices that look fake'} (paused): counted at the usual price, or 0. Hover the price for poe.ninja's.`
})
// Result first and big (sd-strip); each value is a slot that keeps its data-stat.
const cells: StatCell[] = [
  { label: 'Result', slot: 'result', big: true },
  { label: 'Opened', slot: 'opened' },
  { label: 'Spent', slot: 'spent' },
  { label: 'Got', slot: 'got' }
]
const topArt = computed(() => t.value.top ? ninjaIcon('DivinationCard', t.value.top.name) ?? undefined : undefined)
const rank = computed(() => props.luck?.percentile != null ? luckRank(props.luck.percentile) : null)
function priceTitle (name: string, each: number | null): string | undefined {
  const h = heldOf(name)
  if (h) {
    const why = heldWhy(h)
    if (h.kind === 'drop-rate') return `poe.ninja: ${money(h.ninja)} each, ${why}: it drops in about 1 in ${Math.round(1 / (dropChance(name) || 1))} decks. That's a few fake listings, so it counts as 0.`
    return `poe.ninja: ${money(h.ninja)} each, ${why}. Prices like that have been a few fake listings, so ${h.chaos != null ? `it counts at its usual ${money(h.chaos)}` : 'it counts as 0'} until the price holds.`
  }
  return each == null ? NO_PRICE : undefined
}
const chart = computed(() => runningResult(props.draws, props.price, props.deckChaos, undefined, props.filter, props.edits))
const cheapOpen = useFold('decks.cheap')
const cutOff = computed(() => formatChaos(props.filter?.under ?? 0, null, 'chaos'))
const cheapTitle = computed(() => props.filter?.count === false
  ? 'Left out of Got, Result and the chart. Change it in the Stacked decks settings.'
  : 'Still counted in Got and Result. Change it in the Stacked decks settings.')
const shown = computed(() => props.limit > 0 ? t.value.rows.slice(0, props.limit) : t.value.rows)

const money = (chaos: number) => formatChaos(chaos, props.divine)
const signed = (chaos: number) => formatSigned(chaos, money)
const tone = (v: number | null) => v == null ? '' : v >= 0 ? 'w-up' : 'w-down'

const luckInfo = computed(() => {
  const l = props.luck
  if (!l) return ''
  const how = l.scale !== 1
    ? `The raw weights expect too little, so they're scaled by ${l.scale.toFixed(2)} to match your ${l.ownDecks.toLocaleString('en-US')} decks.`
    : `The raw weights expect too little; after ${MIN_CALIBRATION_DECKS} of your own decks they're scaled to match.`
  return `An estimate.\n- **Expected**: a deck's value by how often each card drops, at today's poe.ninja prices.\n- ${how}\n` +
    `- **Luck**: how this session compares with simulated sessions of the same number of decks.\n\n${WEIGHTS_CREDIT}`
})
</script>

<style module>
.root { display: flex; flex-direction: column; gap: 6px; }
.without { display: flex; align-items: center; gap: 4px; margin-top: 3px; font-size: var(--w-fs-xs); }
.topIcon { display: inline-flex; }
.notes { display: flex; flex-wrap: wrap; gap: 4px; }
.wait {
  display: inline-flex; align-items: center; gap: 4px; padding: 0 7px;
  font-size: var(--w-fs-xs); line-height: calc(18px * var(--w-text-scale, 1)); white-space: nowrap;
  color: var(--w-warn); border: 1px solid color-mix(in srgb, var(--w-warn) 45%, transparent);
  background: color-mix(in srgb, var(--w-warn) 10%, transparent); border-radius: var(--w-r-sm);
}
.luck { display: flex; flex-direction: column; gap: 3px; font-size: var(--w-fs-sm); }
.gauge { display: grid; grid-template-columns: auto minmax(4rem, 1fr) auto; align-items: center; gap: 8px; }
.caps { color: var(--w-dim); font-family: var(--w-caps-face); text-transform: var(--w-caps-case); font-size: var(--w-fs-caps); }
/* Unlucky (red) to lucky (green), dim; the marks stand on it. */
.track {
  position: relative; height: 6px; border-radius: 3px;
  background: linear-gradient(90deg, color-mix(in srgb, var(--w-down) 35%, transparent), var(--w-line) 50%, color-mix(in srgb, var(--w-up) 35%, transparent));
}
.track > i { position: absolute; top: 50%; transform: translate(-50%, -50%); }
.exp { display: inline-block; width: 2px; height: 10px; background: var(--w-dim); }
.got { display: inline-block; width: 8px; height: 8px; border-radius: 50%; box-shadow: 0 0 0 1px var(--w-panel); }
.gotUp { background: var(--w-up); }
.gotDown { background: var(--w-down); }
.legend { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 12px; font-size: var(--w-fs-xs); }
.key { vertical-align: middle; }
.table { display: flex; flex-direction: column; }
.row { display: grid; grid-template-columns: var(--w-icon, 16px) minmax(0, 1fr) auto 4.5rem 2.6em; gap: 6px; align-items: center; min-height: 22px; }
.more { padding-top: 2px; }
.fold {
  width: 100%;
  margin-top: 2px;
  padding: 0;
  border: 0;
  border-top: 1px dashed var(--w-line);
  background: none;
  color: var(--w-dim);
  font: inherit;
  text-align: left;
  cursor: pointer;
}
.fold:hover { color: var(--w-fg); background: var(--w-line-soft); }
.fold > i { justify-self: center; }
.switch { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; font-size: var(--w-fs-sm); }
</style>
