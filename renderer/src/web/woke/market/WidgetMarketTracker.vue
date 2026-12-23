<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <!-- Town and hideout, while a watched item is past one of your alerts. -->
    <DockItem :menu="dockMenu" :wake="unseenAlerts" id="market" title="Market" :show="dockShow" :badge="unseenAlerts || null"
      tone="down" :wm-id="config.wmId" card-width="20rem" @open-change="onCard">
      <template #card>
        <div style="padding: 4px var(--w-pad) 6px;" class="flex flex-col gap-0.5">
          <div v-for="w in alerted" :key="key(w)" class="flex justify-between gap-2">
            <span v-item-tip="w" class="w-trunc">{{ w.name }}<span v-if="w.variant" class="w-dim"> {{ w.variant }}</span></span>
            <span class="w-num whitespace-nowrap" :class="w.alertState === 'above' ? 'w-up' : 'w-down'">
              <WPrice :chaos="priceNow(w)" :divine="latest?.divine" :exalt="exaltFor(w.name)" /> {{ w.alertState === 'above' ? '≥' : '≤' }} {{ alertText(alertShown(w, w.alertState === 'above' ? 'aboveDiv' : 'belowDiv')) }}{{ alertUnitOf(w) }}
            </span>
          </div>
          <div v-if="latest?.divine" class="w-faint text-xs mt-1">Divine {{ exalt ? `${Math.round(latest.divine / exalt)} ex` : `${Math.round(latest.divine)}c` }} · poe.ninja</div>
        </div>
      </template>
    </DockItem>
    <!-- One width on every tab (pick mkt-search A): the window doesn't jump as you switch. -->
    <WPanel ref="panel" :title="config.wmTitle || 'Market'" icon="divine" :updated="latest?.ts ?? null" :fresh-min="40" :stale-min="180"
      width="46rem" size-key="prices" :max-height="filled ? '80vh' : undefined" :scroll="!filled" :fill="filled">
      <template v-if="collector.lastError.value" #banner>
        <WBanner>Could not save the latest prices ({{ collector.lastError.value }}). This shows the last saved prices and tries again at the next refresh.</WBanner>
      </template>
      <template #tabs>
        <WTabs v-model="config.view" :options="[
          { value: 'prices', label: GOTO_TARGETS['woke-market-tracker'].prices },
          { value: 'map', label: GOTO_TARGETS['woke-market-tracker'].map },
          { value: 'movers', label: 'Movers' },
          { value: 'watchlist', label: 'Watchlist', count: state.watchlist.length }
        ]" />
      </template>

      <!-- Prices has its own box in the same spot (MarketPrices: it filters the category). -->
      <template v-if="!prices" #toolbar>
        <div :class="$style.searchRow"><WField v-model="query" type="search" icon="fas fa-search" placeholder="Search every price" class="w-full" /></div>
        <template v-if="config.view === 'movers' || searching">
          <WSegmented v-model="config.period" :options="[
            { value: '6h', label: '6h' }, { value: '24h', label: '24h' }, { value: '7d', label: '7d' }
          ]" />
          <WSelect v-if="!searching" v-model="state.typeFilter" :options="typeOptions" style="max-width: 11rem;" />
          <WCorruptedFilter v-model="corrupted" />
          <WChip v-if="!searching" clickable :active="!config.showThin" :title="skipThinTitle()"
            @click="config.showThin = !config.showThin"><i class="fas fa-exclamation-circle" /> Skip low confidence</WChip>
        </template>
      </template>

      <template v-if="!prices && latest && (searching || (config.view === 'movers' && divMove != null))" #meta>
        <template v-if="searching">
          <span>{{ searchCount }} {{ searchCount === 1 ? 'price' : 'prices' }} for "{{ query.trim() }}"<template v-if="searchGroups.length >= PRICE_GROUP_LIMIT">, first {{ PRICE_GROUP_LIMIT }} items only</template></span>
          <WInfo text="Category and the Settings filters don't apply to a search." />
        </template>
        <template v-else>
          <span :title="unit === 'chaos' ? 'Moves below include this divine swing. Show prices in Divines (right-click a price) to remove it.' : 'Moves below are measured in divines.'">
            divine {{ divMove! >= 0 ? '+' : '' }}{{ (divMove! * 100).toFixed(1) }}% over {{ config.period }}</span>
        </template>
      </template>

      <MarketPrices v-if="prices" :config="config" :open="config.wmWants === 'show'" />
      <MarketMap v-else-if="config.view === 'map' && !searching" :config="config" :open="config.wmWants === 'show'" />
      <!-- Movers, Watchlist and a search with no league picked: the button that picks one. -->
      <WEmpty v-else-if="!league" :art="{ currency: 'divine' }" data-market-state="no-league">
        No league picked
        <template #actions><button type="button" class="w-btn" @click="openSettingsPage(wm, 'Game & league')"><i class="fas fa-cog" /> Pick a league</button></template>
      </WEmpty>
      <template v-else-if="searching">
        <WSkeleton v-if="!latest" :rows="8" />
        <WNoMatch v-else-if="!searchGroups.length" :query="query" @clear="query = ''"><template v-if="corrupted !== 'any'">The corrupted filter is on. </template>Rares, bases, flasks and cluster jewels have no saved price.</WNoMatch>
        <template v-else>
          <div class="w-row w-row--head" :class="$style.grid"><span /><span>Item</span><span>Then</span><span class="text-right">Now</span><span class="text-right">%</span></div>
          <template v-for="g in searchGroups" :key="groupKey(g)">
            <div v-if="g.variants.length > 1" v-item-tip="groupTip(g)" class="w-row" :class="$style.grid">
              <span />
              <span class="w-trunc inline-flex items-center gap-1.5" :class="rarityClass(g.type)">
                <WIcon :src="ninjaIcon(g.type, g.name) ?? undefined" />{{ g.name }}</span>
            </div>
            <div v-for="v in g.variants" :key="key(v)" v-item-tip="v" class="w-row" :class="$style.grid" tabindex="0"
              @contextmenu="rowMenu($event, v)" @keydown.w.prevent="toggleWatch(v)" @keydown.c.ctrl.prevent="copyName(v)">
              <button @click="toggleWatch(v)" :title="isWatched(v) ? 'Remove from watchlist' : 'Add to watchlist'" data-tip-keys="W"
                class="w-icon-btn" :class="{ 'w-icon-btn--on': isWatched(v) }">
                <i :class="isWatched(v) ? 'fas fa-star' : 'far fa-star'" />
              </button>
              <span v-if="g.variants.length > 1" class="w-trunc" :title="v.variant">{{ v.variant }}</span>
              <span v-else class="w-trunc inline-flex items-center gap-1.5" :class="rarityClass(v.type)" :title="v.type">
                <WIcon :src="ninjaIcon(v.type, v.name) ?? undefined" />{{ v.name }}<span v-if="v.variant" class="w-dim ml-1">{{ v.variant }}</span></span>
              <WPrice :chaos="searchThen(v)" :divine="latest?.divine" :exalt="exaltThenFor(v.name)" :unit="unitFor({ name: v.name, now: v.chaos })" class="w-dim" />
              <WPrice :chaos="v.chaos" :divine="latest?.divine" :exalt="exaltFor(v.name)" :unit="unitFor({ name: v.name, now: v.chaos })" :thin="thinTip(v)" />
              <WDelta :value="searchChange(v)" class="text-right" />
            </div>
          </template>
        </template>
      </template>

      <template v-else-if="config.view === 'movers'">
        <WSkeleton v-if="!latest" :rows="8" />
        <WEmpty v-else-if="moversNote === 'history'" :art="{ currency: 'divine' }" data-market-state="no-history" :title="`Not enough history yet for ${config.period}. Keep the app running and check back later.`">
          Not enough history for {{ config.period }}
          <template v-if="config.period !== '7d'" #actions>
            <button type="button" class="w-btn" @click="config.period = '7d'"><i class="fas fa-chart-line" /> Show 7d</button>
          </template>
        </WEmpty>
        <WEmpty v-else-if="moversNote === 'filters'" icon="fas fa-filter" data-market-state="no-movers">
          No items match these filters
          <template v-if="moverFiltersOn || minPriceOn" #actions>
            <button v-if="moverFiltersOn" type="button" class="w-btn" @click="clearMoverFilters"><i class="fas fa-times" /> Clear filters</button>
            <button v-if="minPriceOn" type="button" class="w-btn" title="The lowest price Movers shows is set in Settings" @click="openSettingsPage(wm, 'market')"><i class="fas fa-cog" /> Min price</button>
          </template>
        </WEmpty>
        <template v-else>
          <div class="w-row w-row--head" :class="$style.grid"><span /><span>Item</span><span>Then</span><span class="text-right">Now</span><span class="text-right">%</span></div>
          <div v-for="m in movers" :key="key(m)" v-item-tip="m" class="w-row" :class="$style.grid" tabindex="0"
            @contextmenu="rowMenu($event, m)" @keydown.w.prevent="toggleWatch(m)" @keydown.c.ctrl.prevent="copyName(m)">
            <button @click="toggleWatch(m)" :title="isWatched(m) ? 'Remove from watchlist' : 'Add to watchlist'" data-tip-keys="W"
              class="w-icon-btn" :class="{ 'w-icon-btn--on': isWatched(m) }">
              <i :class="isWatched(m) ? 'fas fa-star' : 'far fa-star'" />
            </button>
            <span class="w-trunc inline-flex items-center gap-1.5" :class="rarityClass(m.type)">
              <WIcon :src="ninjaIcon(m.type, m.name) ?? undefined" />{{ m.name }}<span v-if="m.variant" class="w-dim ml-1">{{ m.variant }}</span></span>
            <WPrice :chaos="m.then" :divine="latest?.divine" :exalt="exaltThenFor(m.name)" :unit="unitFor(m)" class="w-dim" />
            <WPrice :chaos="m.now" :divine="latest?.divine" :exalt="exaltFor(m.name)" :unit="unitFor(m)" :thin="thinTip(m)" />
            <WDelta :value="m.change" class="text-right" />
          </div>
        </template>
      </template>

      <template v-else>
        <WEmpty v-if="!state.watchlist.length" icon="far fa-star" data-market-state="no-watch" title="Star items in Movers, press W on a row, or search above to watch them.">
          Nothing watched yet
          <span :class="$style.steps"><i class="far fa-star" /> or <WKbd keys="W" /> on a row</span>
          <template #actions>
            <button type="button" class="w-btn" @click="config.view = 'movers'"><i class="fas fa-chart-line" /> Open Movers</button>
          </template>
        </WEmpty>
        <WSkeleton v-else-if="!latest" :rows="Math.min(8, state.watchlist.length)" />
        <div v-for="w in watchRows" :key="key(w.item)" v-item-tip="w.item" class="w-row" :class="$style.watchGrid" tabindex="0"
          @contextmenu="rowMenu($event, w.item)" @keydown.delete.self.prevent="toggleWatch(w.item)" @keydown.c.ctrl.self.prevent="copyName(w.item)">
          <button @click="toggleWatch(w.item)" title="Remove from watchlist" data-tip-keys="Del" class="w-icon-btn w-icon-btn--on">
            <i class="fas fa-star" />
          </button>
          <span class="w-trunc inline-flex items-center gap-1.5" :class="rarityClass(w.item.type)">
            <WIcon :src="ninjaIcon(w.item.type, w.item.name) ?? undefined" />{{ w.item.name }}<span v-if="w.item.variant" class="w-dim ml-1">{{ w.item.variant }}</span>
          </span>
          <!-- The alert column (pick mkt-alerts A): each set line as a chip, a dim bell when none. -->
          <button type="button" :class="$style.alerts" :title="alertTitle(w.item)" data-alert-chips
            :aria-expanded="alertKey === key(w.item)" @click="alertKey = alertKey === key(w.item) ? null : key(w.item)">
            <template v-if="hasAlert(w.item)">
              <span v-for="side in alertSides(w.item)" :key="side.side" class="w-chip" :class="[$style.achip, side.hit ? (side.side === 'aboveDiv' ? $style.hitUp : $style.hitDown) : '']"
                :data-alert-side="side.side === 'aboveDiv' ? 'above' : 'below'">
                {{ side.side === 'aboveDiv' ? '≥' : '≤' }} <span class="w-num">{{ alertText(side.value) }}</span><WIcon :currency="alertCoin(w.item)" /></span>
            </template>
            <i v-else class="fas fa-bell" :class="$style.bellOff" />
          </button>
          <WSpark :values="w.history" :times="w.times" :marks="watchMarks" :levels="alertLevels(w)" />
          <WPrice :chaos="w.now" :divine="latest?.divine" :exalt="exaltFor(w.item.name)" :thin="thinTip(w.live)" />
          <WDelta :value="w.change" title="Change over 24h" class="text-right" />
          <div v-if="alertKey === key(w.item)" :class="$style.editor" data-alert-editor>
            <span class="w-gold" title="Alert when the price is at or above">≥</span>
            <WField :model-value="alertShown(w.item, 'aboveDiv') ?? ''" type="number" placeholder="off" :suffix="alertUnitOf(w.item).trim()" style="width: 7rem;"
              label="Alert at or above" @update:model-value="setAlert(w.item, 'aboveDiv', $event)" />
            <span class="w-gold" title="Alert when the price is at or below">≤</span>
            <WField :model-value="alertShown(w.item, 'belowDiv') ?? ''" type="number" placeholder="off" :suffix="alertUnitOf(w.item).trim()" style="width: 7rem;"
              label="Alert at or below" @update:model-value="setAlert(w.item, 'belowDiv', $event)" />
          </div>
        </div>
      </template>

    </WPanel>
  </Widget>
</template>

<script lang="ts">
import { widgetMarketTrackerSpec } from '../widget-specs'
import type { MarketTrackerWidget } from './widget'

export default { widget: widgetMarketTrackerSpec }
</script>

<script setup lang="ts">
import { popupAnchor } from '../ui/window-anchor'
import { inject, computed, defineAsyncComponent, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { useLeagues } from '@/web/background/Leagues'
import { useMarketCollector } from './collector'
import { dailyHistory, dailyRowsForDate, latestSnapshots, snapshotAtOrBefore } from './db'
import { computeMovers, trendBaseline } from './analysis'
import { PRICE_GROUP_LIMIT, groupKey, groupTip, rarityClass, searchPrices } from '../search/search'
import WCorruptedFilter from '../ui/WCorruptedFilter.vue'
import { WInfo, WPanel, WTabs, WSegmented, WSelect, WField, WPrice, WDelta, WSpark, WEmpty, WIcon, WKbd, WSkeleton, WBanner, WChip, ninjaIcon, openMenu, toast, vItemTip } from '../ui'
import WNoMatch from '../ui/WNoMatch.vue'
import { copyText } from '../ui/copy'
import type { Mover } from './analysis'
import { itemKey, utcDate } from './types'
import { thinTip, skipThinTitle } from '../shared/thin-market'
import type { CorruptedFilter, PriceItem, Snapshot } from './types'
import { MIN_DIV, PERIOD_MS, alertScale, checkAlert, marketSearchRequest, marketState, migrateAlerts, minDivOf } from './widget'
import { priceUnit, typedNumber, typedUnit } from '../ui/small-unit'
import { findExaltPrice } from './parse'
import { isPoe2Data } from '@/assets/data'
import type { WatchedItem } from './widget'
import DockItem from '../dock/DockItem.vue'
import MarketPrices from './MarketPrices.vue'
import { usePatchMarks } from '../shared/use-patch-marks'
import { useGoto } from '../tab-bar/goto'
import { GOTO_TARGETS } from '../tab-bar/goto-targets'
import type { DockMenuAction } from '../dock/dock'
import { openSettingsPage } from '../dock/dock'
import { useZone } from '../shared/zone'

// The Map tab, loaded when it is first opened: kept out of startup.
const MarketMap = defineAsyncComponent(() => import('./MarketMap.vue'))

const props = defineProps<{
  config: MarketTrackerWidget
}>()

const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'Market'
  props.config.anchor = popupAnchor()
  props.config.view = 'prices'
  props.config.period = '24h'
  props.config.minChaos = 5
  props.config.typeFilter = ''
  props.config.watchlist = []
  wm.show(props.config.wmId)
}

// This game's watchlist and filters (PoE 2 keeps its own: marketState).
marketState(props.config, true)
const state = computed(() => marketState(props.config))

const collector = useMarketCollector({ poll: true })
// The Prices tab: poe.ninja's categories. Its rows come from MarketPrices.
const prices = computed(() => props.config.view === 'prices')
// Prices and the map hand their height to the tab (no window scroll); a
// search on the Map tab lists its hits like Movers.
const filled = computed(() => prices.value || (props.config.view === 'map' && !searching.value))
const leagues = useLeagues()
const league = computed(() => leagues.selectedId.value)

const latest = shallowRef<Snapshot | null>(null)
const movers = shallowRef<Mover[]>([])
// Why Movers is empty: too little history, or the filters hide everything.
const moversNote = shallowRef<'' | 'history' | 'filters'>('')
const watchRows = shallowRef<Array<{ item: WatchedItem, now: number | null, change: number | null, history: number[], times: number[], live?: { gaps?: number, vol?: number } }>>([])
// Game patches inside the watch lines' days get a thin mark on each line.
const watchMarks = usePatchMarks(() => {
  const times = watchRows.value.flatMap(w => w.times.length >= 2 ? [w.times[0], w.times[w.times.length - 1]] : [])
  return times.length ? [Math.min(...times), Math.max(...times)] : null
})
const divMove = shallowRef<number | null>(null)
const alertKey = shallowRef<string | null>(null)

// The player's unit (small-unit.ts), the same in every window (Guy's pick where A, 2026-12-19).
const unit = computed(() => priceUnit.value === 'div' ? 'div' : 'chaos')
const corrupted = computed({
  get: () => props.config.corrupted ?? 'any',
  set: (v: CorruptedFilter) => { props.config.corrupted = v }
})

// ---- search: every saved price, whatever the filters ----
const query = shallowRef('')
// What's new's Show me: the Prices tab (its lines carry the patch marks).
useGoto(props.config, 'woke-market-tracker', {
  prices: () => { query.value = ''; props.config.view = 'prices' },
  map: () => { query.value = ''; props.config.view = 'map' }
})
const searching = computed(() => query.value.trim().length >= 2)
const searchGroups = computed(() => searching.value
  ? searchPrices(latest.value?.items ?? [], query.value, { corrupted: corrupted.value })
  : [])
const searchCount = computed(() => searchGroups.value.reduce((n, g) => n + g.variants.length, 0))
// Prices a period ago, kept from the last Movers load.
const thenPrices = shallowRef(new Map<string, number>())
const divThenPrice = shallowRef<number | null>(null)
// PoE 2: the Exalted Orb's price then, so moves can be measured in exalts.
const exThenPrice = shallowRef<number | null>(null)
function searchThen (item: PriceItem) {
  return thenPrices.value.get(itemKey(item)) ?? null
}
function searchChange (item: PriceItem) {
  const prev = searchThen(item)
  if (!prev) return null
  const divNow = latest.value?.divine
  const exNow = exalt.value
  const ratio = unit.value === 'div'
    ? (divNow && divThenPrice.value ? divThenPrice.value / divNow : 1)
    : (priceUnit.value === 'ex' && exNow && exThenPrice.value && item.name !== 'Exalted Orb' ? exThenPrice.value / exNow : 1)
  return (item.chaos / prev) * ratio - 1
}
watch(marketSearchRequest, (text) => {
  if (text == null) return
  // Prices' box filters one category: a search of every price is Movers'.
  if (prices.value) props.config.view = 'movers'
  query.value = text
  // You asked for this item: an old filter mustn't hide it.
  props.config.corrupted = 'any'
  marketSearchRequest.value = null
}, { immediate: true })

const types = computed(() => Array.from(new Set(latest.value?.items.map(i => i.type) ?? [])).sort())
const typeOptions = computed(() => [{ value: '', label: 'All categories' }, ...types.value.map(t => ({ value: t, label: t }))])

// PoE 2: prices in Exalted Orbs, its everyday unit (an Exalted Orb's price in
// chaos); null in PoE 1. The Exalted Orb's own row stays in chaos.
const exalt = computed(() => isPoe2Data() && latest.value ? findExaltPrice(latest.value.items) : null)
function exaltFor (name: string) {
  return name === 'Exalted Orb' ? null : exalt.value
}
// A price from the period's start at that day's exalt, so "then" and "now"
// agree with the % change.
function exaltThenFor (name: string) {
  return name === 'Exalted Orb' ? null : exThenPrice.value ?? exalt.value
}
// Alert prices are kept in divines and typed in the player's unit, at the
// snapshot's rates (an Exalted Orb's own in chaos, a Divine Orb's in the unit
// below divines). With no snapshot yet, in divines.
function alertU (w: { name: string }) {
  return typedUnit({ divine: latest.value?.divine ?? null, exalt: exalt.value }, w.name)
}
function alertUnitOf (w: { name: string }) {
  const u = alertU(w)
  const known = u.label === 'div' || !!latest.value?.divine
  return !known ? ' div' : u.label === 'c' ? 'c' : ` ${u.label}`
}
function alertShown (w: WatchedItem, side: 'aboveDiv' | 'belowDiv'): number | null {
  const v = w[side]
  if (v == null || !(v > 0)) return null
  const d = latest.value?.divine
  return typedNumber(d ? v * alertScale(w.name, d) / alertU(w).chaos : v)
}

// "455,220": the amount as a price reads, its typed digits kept.
const alertText = (n: number | null) => n == null ? '' : n.toLocaleString('en-US', { maximumFractionDigits: 6 })

// Same unit for both prices in a row; the Divine Orb itself stays in chaos.
function unitFor (m: { name: string, now: number }) {
  const div = latest.value?.divine
  return div && m.name !== 'Divine Orb' && m.now >= div ? 'div' : 'chaos'
}

let latestSeq = 0
async function loadLatest () {
  const seq = ++latestSeq
  if (!league.value) { latest.value = null; return }
  let snap: Snapshot | null = null
  try {
    snap = (await latestSnapshots(league.value, 1))[0] ?? null
  } catch {}
  if (seq === latestSeq) latest.value = snap
}

// Each load gets a number; an older load finishing late is dropped.
let moversSeq = 0
let watchSeq = 0

// Every price a period before the snapshot, and the divine's then: Movers and
// the watchlist's change compare with the same prices.
async function pricesBefore (snap: Snapshot, period: '6h' | '24h' | '7d'): Promise<{ then: PriceItem[], divThen: number | null }> {
  const from = snap.ts - PERIOD_MS[period]
  let then: PriceItem[] = []
  let divThen: number | null = null
  if (period === '7d') {
    const rows = await dailyRowsForDate(snap.league, utcDate(from))
    then = rows
    divThen = rows.find(r => r.divine)?.divine ?? null
  } else {
    const prev = await snapshotAtOrBefore(snap.league, from)
    // With the app closed for a while the nearest snapshot can be days older
    // than the period; that isn't a 6h/24h move.
    const fresh = prev && from - prev.ts <= PERIOD_MS[period] / 4
    then = fresh ? prev.items : []
    divThen = fresh ? prev.divine : null
  }
  if (!then.length && period !== '6h') return trendBaseline(snap.items, period)
  return { then, divThen }
}

async function loadMovers () {
  const seq = ++moversSeq
  const snap = latest.value
  if (!snap) { movers.value = []; moversNote.value = ''; thenPrices.value = new Map(); divThenPrice.value = null; exThenPrice.value = null; return }
  const { then, divThen } = await pricesBefore(snap, props.config.period)
  if (seq !== moversSeq) return
  // PoE 2 (exalt set): the divine's move in exalts, its trade unit there,
  // unless the player reads in chaos (moves are in chaos then too).
  const exNow = exalt.value
  const exThen = exNow ? findExaltPrice(then) : null
  divMove.value = (snap.divine && divThen) ? (priceUnit.value === 'ex' && exNow && exThen ? (snap.divine / exNow) / (divThen / exThen) - 1 : snap.divine / divThen - 1) : null
  thenPrices.value = new Map(then.map(i => [itemKey(i), i.chaos]))
  divThenPrice.value = divThen
  exThenPrice.value = exThen
  if (!then.length) {
    movers.value = []
    moversNote.value = 'history'
    return
  }
  moversNote.value = ''
  // In PoE 2 the small unit is the Exalted Orb: moves and the lowest price in exalts.
  const inEx = exNow != null && priceUnit.value === 'ex'
  movers.value = computeMovers(snap.items, then, {
    // PoE 2 with no exalt price: no floor, rather than reading exalts as chaos.
    // The lowest price is kept in divines (no divine rate: no floor).
    minChaos: snap.divine ? minDivOf(state.value) * snap.divine : 0,
    type: state.value.typeFilter || undefined,
    limit: 50,
    unit: inEx ? 'div' : unit.value as 'chaos' | 'div',
    divNow: inEx ? exNow : snap.divine,
    divThen: inEx ? exThen : divThen,
    unitItem: inEx ? 'Exalted Orb' : undefined,
    hideThin: !props.config.showThin,
    corrupted: corrupted.value
  })
  if (!movers.value.length) moversNote.value = 'filters'
}

async function loadWatchlist () {
  const snap = latest.value
  if (!snap || !state.value.watchlist.length) { watchSeq++; watchRows.value = []; return }
  const current = new Map(snap.items.map(i => [itemKey(i), i]))
  const seq = ++watchSeq
  // The line and change in the player's unit, an orb's own in the next one
  // down (typedUnit); PoE 2's exalts from the Exalted Orb's own days.
  const exNow = exalt.value
  const { then, divThen } = await pricesBefore(snap, '24h')
  const before = new Map(then.map(i => [itemKey(i), i.chaos]))
  const exThen = exNow ? findExaltPrice(then) : null
  const exByDay = new Map(exNow
    ? (await dailyHistory(snap.league, { type: 'Currency', name: 'Exalted Orb', variant: '' })).map(r => [r.date, r.chaos])
    : [])
  const rows = await Promise.all(state.value.watchlist.map(async item => {
    const history = (await dailyHistory(snap.league, item)).slice(-14)
    const live = current.get(itemKey(item))
    const nowPrice = live?.chaos ?? null
    const now = typedUnit({ divine: snap.divine, exalt: exNow }, item.name)
    // A past price in that same unit; null when the unit had no price then.
    const inUnit = (chaos: number | undefined, divine: number | null | undefined, ex: number | null | undefined): number | null => {
      const rate = now.label === 'div' ? divine : now.label === 'ex' ? ex : 1
      return chaos != null && rate ? chaos / rate : null
    }
    const prev = inUnit(before.get(itemKey(item)), divThen, exThen)
    const shown = history.flatMap(r => {
      const v = inUnit(r.chaos, r.divine, exByDay.get(r.date))
      return v != null ? [{ v, ts: r.ts }] : []
    })
    return {
      item,
      now: nowPrice,
      change: (nowPrice != null && prev) ? nowPrice / now.chaos / prev - 1 : null,
      history: shown.map(r => r.v),
      times: shown.map(r => r.ts),
      live: live ? { gaps: live.gaps, vol: live.vol } : undefined
    }
  }))
  if (seq === watchSeq) watchRows.value = rows
}

// Fires a desktop notification once per threshold crossing.
function checkAlerts (snap: Snapshot) {
  const current = new Map(snap.items.map(i => [itemKey(i), i.chaos]))
  // Alerts saved in chaos or exalts, into divines at this snapshot's rates.
  if (state.value.watchlist.some(w => w.above != null || w.below != null)) {
    migrateAlerts(marketState(props.config, true), { divine: snap.divine, exalt: exalt.value }, isPoe2Data())
  }
  for (const w of state.value.watchlist) {
    if (!w.aboveDiv && !w.belowDiv) continue
    const chaos = current.get(itemKey(w)) ?? null
    const price = chaos != null && snap.divine ? chaos / alertScale(w.name, snap.divine) : null
    const { state, fire } = checkAlert(w, price)
    if (fire && chaos != null) notify(w, chaos, state!)
    if ((w.alertState ?? null) !== state) w.alertState = state
  }
}

function notify (w: WatchedItem, chaos: number, state: 'above' | 'below') {
  const limit = alertShown(w, state === 'above' ? 'aboveDiv' : 'belowDiv')
  const u = alertUnitOf(w)
  const body = `${alertText(typedNumber(chaos / alertU(w).chaos))}${u} is ${state === 'above' ? 'at or above' : 'at or below'} your ${alertText(limit)}${u} alert`
  try {
    if (typeof Notification === 'undefined') return
    const show = () => { const n = new Notification(`${w.name}${w.variant ? ` (${w.variant})` : ''}`, { body, silent: false }); n.onclick = null }
    if (Notification.permission === 'granted') show()
    else if (Notification.permission !== 'denied') Notification.requestPermission().then(p => { if (p === 'granted') show() }).catch(() => {})
  } catch {}
}

function hasAlert (w: WatchedItem) {
  return !!(w.aboveDiv || w.belowDiv)
}

function alertTitle (w: WatchedItem) {
  if (!hasAlert(w)) return 'Set a price alert'
  const parts = []
  if (w.aboveDiv) parts.push(`≥ ${alertText(alertShown(w, 'aboveDiv'))}${alertUnitOf(w)}`)
  if (w.belowDiv) parts.push(`≤ ${alertText(alertShown(w, 'belowDiv'))}${alertUnitOf(w)}`)
  return `Alert at ${parts.join(' or ')}`
}

// The set alert lines for the chips, in the typed unit; `hit` when crossed.
function alertSides (w: WatchedItem) {
  return (['aboveDiv', 'belowDiv'] as const).flatMap(side => {
    const value = alertShown(w, side)
    return value == null ? [] : [{ side, value, hit: w.alertState === (side === 'aboveDiv' ? 'above' : 'below') }]
  })
}
// The chip's orb: the unit the alert is typed in.
function alertCoin (w: { name: string }) {
  const u = alertUnitOf(w).trim()
  return u === 'c' ? 'chaos' : u === 'ex' ? 'exalted' : 'divine'
}
// Dashed lines on the row's price line at each alert, in the line's own unit.
function alertLevels (row: { item: WatchedItem }) {
  const w = row.item
  const d = latest.value?.divine
  if (!d || !hasAlert(w)) return []
  return alertSides(w).map(a => ({
    value: (w[a.side] as number) * alertScale(w.name, d) / alertU(w).chaos,
    title: `Alert ${a.side === 'aboveDiv' ? '≥' : '≤'} ${alertText(a.value)}${alertUnitOf(w)}`
  }))
}

// Movers' filters that Clear filters resets, and the Settings minimum price.
const moverFiltersOn = computed(() => !!state.value.typeFilter || corrupted.value !== 'any' || !props.config.showThin)
const minPriceOn = computed(() => minDivOf(state.value) > MIN_DIV)

// Movers' filters back to all: every category, corrupted or not, low confidence shown.
function clearMoverFilters () {
  state.value.typeFilter = ''
  corrupted.value = 'any'
  props.config.showThin = true
}

function setAlert (w: WatchedItem, side: 'aboveDiv' | 'belowDiv', value: string | number) {
  const n = Number(value)
  // Typed in the unit shown; with no snapshot yet that's divines.
  const d = latest.value?.divine
  const div = Number.isFinite(n) && n > 0 ? (d ? n * alertU(w).chaos / alertScale(w.name, d) : n) : null
  w[side] = div != null && div > 0 ? div : null
  // This side's alert from before the change of unit is done with.
  if (side === 'aboveDiv') delete w.above
  else delete w.below
  w.alertState = null
}

// ---- dock icon ----
const zone = useZone()
const alerted = computed(() => state.value.watchlist.filter(w => w.alertState != null))
const dockShow = computed(() => alerted.value.length > 0 && (zone.kind === 'town' || zone.kind === 'hideout'))
const seenAlerts = shallowRef(new Set<string>())
const unseenAlerts = computed(() => alerted.value.filter(w => !seenAlerts.value.has(`${itemKey(w)}:${w.alertState}`)).length)
function onCard (open: boolean) {
  if (open) seenAlerts.value = new Set(alerted.value.map(w => `${itemKey(w)}:${w.alertState}`))
}
function priceNow (w: WatchedItem) {
  return latest.value?.items.find(i => itemKey(i) === itemKey(w))?.chaos ?? null
}

watch([league, collector.revision], loadLatest, { immediate: true })
watch(latest, (snap) => { if (snap) checkAlerts(snap) })
watch([latest, () => props.config.period, () => state.value.minDiv, () => state.value.typeFilter, priceUnit, () => props.config.showThin, corrupted],
  () => { loadMovers().catch(() => {}) })
watch([latest, () => state.value.watchlist.length, priceUnit], () => { loadWatchlist().catch(() => {}) })

function key (item: { type: string, name: string, variant: string }) {
  return itemKey(item)
}

function isWatched (item: { type: string, name: string, variant: string }) {
  const k = itemKey(item)
  return state.value.watchlist.some(w => itemKey(w) === k)
}

function toggleWatch (item: { type: string, name: string, variant: string }) {
  const k = itemKey(item)
  if (isWatched(item)) {
    const before = state.value.watchlist
    state.value.watchlist = before.filter(w => itemKey(w) !== k)
    toast(`Stopped watching ${item.name}`, { undo: () => { state.value.watchlist = before }, anchor: panel.value?.el })
  } else {
    state.value.watchlist.push({ type: item.type, name: item.name, variant: item.variant })
  }
}

const panel = shallowRef<InstanceType<typeof WPanel> | null>(null)

function copyName (item: { name: string }) {
  copyText(item.name).then(ok => { if (ok) toast(`Copied "${item.name}"`, { anchor: panel.value?.el, ms: 1800 }) })
}

function rowMenu (e: MouseEvent, item: { type: string, name: string, variant: string }) {
  // Watch, copy, trade and wiki are in the item strip on top (v-item-tip).
  const watched = isWatched(item)
  openMenu(e, [
    ...(watched ? [{ label: 'Set price alert…', icon: 'fas fa-bell', action: () => { query.value = ''; props.config.view = 'watchlist'; alertKey.value = key(item) } }] : []),
    { label: 'Show only this category', icon: 'fas fa-filter', action: () => { query.value = ''; props.config.view = 'movers'; state.value.typeFilter = item.type } }
  ])
}

// The icon's right-click menu.
const dockMenu = computed<DockMenuAction[]>(() => [
  { label: 'Mark alerts as seen', icon: 'fas fa-check-double', disabled: unseenAlerts.value === 0, action: () => { onCard(true) } }
])
</script>

<style module>
.searchRow { flex: 1 1 100%; display: flex; min-width: 0; }
.grid {
  grid-template-columns: 22px minmax(0, 1fr) 64px 72px 52px;
}
/* The watchlist: star, name, alerts, price line, price, change. */
.watchGrid {
  grid-template-columns: 22px minmax(0, 1fr) 6.5rem 64px 72px 52px;
}
.alerts {
  display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-start; gap: 2px;
  min-width: 0; padding: 1px 0; background: none; border: 0; cursor: pointer; text-align: left;
}
.achip { gap: 2px; padding: 0 5px; color: var(--w-gold); border-color: color-mix(in srgb, var(--w-gold) 40%, transparent); }
.hitUp { color: var(--w-up); border-color: color-mix(in srgb, var(--w-up) 55%, transparent); }
.hitDown { color: var(--w-down); border-color: color-mix(in srgb, var(--w-down) 55%, transparent); }
.bellOff { font-size: var(--w-fs-xs); color: var(--w-faint); padding: 0 4px; }
.alerts:hover .bellOff { color: var(--w-fg); }
.editor { grid-column: 2 / -1; display: flex; flex-wrap: wrap; align-items: center; gap: var(--w-s2); padding: var(--w-s1) 0; }
.steps { display: block; margin-top: var(--w-s1); font-size: var(--w-fs-xs); color: var(--w-faint); }
</style>
