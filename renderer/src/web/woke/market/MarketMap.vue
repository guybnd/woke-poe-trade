<template>
  <div :class="$style.wrap">
    <div :class="$style.bar">
      <WSegmented v-model="mapView" :options="[
        { value: 'traded', label: 'Traded', title: 'Everything that trades on the exchange, sized by what changes hands a day' },
        { value: 'uniques', label: 'Uniques', title: 'Uniques, sized by what is listed of them (listings × price): poe.ninja has no trade count for uniques' }
      ]" />
    </div>
    <div ref="box" :class="$style.map" role="group" aria-label="Market map">
      <WSkeleton v-if="loading" :rows="8" />
      <WEmpty v-else-if="!leagueId" :art="{ currency: 'divine' }" data-market-state="no-league">
        No league picked
        <template #actions><button type="button" class="w-btn" @click="openSettingsPage(wm, 'Game & league')"><i class="fas fa-cog" /> Pick a league</button></template>
      </WEmpty>
      <WEmpty v-else-if="!chunks" :art="{ currency: 'divine' }" data-market-state="no-prices">
        poe.ninja's prices haven't loaded
        <template #actions><button type="button" class="w-btn" @click="retryPrices"><i class="fas fa-redo" /> Retry</button></template>
      </WEmpty>
      <WEmpty v-else-if="readFailed" :art="{ currency: 'divine' }" data-market-state="read-failed">
        <template v-if="volRead?.limited">poe.ninja asked to slow down. Trying again at {{ retryTime }}.</template>
        <template v-else>Couldn't read poe.ninja's {{ uniques ? 'unique listings' : 'trade volumes' }}</template>
        <template v-if="!volRead?.limited" #actions><button type="button" class="w-btn" @click="retryVolumes"><i class="fas fa-redo" /> Retry</button></template>
      </WEmpty>
      <WEmpty v-else-if="!tiles.length" :art="{ currency: 'divine' }">poe.ninja has no {{ uniques ? 'unique listings' : 'trade volumes' }} for this league yet.</WEmpty>
      <template v-else>
        <template v-for="t in laid" :key="t.item.key">
          <button v-if="t.item.kind === 'item'" v-item-tip="t.item.item" type="button" :class="[$style.tile, { [$style.on]: picked === t.item.key }]"
            :style="tileStyle(t)" :aria-label="`${t.item.item.name}, ${changeText(t.item.change)}`" :aria-pressed="picked === t.item.key"
            @click="pick(t.item.key)">
            <template v-if="fits(t)">
              <WIcon v-if="artSize(t)" :src="tileArt(t.item.item)" :class="$style.art" :style="{ width: `${artSize(t)}px`, height: `${artSize(t)}px` }" title="" data-tile-art />
              <span :class="nameClass(t)" data-tile-name :data-key="t.item.key" :data-full="t.item.item.name">{{ shortName.get(t.item.key) ?? t.item.item.name }}</span>
              <span v-if="tall(t) && t.item.change != null" :class="$style.pct">{{ changeText(t.item.change) }}</span>
            </template>
          </button>
          <button v-else-if="t.item.kind === 'category'" type="button" :class="$style.tile" :style="tileStyle(t)" :aria-label="`${tileLabel(t.item)}, ${changeText(t.item.change)}`"
            :title="`${t.item.count} smaller ${t.item.count === 1 ? 'item' : 'items'} together, ${changeText(t.item.change)}.`" data-tip-acts="click:Open in Prices"
            @click="openCategory(t.item.type)">
            <template v-if="fits(t)">
              <span :class="[nameClass(t), $style.cat]" data-tile-name :data-key="t.item.key" :data-full="tileLabel(t.item)">{{ shortName.get(t.item.key) ?? tileLabel(t.item) }}</span>
              <span v-if="tall(t) && t.item.change != null" :class="$style.pct">{{ changeText(t.item.change) }}</span>
            </template>
          </button>
          <div v-else :class="[$style.tile, $style.other]" :style="tileStyle(t)" role="img" :aria-label="`${tileLabel(t.item)}, ${changeText(t.item.change)}`"
            :title="`${t.item.count} items from the smallest categories together, ${changeText(t.item.change)}.`">
            <template v-if="fits(t)">
              <span :class="[nameClass(t), $style.cat]" data-tile-name :data-key="t.item.key" :data-full="tileLabel(t.item)">{{ shortName.get(t.item.key) ?? tileLabel(t.item) }}</span>
              <span v-if="tall(t) && t.item.change != null" :class="$style.pct">{{ changeText(t.item.change) }}</span>
            </template>
          </div>
        </template>
      </template>
    </div>
    <!-- The map's key (pick mkt-map A): what sets a tile's size, then its colour
         as a red to green bar with ticks. The whole sentence is the hover. -->
    <div :class="$style.legend" data-map-legend :title="legendTitle">
      <span :class="$style.size"><i class="far fa-square" /> {{ uniques ? 'listed value' : 'traded a day' }}</span>
      <span :class="$style.scale">
        <span :class="$style.grad" :style="{ background: legendGradient }" />
        <span :class="$style.ticks"><span>−{{ CHANGE_CLAMP }}%</span><span>0</span><span>+{{ CHANGE_CLAMP }}%</span></span>
      </span>
      <span>24h</span>
    </div>
    <div v-if="partialNote" class="w-faint text-xs" :class="$style.caption">{{ partialNote }}</div>

    <div v-if="pickedItem" :class="$style.history">
      <div :class="$style.head">
        <span v-item-tip="pickedItem" class="w-trunc" :class="rarityClass(pickedItem.type)">{{ pickedItem.name }}<span v-if="pickedItem.variant" class="w-dim ml-1">{{ pickedItem.variant }}</span></span>
        <WPrice :chaos="pickedItem.chaos" :divine="divine" :exalt="exaltFor(pickedItem.name)" :unit="pickedItem.name === 'Divine Orb' ? 'chaos' : 'auto'" />
        <WDelta :value="pickedItem.change == null ? null : pickedItem.change / 100" title="Change over the last 24 hours" />
        <span class="flex-1" />
        <span class="w-faint text-xs">{{ uniques ? 'Listed' : 'Traded a day' }}
          <WPrice :chaos="pickedItem.traded" :divine="divine" :exalt="exalt" /></span>
        <button type="button" class="w-icon-btn" title="Close price history" aria-label="Close price history" @click="picked = null"><i class="fas fa-times" /></button>
      </div>
      <!-- The Divine Orb's own line in chaos. -->
      <PriceHistoryChart :ranges="historyRanges" :series="series" :divine="pickedItem.name === 'Divine Orb' ? undefined : divine ?? undefined" :loading="historyLoading" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, inject, nextTick, onBeforeUnmount, onMounted, onScopeDispose, shallowRef, useCssModule, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { useLeagues } from '@/web/background/Leagues'
import { usePoeninja } from '@/web/background/Prices'
import { isPoe2Data } from '@/assets/data'
import { WDelta, WEmpty, WIcon, WPrice, WSegmented, WSkeleton, ninjaIcon, vItemTip } from '../ui'
import { ninjaArt } from './ninja-icons'
import { rarityClass } from '../search/search'
import PriceHistoryChart from '../price-insight/PriceHistoryChart.vue'
import { leagueSeries, ninjaWeek } from '../price-insight/history'
import type { HistoryPoint, HistoryRange } from '../price-insight/history'
import { lastWokePrices, onWokePricesLoaded } from './hook'
import type { DenseChunk } from './parse'
import { findExaltPrice } from './parse'
import { CHANGE_CLAMP, mapTiles, poe1MapItems, poe1UniqueItems, poe2MapItems, poe2UniqueItems, readDenseRows, squarify, tileBackground } from './market-map'
import { openSettingsPage } from '../dock/dock'
import type { MapItem, MapTile, Rect } from './market-map'
import { LISTED, TRADED, createVolumeReader } from './map-feed'
import type { VolumeRead } from './map-feed'
import { categoryLabel } from './browser'
import { formatTimeOfDay } from '../ui/format'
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

// Traded (exchange items by what trades) or uniques (by what is listed).
const mapView = computed({
  get: () => props.config.mapView ?? 'traded',
  set: (v: string) => { props.config.mapView = v === 'uniques' ? 'uniques' : 'traded' }
})
const uniques = computed(() => mapView.value === 'uniques')
// The legend: the tiles' own colours from a fall of 20% to a rise of 20%, and
// the caption it replaced as its hover.
const legendGradient = `linear-gradient(90deg, ${tileBackground(-CHANGE_CLAMP)}, ${tileBackground(0)}, ${tileBackground(CHANGE_CLAMP)})`
const legendTitle = computed(() => `${uniques.value ? 'Size: listed value (listings × price)' : 'Size: traded value'} · colour: 24h change, −${CHANGE_CLAMP}% to +${CHANGE_CLAMP}%`)
const source = computed(() => uniques.value ? LISTED : TRADED)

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

function retryPrices () {
  poeninja.queuePricesFetch()
}

// PoE 1: sizes from poe.ninja's exchange or unique pages (map-feed.ts), read
// only while the window is open, shown and the overlay is in front (it hides
// on blur, so never while Guy plays). A read with gaps asks its failed
// categories again once its wait is over, by one timer that stops with the
// tab. PoE 2: they come with the prices.
const reading = computed(() => isOpen.value && wm.active.value && !isPoe2Data())
const volRead = shallowRef<VolumeRead | null>(null)
const reader = createVolumeReader({
  active: () => reading.value,
  league: () => leagueId.value,
  source: () => source.value,
  onRead: (r) => { volRead.value = r }
})
function retryVolumes () {
  reader.refresh(true).catch(() => {})
}
watch([reading, leagueId, source], (now, before) => {
  // Another league or map: the old sizes don't apply. Hidden: kept, not re-read.
  if (!before || now[1] !== before[1] || now[2] !== before[2]) volRead.value = null
  reader.refresh().catch(() => {})
}, { immediate: true })
onScopeDispose(() => { reader.stop() })
const volumes = computed(() => volRead.value?.volumes ?? null)
// Every category failed: say so, instead of "no volumes".
const readFailed = computed(() => !isPoe2Data() && !!volRead.value && !volRead.value.volumes.size && volRead.value.failed.length + volRead.value.dropped.length > 0)
const retryTime = computed(() => volRead.value ? formatTimeOfDay(new Date(volRead.value.retryAt)) : '')
const partialNote = computed(() => {
  const r = volRead.value
  if (!r || readFailed.value || !(r.failed.length + r.dropped.length)) return ''
  const names = [...r.failed, ...r.dropped].map(t => categoryLabel(t)).join(', ')
  const next = r.limited ? `poe.ninja asked to slow down; trying again at ${retryTime.value}.` : r.failed.length ? 'Trying again shortly.' : ''
  return `Some categories didn't load (${names}), so they aren't on the map. ${next}`.trim()
})

const rows = computed(() => chunks.value ? readDenseRows(chunks.value) : [])
const items = computed<MapItem[]>(() => {
  if (!chunks.value) return []
  if (isPoe2Data()) return uniques.value ? poe2UniqueItems(rows.value) : poe2MapItems(rows.value)
  if (!volumes.value) return []
  return uniques.value ? poe1UniqueItems(rows.value, volumes.value) : poe1MapItems(rows.value, volumes.value)
})
// PoE 2's category names (poe2/market.ts), loaded only in PoE 2.
const layout = shallowRef<MarketLayout | null>(null)
if (isPoe2Data()) import('./poe2/market').then(m => { layout.value = m.POE2_MARKET }).catch(() => {})
const tiles = computed(() => mapTiles(items.value, layout.value?.labels))
const loading = computed(() => !!leagueId.value && (
  (!chunks.value && poeninja.isLoading.value) ||
  (!!chunks.value && !isPoe2Data() && volRead.value == null)))

const divine = computed(() => chunks.value ? poeninja.xchgRate.value || null : null)
// PoE 2 shows prices in Exalted Orbs; an Exalted Orb's own in chaos.
const exalt = computed(() => isPoe2Data() ? findExaltPrice(rows.value) : null)
function exaltFor (name: string) {
  return name === 'Exalted Orb' ? null : exalt.value
}

// ---- layout: squarified in the box's own pixels, placed in % so a stale size
// never pushes a tile past the edge ----
const box = shallowRef<HTMLElement | null>(null)
const size = shallowRef({ w: 640, h: 340 })
let observer: ResizeObserver | null = null
onMounted(() => {
  if (!box.value || typeof ResizeObserver === 'undefined') return
  observer = new ResizeObserver(([entry]) => {
    const { width, height } = entry.contentRect
    if (width > 0 && height > 0 && (Math.abs(width - size.value.w) > 0.5 || Math.abs(height - size.value.h) > 0.5)) size.value = { w: width, h: height }
    recheck()
  })
  observer.observe(box.value)
})
onBeforeUnmount(() => { observer?.disconnect() })

type Laid = { item: MapTile } & Rect
const laid = computed<Laid[]>(() => squarify(tiles.value, t => t.value, { x: 0, y: 0, w: size.value.w, h: size.value.h }))

function tileStyle (t: Laid) {
  return {
    left: `${t.x / size.value.w * 100}%`,
    top: `${t.y / size.value.h * 100}%`,
    width: `${t.w / size.value.w * 100}%`,
    height: `${t.h / size.value.h * 100}%`,
    background: tileBackground(t.item.change)
  }
}
// Text only where it can be read.
const fits = (t: Laid) => t.w >= 44 && t.h >= 18
// The % under the name; a second line of name only where both still fit.
const tall = (t: Laid) => t.h >= 36
const twoLines = (t: Laid) => t.h >= 52

// The item's art above its name, on tiles with room for it (none on small tiles):
// a third of the tile's short side, 20 to 48 px, with the name and % still under it.
function artSize (t: Laid): number {
  if (t.item.kind !== 'item' || !tileArt(t.item.item)) return 0
  // Under the art: one or two lines of name and the %, each ~14 px, plus padding.
  const room = Math.min(t.w - 8, t.h - (twoLines(t) ? 56 : tall(t) ? 40 : 24))
  if (room < 20) return 0
  return Math.max(20, Math.min(48, Math.round(Math.min(t.w, t.h) / 3), room))
}
function tileArt (i: MapItem): string | undefined {
  return ninjaIcon(i.type, i.name) ?? ninjaArt(i.type, i.name) ?? undefined
}
// A category tile holds the smaller items of that category: "12 more Currency",
// so it never reads as an item of that name.
function tileLabel (tile: MapTile): string {
  if (tile.kind === 'category') return `${tile.count} more ${tile.label}`
  return tile.kind === 'item' ? tile.item.name : tile.label
}

// Names break only between words. A two-line tile whose name has a word too
// wide for it (measured after layout) shows one line cut with an ellipsis instead.
const style = useCssModule()
// A name with a word wider than its tile: cut to what fits plus "…" here, not
// by CSS, so its text never runs past the tile (the hover tooltip has it whole).
// Measured off-screen from the full name, so a cut name is checked again as is.
const shortName = shallowRef(new Map<string, string>())
function nameClass (t: Laid) {
  if (shortName.value.has(t.item.key)) return [style.name, style.cut]
  return [style.name, style.clamp, twoLines(t) ? style.two : style.one]
}
async function checkWords () {
  await nextTick()
  const root = box.value
  if (!root) return
  const { fitNames, sameNames } = await import('./tile-names')
  const next = fitNames(root, shortName.value)
  if (!sameNames(next, shortName.value)) shortName.value = next
}
function recheck () { checkWords().catch(() => {}) }
watch(laid, recheck, { immediate: true, flush: 'post' })
// Widths change once the game font is in.
document.fonts?.ready.then(recheck).catch(() => {})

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
/* One line (two in tall tiles), broken only between words; a name that still
   doesn't fit ends in an ellipsis, never runs past its tile or splits a word. */
.name { align-self: stretch; min-width: 0; min-height: 0; flex: 0 1 auto; font-size: var(--w-fs-sm, 12px); overflow: hidden; }
/* Wrapped and clamped, so the text never runs sideways past its tile. */
.clamp { display: -webkit-box; -webkit-box-orient: vertical; overflow-wrap: normal; word-break: normal; }
.one { -webkit-line-clamp: 1; }
.two { -webkit-line-clamp: 2; }
/* A single word wider than the tile: cut with an ellipsis on one line. */
.cut { display: block; white-space: nowrap; text-overflow: ellipsis; }
.art { flex: none; object-fit: contain; }
.cat { color: var(--w-dim); }
.other { cursor: default; color: var(--w-dim); }
.pct { flex-shrink: 0; align-self: stretch; min-width: 0; overflow: hidden; white-space: nowrap; font-family: var(--w-num); font-size: var(--w-fs-xs); opacity: 0.85; }
/* width 0 + min-width 100%: a long note wraps to the window, never widens it. */
.caption { flex: none; width: 0; min-width: 100%; overflow-wrap: anywhere; }
.legend { flex: none; display: flex; align-items: center; gap: var(--w-s3); font-size: var(--w-fs-xs); color: var(--w-faint); }
.size { display: inline-flex; align-items: center; gap: 4px; white-space: nowrap; }
.scale { display: inline-flex; flex-direction: column; gap: 1px; width: 9rem; }
.grad { display: block; height: 6px; border-radius: var(--w-r-sm); border: 1px solid var(--w-line); }
.ticks { display: flex; justify-content: space-between; font-family: var(--w-num); line-height: 1; }
.bar { flex: none; display: flex; align-items: center; gap: var(--w-s2); }
.history { flex: none; border-top: 1px solid var(--w-line-soft); }
.head { display: flex; align-items: center; gap: var(--w-s2); padding: var(--w-s1) 0 0; }
</style>
