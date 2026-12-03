<template>
  <div :class="$style.wrap">
    <div ref="box" :class="$style.map" role="group" aria-label="Market map">
      <WSkeleton v-if="loading" :rows="8" />
      <WEmpty v-else-if="!leagueId" :art="{ currency: 'divine' }">Select a league in Settings.</WEmpty>
      <WEmpty v-else-if="!tiles.length" :art="{ currency: 'divine' }">poe.ninja has no trade volumes for this league yet.</WEmpty>
      <template v-else>
        <template v-for="t in laid" :key="t.item.key">
          <button v-if="t.item.kind === 'item'" v-item-tip="t.item.item" type="button" :class="[$style.tile, { [$style.on]: picked === t.item.key }]"
            :style="tileStyle(t)" :aria-label="`${t.item.item.name}, ${changeText(t.item.change)}`" :aria-pressed="picked === t.item.key"
            @click="pick(t.item.key)">
            <template v-if="fits(t)">
              <span class="w-trunc" :class="$style.name">{{ t.item.item.name }}</span>
              <span v-if="tall(t)" :class="$style.pct">{{ changeText(t.item.change) }}</span>
            </template>
          </button>
          <button v-else type="button" :class="$style.tile" :style="tileStyle(t)" :aria-label="`${t.item.label}, ${changeText(t.item.change)}`"
            :title="`${t.item.count} smaller ${t.item.count === 1 ? 'item' : 'items'} together, ${changeText(t.item.change)}. Click to open them in Prices.`"
            @click="openCategory(t.item.type)">
            <template v-if="fits(t)">
              <span class="w-trunc" :class="[$style.name, $style.cat]">{{ t.item.label }}</span>
              <span v-if="tall(t)" :class="$style.pct">{{ changeText(t.item.change) }}</span>
            </template>
          </button>
        </template>
      </template>
    </div>
    <div class="w-faint text-xs" :class="$style.caption">Size: traded value · colour: 24h change, −20% to +20%<template v-if="hasListed"> · uniques by listings × price</template></div>

    <div v-if="pickedItem" :class="$style.history">
      <div :class="$style.head">
        <span v-item-tip="pickedItem" class="w-trunc" :class="rarityClass(pickedItem.type)">{{ pickedItem.name }}<span v-if="pickedItem.variant" class="w-dim ml-1">{{ pickedItem.variant }}</span></span>
        <WPrice :chaos="pickedItem.chaos" :divine="divine" :exalt="exaltFor(pickedItem.name)" :unit="pickedItem.name === 'Divine Orb' ? 'chaos' : 'auto'" />
        <WDelta :value="pickedItem.change == null ? null : pickedItem.change / 100" title="Change over the last 24 hours" />
        <span class="flex-1" />
        <span class="w-faint text-xs">{{ pickedItem.basis === 'listed' ? 'Listed' : 'Traded a day' }}
          <WPrice :chaos="pickedItem.traded" :divine="divine" :exalt="exalt" /></span>
        <button type="button" class="w-icon-btn" title="Close price history" aria-label="Close price history" @click="picked = null"><i class="fas fa-times" /></button>
      </div>
      <!-- The Divine Orb's own line in chaos. -->
      <PriceHistoryChart :ranges="historyRanges" :series="series" :divine="pickedItem.name === 'Divine Orb' ? undefined : divine ?? undefined" :loading="historyLoading" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, inject, onBeforeUnmount, onMounted, onScopeDispose, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { useLeagues } from '@/web/background/Leagues'
import { usePoeninja } from '@/web/background/Prices'
import { isPoe2Data } from '@/assets/data'
import { WDelta, WEmpty, WPrice, WSkeleton, vItemTip } from '../ui'
import { rarityClass } from '../search/search'
import PriceHistoryChart from '../price-insight/PriceHistoryChart.vue'
import { leagueSeries, ninjaWeek } from '../price-insight/history'
import type { HistoryPoint, HistoryRange } from '../price-insight/history'
import { lastWokePrices, onWokePricesLoaded } from './hook'
import type { DenseChunk } from './parse'
import { findExaltPrice } from './parse'
import { mapTiles, poe1MapItems, poe2MapItems, readDenseRows, squarify, tileBackground } from './market-map'
import type { MapItem, MapTile, Rect } from './market-map'
import { loadVolumes } from './map-feed'
import type { Volumes } from './map-feed'
import type { MarketLayout } from './browser'
import { dailyHistory } from './db'
import type { DailyRow } from './types'
import { marketState } from './widget'
import type { MarketTrackerWidget } from './widget'

const props = defineProps<{ config: MarketTrackerWidget, open: boolean }>()
const wm = inject<WidgetManager>('wm')!

// Shown and not minimized: the window stays mounted while hidden, and nothing
// is read or asked of poe.ninja then.
const isOpen = computed(() => props.open && !(props.config as { wokeMinimized?: boolean }).wokeMinimized)

const leagues = useLeagues()
const leagueId = computed(() => leagues.selectedId.value)
const poeninja = usePoeninja()

// The price download, only while the window is open (as the Prices tab).
const chunks = shallowRef<DenseChunk[] | null>(null)
function take (league: string, list: DenseChunk[]) {
  if (league === leagueId.value) chunks.value = list
}
let stop: (() => void) | null = null
watch([isOpen, leagueId], ([open]) => {
  stop?.()
  stop = null
  chunks.value = null
  if (!open) return
  stop = onWokePricesLoaded(take)
  const last = lastWokePrices()
  if (last) take(last.leagueId, last.chunks)
}, { immediate: true })
onScopeDispose(() => { stop?.() })
watch(() => isOpen.value && wm.active.value, (shown) => {
  if (shown) poeninja.queuePricesFetch()
}, { immediate: true })

// PoE 1: volumes from poe.ninja's exchange and unique pages (map-feed.ts).
// PoE 2: they come with the prices.
const volumes = shallowRef<Volumes | null>(null)
let volSeq = 0
watch([isOpen, leagueId], async ([open, league]) => {
  const mine = ++volSeq
  if (!open || !league || isPoe2Data()) { volumes.value = null; return }
  try {
    const got = await loadVolumes(league)
    if (mine === volSeq) volumes.value = got
  } catch {
    if (mine === volSeq) volumes.value = new Map()
  }
}, { immediate: true })

const rows = computed(() => chunks.value ? readDenseRows(chunks.value) : [])
const items = computed<MapItem[]>(() => {
  if (!chunks.value) return []
  if (isPoe2Data()) return poe2MapItems(rows.value)
  return volumes.value ? poe1MapItems(rows.value, volumes.value) : []
})
// PoE 2's category names (poe2/market.ts), loaded only in PoE 2.
const layout = shallowRef<MarketLayout | null>(null)
if (isPoe2Data()) import('./poe2/market').then(m => { layout.value = m.POE2_MARKET }).catch(() => {})
const tiles = computed(() => mapTiles(items.value, layout.value?.labels))
const hasListed = computed(() => items.value.some(i => i.basis === 'listed'))
const loading = computed(() => !!leagueId.value && (
  (!chunks.value && poeninja.isLoading.value) ||
  (!!chunks.value && !isPoe2Data() && volumes.value == null)))

const divine = computed(() => chunks.value ? poeninja.xchgRate.value || null : null)
// PoE 2 shows prices in Exalted Orbs; an Exalted Orb's own in chaos.
const exalt = computed(() => isPoe2Data() ? findExaltPrice(rows.value) : null)
function exaltFor (name: string) {
  return name === 'Exalted Orb' ? null : exalt.value
}

// ---- layout: the treemap in the box's own pixels ----
const box = shallowRef<HTMLElement | null>(null)
const size = shallowRef({ w: 640, h: 340 })
let observer: ResizeObserver | null = null
onMounted(() => {
  if (!box.value || typeof ResizeObserver === 'undefined') return
  observer = new ResizeObserver(([entry]) => {
    const { width, height } = entry.contentRect
    if (width > 0 && height > 0 && (Math.abs(width - size.value.w) > 0.5 || Math.abs(height - size.value.h) > 0.5)) size.value = { w: width, h: height }
  })
  observer.observe(box.value)
})
onBeforeUnmount(() => { observer?.disconnect() })

type Laid = { item: MapTile } & Rect
const laid = computed<Laid[]>(() => squarify(tiles.value, t => t.value, { x: 0, y: 0, w: size.value.w, h: size.value.h }))

function tileStyle (t: Laid) {
  return {
    left: `${t.x}px`,
    top: `${t.y}px`,
    width: `${t.w}px`,
    height: `${t.h}px`,
    background: tileBackground(t.item.change)
  }
}
// Text only where it can be read.
const fits = (t: Laid) => t.w >= 44 && t.h >= 18
const tall = (t: Laid) => t.h >= 36

function changeText (change: number | null) {
  if (change == null) return 'no 24h price'
  const r = Math.abs(change) >= 10 ? Math.round(change) : Math.round(change * 10) / 10
  return `${r > 0 ? '+' : r < 0 ? '−' : ''}${Math.abs(r)}%`
}

function openCategory (type: string) {
  marketState(props.config, true).priceCategory = type
  props.config.view = 'prices'
}

// ---- a tile's price history ----
const picked = shallowRef<string | null>(null)
const pickedItem = computed(() => {
  const t = tiles.value.find(t => t.key === picked.value)
  return t?.kind === 'item' ? t.item : null
})
function pick (key: string) {
  picked.value = picked.value === key ? null : key
}

const historyRows = shallowRef<DailyRow[]>([])
const historyLoading = shallowRef(false)
let historySeq = 0
watch([pickedItem, leagueId], async ([item, league]) => {
  const mine = ++historySeq
  historyRows.value = []
  if (!item || !league) { historyLoading.value = false; return }
  historyLoading.value = true
  try {
    const got = await dailyHistory(league, item)
    if (mine === historySeq) historyRows.value = got
  } catch {} finally {
    if (mine === historySeq) historyLoading.value = false
  }
})

const historyRanges = computed<HistoryRange[]>(() => {
  const item = pickedItem.value
  return item && ninjaWeek(item.chaos, item.graph as Array<number | null> | undefined, Date.now()).length >= 2 ? ['week', 'league'] : ['league']
})
function series (r: HistoryRange): HistoryPoint[] {
  const item = pickedItem.value
  if (!item) return []
  const now = Date.now()
  if (r === 'week') return ninjaWeek(item.chaos, Array.isArray(item.graph) ? item.graph as Array<number | null> : undefined, now)
  return leagueSeries(historyRows.value, { chaos: item.chaos, ts: now })
}
</script>

<style module>
.wrap { display: flex; flex-direction: column; min-height: 0; height: 100%; padding: var(--w-s2) var(--w-pad); gap: var(--w-s1); }
.map { position: relative; flex: 1 1 auto; min-height: 16rem; overflow: hidden; }
.tile {
  position: absolute; box-sizing: border-box; display: flex; flex-direction: column; justify-content: center; align-items: center;
  gap: 1px; padding: 2px 4px; overflow: hidden; border: 1px solid var(--w-panel-solid); color: var(--w-fg);
  text-align: center; line-height: 1.15; cursor: pointer;
}
.tile:hover { outline: 1px solid var(--w-line-strong); outline-offset: -1px; z-index: 1; }
.tile:focus-visible { outline: 1px solid var(--w-accent); outline-offset: -1px; z-index: 1; }
.on { outline: 2px solid var(--w-accent); outline-offset: -2px; z-index: 2; }
.name { align-self: stretch; min-width: 0; font-size: var(--w-fs-sm, 12px); }
.cat { color: var(--w-dim); }
.pct { align-self: stretch; min-width: 0; overflow: hidden; white-space: nowrap; font-family: var(--w-num); font-size: var(--w-fs-xs); opacity: 0.85; }
.caption { flex: none; }
.history { flex: none; border-top: 1px solid var(--w-line-soft); }
.head { display: flex; align-items: center; gap: var(--w-s2); padding: var(--w-s1) 0 0; }
</style>
