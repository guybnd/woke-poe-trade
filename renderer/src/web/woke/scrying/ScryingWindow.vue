<template>
  <WPanel size-key="scrying" title="Scrying" :icon="itemArt({ name: 'Scrying Orb' }) ?? undefined" :updated="prices.snapshot.value?.ts ?? null" :fresh-min="40" :stale-min="180" width="60rem" max-height="80vh" :scroll="false">
    <template #toolbar>
      <WSegmented v-model="config.sort" :options="SORTS" />
      <WDropChip :model-value="String(config.cardsPerMap)" :options="cardOptions" title="Cards per map" data-qa="scry-cards"
        @update:model-value="config.cardsPerMap = Number($event)" />
      <WChip clickable :active="orbBusy" data-qa="scry-price-orbs"
        title="Look up the Scrying Orb of the top maps poe.ninja has no price for on trade. One search every 10 seconds, kept for an hour."
        @click="priceOrbs"><i :class="orbBusy ? 'fas fa-spinner fa-spin' : 'fas fa-search'" /> Price orbs</WChip>
    </template>
    <template v-if="!prices.snapshot.value" #banner>
      <WBanner tone="info">Waiting for poe.ninja prices.</WBanner>
    </template>

    <div :class="$style.layout" data-qa="scrying">
      <div :class="$style.list" class="w-scroll">
        <!-- The baseline every gain is against: pinned above the list, still changeable here. -->
        <div v-if="data" :class="$style.yours" data-qa="scry-yours">
          <WIcon :src="MAP_ART" fallback="fas fa-map" />
          <span class="w-dim text-sm" style="flex: none;">Your map</span>
          <WSelect :class="$style.fromSel" :model-value="fromMap ?? ''" :options="fromOptions" data-qa="scry-from"
            title="The map you run and scry. Its own cards are what a scry replaces."
            @update:model-value="config.fromMap = $event || null" />
          <span v-if="fromUnpriced" class="w-warn" :title="unpricedTip"><i class="fas fa-exclamation-triangle" /></span>
          <span v-else class="w-num w-dim text-sm" title="Your map's own cards per run: every gain is over this"><WPrice :chaos="baseline" :divine="divine" /></span>
        </div>
        <WSkeleton v-if="!data || !prices.snapshot.value" :rows="9" />
        <template v-else>
          <div v-if="!groups[0].rows.length" class="w-faint text-xs" style="padding: 4px var(--w-pad);">No map beats yours at these prices.</div>
          <template v-for="g in groups" :key="g.label">
            <div v-if="g.rows.length" class="w-group-label"><span>{{ g.label }}</span><span class="w-num" :class="$style.count">{{ g.rows.length }}</span></div>
            <WListItem v-for="r in g.rows" :key="r.map" :active="r.map === sel?.map" data-qa="scry-row" @select="config.selected = r.map">
              <span class="flex items-center gap-2 w-full min-w-0">
                <WIcon :src="MAP_ART" fallback="fas fa-map" />
                <span v-item-tip="{ name: r.map }" class="w-trunc" :class="{ 'w-dim': g.dim }">{{ r.label }}</span>
                <span class="w-faint text-xs w-num" style="flex: none;">T{{ r.tier }}</span>
                <span class="grow" />
                <span v-if="r.gain != null" :class="r.gain > 0 ? 'w-up' : 'w-down'" style="flex: none;"><WPrice :chaos="r.gain" :divine="divine" /></span>
              </span>
              <template v-if="paybackShort(r) || r.top" #sub>
                <span :class="$style.chips">
                  <span v-if="paybackShort(r)" :class="$style.sc" data-qa="scry-payback" :title="r.payback == null ? 'The orb never pays back' : 'Maps until the orb pays back'">
                    <WIcon item="Scrying Orb" fallback="fas fa-eye" title="" />{{ paybackShort(r) }}
                  </span>
                  <span v-if="r.top" v-item-tip="{ name: r.top.name, type: 'DivinationCard' }" :class="$style.sc">
                    <WIcon :src="itemArt({ name: r.top.name, type: 'DivinationCard' }) ?? undefined" fallback="fas fa-clone" title="" /><span>{{ r.top.name }}</span>
                    <span class="w-faint w-num">1 in {{ r.top.oneIn.toLocaleString() }}</span>
                  </span>
                </span>
              </template>
            </WListItem>
          </template>
        </template>
      </div>

      <div v-if="sel" :class="$style.detail" class="w-scroll" data-qa="scry-detail">
        <div class="flex items-center gap-2" style="padding: 10px var(--w-pad) 6px;">
          <WIcon :src="MAP_ART" fallback="fas fa-map" size="lg" />
          <span v-item-tip="{ name: sel.map }" :class="$style.mapName" class="grow w-trunc">{{ sel.label }}</span>
          <WChip>T{{ sel.tier }}</WChip>
        </div>
        <div :class="$style.hero">
          <div>
            <div :class="$style.k">Card value <WInfo :text="VALUE_HELP" /></div>
            <div :class="$style.big"><WPrice :chaos="sel.value" :divine="divine" /></div>
          </div>
          <div>
            <div :class="$style.k">Gain / map <WInfo :text="GAIN_HELP" /></div>
            <div :class="[$style.big, (sel.gain ?? 0) > 0 ? 'w-up' : 'w-down']">
              <WPrice :chaos="sel.gain" :divine="divine" />
              <span v-if="fromUnpriced" class="w-chip" :class="$style.high" data-qa="scry-high" :title="unpricedTip"><i class="fas fa-exclamation-triangle" /> high</span>
            </div>
          </div>
          <div><div :class="$style.k">Orb</div><div :class="$style.big" data-qa="scry-orb">
            <i v-if="orbs.pending(sel.map)" class="fas fa-spinner fa-spin w-dim" />
            <span v-else-if="sel.orb == null && orbNone(sel.map)" class="w-faint text-sm">none listed</span>
            <WButton v-else-if="sel.orb == null" size="sm" variant="ghost" icon="fas fa-search" data-qa="scry-orb-price"
              title="Look up this map's Scrying Orb on trade" @click="priceOne(sel.map)">Price</WButton>
            <span v-else class="flex items-center gap-1" :title="sel.orbNinja ? 'poe.ninja\'s price for this map\'s Scrying Orb' : 'From trade listings'">
              <WPrice :chaos="sel.orb" :divine="divine" />
              <span v-if="sel.orbNinja" class="w-faint text-xs" data-qa="scry-orb-ninja">poe.ninja</span>
            </span>
          </div></div>
          <div><div :class="$style.k">Pays back</div><div :class="$style.big" data-qa="scry-pays">
            <template v-if="sel.payback != null">{{ sel.payback }} {{ sel.payback === 1 ? 'map' : 'maps' }}</template>
            <span v-else-if="sel.orb != null" class="w-faint text-sm">never</span>
            <span v-else class="w-faint">·</span>
          </div></div>
        </div>
        <div class="flex items-center gap-2 flex-wrap" style="padding: 0 var(--w-pad) 8px;">
          <WButton size="sm" icon="fas fa-external-link-alt" :disabled="!orbUrl(sel.map)" data-qa="scry-buy" @click="buyOrb(sel.map)">Buy orb</WButton>
          <span v-if="sel.orbListings" class="w-faint text-xs">{{ sel.orbListings.toLocaleString() }} on trade</span>
        </div>
        <div class="w-row w-row--head" :class="$style.cardGrid"><span>Card</span><span class="text-right">Chance</span><span class="text-right">Price</span><span class="text-right">Adds</span></div>
        <div v-for="c in sel.cards" :key="c.name" class="w-row" :class="$style.cardGrid" data-qa="scry-card">
          <span v-item-tip="{ name: c.name, type: 'DivinationCard' }" class="w-trunc flex items-center gap-1"><WIcon :src="itemArt({ name: c.name, type: 'DivinationCard' }) ?? undefined" fallback="fas fa-clone" /><span class="w-trunc">{{ c.name }}</span></span>
          <span class="text-right w-dim w-num">1 in {{ c.oneIn.toLocaleString() }}</span>
          <span class="text-right"><WPrice :chaos="c.price" :divine="divine" /></span>
          <span class="text-right"><WPrice :chaos="c.adds" :divine="divine" /></span>
        </div>
      </div>
    </div>
  </WPanel>
</template>

<script setup lang="ts">
// The Scrying window: which map's Scrying Orb adds the most per map you run,
// against what the orb costs: poe.ninja's price, else trade's. Laid out like Boss runs.
import { computed, onBeforeUnmount, shallowRef, watch } from 'vue'
import { poeWebApi } from '@/web/Config'
import { WBanner, WButton, WChip, WDropChip, WIcon, WInfo, WListItem, WPanel, WPrice, WSegmented, WSelect, WSkeleton, itemArt, toast, vItemTip } from '../ui'
import { usePriceIndex } from '../market/price-index'
import { loadCardDrops, mapLabel } from '../card-drops/card-drops'
import type { CardDropData } from '../card-drops/card-drops'
import { baselinePerMap, cardSteps, cardsLabel, fromValue, orbQuote, orbTradeUrl, paybackShort, rankScry, scryRows, scryableMaps } from './scry'
import type { ScryRow } from './scry'
import { areaDisc, ninjaOrbKey, useOrbPrices } from './orb-prices'
import type { ScryingWidget } from './widget'
import { usePoeninja } from '@/web/background/Prices'
import { divineRate } from '../shared/price-row'

const props = defineProps<{ config: ScryingWidget }>()
const config = props.config

const SORTS = [{ value: 'gain', label: 'Gain / map' }, { value: 'payback', label: 'Pays back' }]
// Price orbs looks up this many of the top maps.
const PRICE_TOP = 8
// The game's map art: the item data has no art of each map's own.
const MAP_ART = '/images/maps/normal.png'

const VALUE_HELP = [
  'One of the map\'s own cards on average: each card\'s price by its share of drops.',
  '- Shares: the Prohibited Library\'s card weights.'
].join('\n')
const GAIN_HELP = [
  'What a scry adds per map run, over your map\'s own cards.',
  '- Cards per map, by how much more one card is worth.',
  '- Scrying works on non-unique maps with bonus objectives.'
].join('\n')

const data = shallowRef<CardDropData | null>(null)
loadCardDrops().then(d => { data.value = d }).catch(() => {})

const prices = usePriceIndex()
// One divine rate in every window: live poe.ninja's, else the saved prices' (shared/price-row.ts).
const liveRate = usePoeninja().xchgRate
const divine = computed(() => divineRate(liveRate.value, prices.snapshot.value?.divine))
const league = computed(() => prices.snapshot.value?.league ?? '')
const orbs = useOrbPrices()

// Card prices: poe.ninja's card rows through the fake-price guard (the price
// index counts a fake at its usual price, or not at all).
const cardPrice = computed(() => {
  const byName = new Map<string, number>()
  for (const i of prices.snapshot.value?.items ?? []) {
    if (i.type === 'DivinationCard' && !byName.has(i.name)) byName.set(i.name, i.chaos)
  }
  return (name: string) => byName.get(name) ?? null
})

const canScry = (map: string) => areaDisc(map) != null
// poe.ninja's price for the map's Scrying Orb, or null where it has no row.
const ninjaOrb = (map: string) => prices.price(ninjaOrbKey(map))
// A map saved before the list was limited to scryable maps counts as not set.
const fromMap = computed(() => config.fromMap && canScry(config.fromMap) ? config.fromMap : null)

const rows = computed<ScryRow[]>(() => {
  if (!data.value || !prices.snapshot.value) return []
  const forLeague = league.value
  return scryRows(data.value, cardPrice.value, {
    cardsPerMap: config.cardsPerMap,
    fromMap: fromMap.value,
    canScry,
    // poe.ninja's price first (through the fake-price guard), trade only where it has none.
    orbPrice: map => orbQuote(ninjaOrb(map), orbs.get(forLeague, map))
  })
})

const ranked = computed(() => rankScry(rows.value, config.sort))
const groups = computed(() => [
  { label: 'Worth scrying', rows: ranked.value.good, dim: false },
  { label: 'Not worth it', rows: ranked.value.losing, dim: true },
  { label: 'No card prices', rows: ranked.value.noData, dim: true }
])

const sel = computed(() => rows.value.find(r => r.map === config.selected) ?? ranked.value.good[0] ?? rows.value[0] ?? null)

// The map you run needs no orb of its own, but the game only scries to or
// from non-unique maps with bonus objectives (poedb Map_Scrying), so the same
// rule as the targets.
const fromOptions = computed(() => [
  { value: '', label: 'Not set' },
  ...(data.value ? scryableMaps(data.value).filter(canScry).map(m => ({ value: m, label: mapLabel(m) })) : [])
])

const fromUnpriced = computed(() => !!data.value && !!fromMap.value && fromValue(data.value, fromMap.value, cardPrice.value) == null)
const baseline = computed(() => data.value ? baselinePerMap(data.value, fromMap.value, cardPrice.value, config.cardsPerMap) : 0)
const unpricedTip = computed(() => fromMap.value ? `None of ${mapLabel(fromMap.value)}'s own cards has a price: it counts as 0, so every gain reads high` : '')

const cardOptions = computed(() => cardSteps(config.cardsPerMap).map(n => ({ value: String(n), label: cardsLabel(n) })))

function orbNone (map: string) {
  return orbs.noneListed(league.value, map)
}

function orbUrl (map: string): string | null {
  const disc = areaDisc(map)
  return disc && league.value ? orbTradeUrl(league.value, disc) : null
}

function buyOrb (map: string) {
  const url = orbUrl(map)
  if (url) window.open(url)
}

// Trade lookups only on a click: the queries use English names, which the
// regional trade sites won't match.
function canSearch (): boolean {
  if (poeWebApi() !== 'www.pathofexile.com') { toast('Needs the international trade site'); return false }
  return !!league.value && !!divine.value
}

function priceOrbs () {
  if (!canSearch()) return
  // Only maps poe.ninja has no price for: the rest are priced already.
  const unpriced = ranked.value.good.filter(r => !r.orbNinja)
  const top = [...unpriced].sort((a, b) => b.gain! - a.gain!).slice(0, PRICE_TOP).map(r => r.map)
  const first = sel.value && unpriced.includes(sel.value) ? [sel.value.map] : []
  const names = [...new Set([...first, ...top])]
  if (!names.length) { toast(ranked.value.good.length ? 'poe.ninja prices them all' : 'No map to price'); return }
  if (names.every(m => orbs.get(league.value, m) || orbs.noneListed(league.value, m))) { toast('Looked up within the hour'); return }
  orbs.request(league.value, divine.value!, names)
}

function priceOne (map: string) {
  if (!canSearch()) return
  orbs.ask(league.value, divine.value!, map)
}

const orbBusy = computed(() => rows.value.some(r => orbs.pending(r.map)))

// Closing the window stops the list (a single asked orb still finishes).
watch(() => config.wmWants, (w) => { if (w !== 'show') orbs.stop() })
onBeforeUnmount(() => orbs.stop())
</script>

<style module>
.layout { display: flex; min-height: 0; height: 32rem; }
.list { width: 16rem; flex: none; border-right: 1px solid var(--w-line); padding-bottom: 8px; }
.detail { flex: 1; min-width: 0; display: flex; flex-direction: column; }
.mapName { font-family: var(--w-head); font-size: var(--w-fs-xl); letter-spacing: var(--w-head-track); }
.hero { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px; padding: 0 var(--w-pad) 8px; }
.k { display: flex; align-items: center; gap: 4px; font-size: var(--w-fs-caps); text-transform: var(--w-caps-case); letter-spacing: 0.08em; color: var(--w-faint); font-family: var(--w-caps-face); }
.big { font-family: var(--w-num); font-size: var(--w-fs-xl); font-weight: 500; display: flex; align-items: center; min-height: 1.6em; }
.cardGrid { grid-template-columns: minmax(0, 1fr) 80px 80px 70px; }
/* Your map: the baseline row, pinned above the list as you scroll. */
.yours {
  position: sticky; top: 0; z-index: 1;
  display: flex; align-items: center; gap: 6px;
  padding: 6px 6px 6px var(--w-pad);
  background: var(--w-panel-solid);
  border-bottom: 1px solid var(--w-line);
  box-shadow: inset 2px 0 0 var(--w-line-strong);
}
.fromSel { flex: 1; min-width: 0; }
.count { margin-left: 6px; color: var(--w-dim); }
.chips { display: inline-flex; align-items: center; gap: 8px; min-width: 0; }
.sc { display: inline-flex; align-items: center; gap: 4px; min-width: 0; white-space: nowrap; }
.high { margin-left: 6px; color: var(--w-warn); border-color: color-mix(in srgb, var(--w-warn) 45%, transparent); }
</style>
