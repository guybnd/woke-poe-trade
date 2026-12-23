<template>
  <!-- woke: in PoE mode the rows wait for its code (one chunk), so they never redraw from Standard.
       If that code fails to load, Rows (poeKitFailed) rather than an empty window. -->
  <div v-if="show && (!poeMode || poeOn || poeKitFailed)" class="p-4 layout-column min-h-0">
    <!-- woke: the first thing in the window: an exchange item's cached poe.ninja card, or the bulk
         card (TradeBulk puts it here). No price row for single items: people price check anyway
         (WOKEPOET-933, Guy, Dec 5). -->
    <div ref="verdictSlot" class="w-pc-verdict-slot" :class="{ 'w-pc-results-stale': resultsDimmed }">
      <woke-ninja-verdict v-if="ninjaVerdictShown" :item="item" :filters="itemFilters" :api="tradeAPI" />
    </div>
    <!-- woke: an item the trade site no longer lists (PoE 1's old scarabs and fragments, Guy's pick B,
         2026-12-20): said plainly, and nothing searches. -->
    <p v-if="retired" :class="$style.retired" data-retired-item>
      <span :class="$style.retiredHead">Retired item</span>
      The trade site no longer lists it, so there is nothing to search.
    </p>
    <filter-name
      ref="nameComponent"
      :filters="itemFilters"
      :stats="itemStats"
      :item="item">
      <!-- woke: poe.ninja's mark, icon only (pick N1): the price and change in its hover, a click opens
           the chart. Before a search it's PriceTrend's; after, PriceVerdict's (teleported in here). -->
      <template #ninja>
        <price-trend v-if="showTrendCard" inline
          :item="item"
          :filters="itemFilters" />
        <span ref="ninjaSlot" class="w-pc-ninja-slot" />
      </template>
      <template #meta>
        <woke-dust-chip v-if="item.dustEquivalent" :amount="item.dustEquivalent" />
        <woke-dust-verdict-chip v-if="item.dustEquivalent" :item="item" />
      </template>
      <template #build><woke-build-fit-chip :item="item" /></template>
      <woke-filter-verdict-chip :item="item" />
      <woke-deck-verdict-chip v-if="item.info.refName === 'Stacked Deck'" :item="item" />
      <!-- woke: Vaal it? on a max-level 20% one of this gem; outcomes on hover (Guy's pick V3, 2026-11-21). -->
      <woke-vaal-chip v-if="isGem && tradeAPI === 'trade'" :item="item" :league="itemFilters.trade.league" />
      <!-- woke: Imbue it? which Soul Core pays on this gem (PoE 1 only: PoE 2 has no imbuing). -->
      <woke-imbue-chip v-if="isGem && !isPoe2 && tradeAPI === 'trade'" :item="item" />
      <!-- woke: Roll presets, High roll and Base price are PoE 1 only (PoE 2 gaps pick A, 2026-12-01). -->
      <woke-high-roll-chip v-if="!isPoe2 && item.rarity === 'Unique'" :item="item" :stats="itemStats" @search="searchAfterPreset" />
      <!-- woke: a unique: what 6-link, 5-link, Corrupted, Foil, Foulborn (PoE 2: Corrupted, sockets)
           copies sell for against a plain one; a chip's click searches that version (WOKEPOET-901, pick A). -->
      <template v-if="item.rarity === 'Unique'" #versions>
        <woke-unique-premiums :item="item" :league="itemFilters.trade.league" :searched="searched"
          :filters="itemFilters" :stats="itemStats" @search="searchAfterPreset" />
      </template>
      <woke-base-ninja-chip v-if="!isPoe2 && item.rarity !== 'Unique'" :item="item" :league="itemFilters.trade.league" @search="rollPresets?.runBase()" />
    </filter-name>
    <!-- woke: poe.ninja's chart, under the name line whose mark opened it (PriceVerdict puts it here). -->
    <div ref="chartSlot" class="w-pc-chart-slot" :class="{ 'w-pc-results-stale': resultsDimmed }" />
    <!-- woke: before a search, the same mark opens poe.ninja's 7-day card here. poeprices' guess shows
         only with its setting on (off by default). -->
    <template v-if="!wokeVerdictShown">
      <price-prediction v-if="showPredictedPrice" class="mb-4"
        :item="item" />
      <price-trend v-else-if="ninjaCardOpen && !ninjaVerdictShown"
        :item="item"
        :filters="itemFilters" />
    </template>
    <woke-map-strip v-if="!isPoe2" :item="item" :stats="itemStats" :filters="itemFilters" :worth="isNightmareMap" :add-mods="!presets.some(p => p.active && p.id === 'filters.preset_bulk')" class="mb-2">
      <!-- woke: a Nightmare Map's worth sits under the map section (Guy's pick A, 2026-11-21). -->
      <template v-if="isNightmareMap" #worth><woke-nightmare-strip :item="item" /></template>
    </woke-map-strip>
    <!-- woke: PoE 2 waystones and precursor tablets (map-mods/poe2, its own chunk). -->
    <woke-poe2-map-strip v-if="poe2MapItem" :item="item" class="mb-2" />
    <!-- woke: a PoE 2 Logbook or Saga: what it does and the remnant mods you marked. -->
    <woke-poe2-expedition-strip v-if="poe2ExpeditionItem" :item="item" class="mb-2" />
    <!-- woke: a Valdo map: Void and Reward for the trade search, and its mods. -->
    <woke-valdo-strip v-if="item.mapCompletionReward" :item="item" :stats="itemStats" :filters="itemFilters" class="mb-2" />
    <!-- woke: the gem's other versions with poe.ninja prices; a row searches trade only when clicked. -->
    <woke-gem-versions v-if="isGem && tradeAPI === 'trade'" :item="item" :filters="itemFilters" class="mb-2" />
    <!-- woke: 3.30 Wickerman module, Viscera versions and drop sources (remove with the league). -->
    <woke-viscera-strip v-if="isViscera" :item="item" class="mb-2" />
    <!-- woke: PoE 1's Inscribed Ultimatum deal and a Chronicle's rooms (special-items, its own chunk). -->
    <woke-ultimatum-strip v-if="special === 'ultimatum'" :item="item" class="mb-2" />
    <woke-temple-strip v-if="special === 'temple'" :item="item" :filters="itemFilters" :stats="itemStats" class="mb-2" />
    <!-- woke: where a divination card drops (Divcord). -->
    <woke-card-drops v-if="isDivCard" :name="item.info.refName" compact class="mb-2" />
    <!-- woke: a Nightmare Map goes into any of the five T17 maps; boss fragment value of each (Boss runs module). -->
    <woke-nightmare-strip v-if="isNightmareMap && !stripProps" :item="item" class="mb-2" />
    <filters-block
      ref="filtersComponent"
      :filters="itemFilters"
      :stats="rowStats"
      :local-rows="localRows"
      :on-strip="!!stripProps || !!item.mapCompletionReward"
      :item="item"
      :presets="presets"
      @preset="selectPreset"
      @submit="doSearch = true">
      <template #rolls>
        <woke-roll-presets v-if="!isPoe2" ref="rollPresets" :stats="rowStats" :item="item" :filters="itemFilters" :league="itemFilters.trade.league" @apply="searchAfterPreset" />
      </template>
    </filters-block>
    <!-- woke: over the old results' toolbar, so the listings stay where they are. -->
    <div v-if="!doSearch && !noLiveSearch" class="flex justify-between items-center" :class="{ 'w-pc-search-row': resultsStale }">
      <div class="flex" @mouseenter="handleSearchMouseenter" @mouseleave="cancelSearchHover">
        <!-- woke: a click drops the hover's pending search, or an edit made right after re-searches. -->
        <button class="btn w-pc-primary" :class="{ 'w-pc-glow': searchGlow }" @click="cancelSearchHover(); doSearch = true" style="min-width: 5rem;">{{ t('Search') }}</button>
      </div>
      <!-- woke: one search that shows only sellers with 2+ copies, loading more listings as needed.
           Outside the hover area above, so reaching it doesn't start a plain search. -->
      <button v-if="canSearchBulk" class="btn ml-1 mr-auto whitespace-nowrap" data-search-bulk
        title="Search, then show only sellers with 2 or more copies at one price. Loads more listings (up to 100) if fewer than 10 sellers show."
        @click="cancelSearchHover(); searchBulk()">Search bulk</button>
      <!-- woke: maps on the bulk exchange: each seller once with their stock (WOKEPOET-523). One exchange search, on the click. -->
      <button v-if="mapEx" class="btn ml-1 whitespace-nowrap" :class="{ 'mr-auto': !canSearchBulk }" data-search-exchange
        :title="exchangeTitle" @click="cancelSearchHover(); searchExchange()">Exchange</button>
      <!-- woke: TradeListing says here whether the old results were filtered here or need a search. -->
      <div ref="searchStatusSlot" class="w-pc-status-slot" />
      <trade-links v-if="tradeAPI === 'trade'"
        :get-link="makeTradeLink" :suggest-name="() => proposeSearchName(item, itemStats)" />
    </div>
    <!-- woke: the Flip tab, only for items with a mod a swap can change. It searches only on a click. -->
    <!-- woke: the picked tab sits a few px higher by design, which the layout gate's row check can read as a wrap. -->
    <w-tabs v-if="showFlipTab" class="mt-2" data-layout-ok="two tabs; the picked one is raised by design, never wrapped"
      :model-value="swap.view.value"
      :options="[{ value: 'results', label: 'Results' }, { value: 'flip', label: 'Flip', count: swap.candidates.value.length }]"
      @update:model-value="v => { swap.view.value = v as 'results' | 'flip' }" />
    <woke-swap-flip v-if="showFlipTab && swap.view.value === 'flip'" :swap="swap" />
    <!-- woke: shows the last search until the next one, however the filters change meanwhile. -->
    <trade-listing
      v-if="tradeAPI === 'trade' && searched && !exchangeView"
      v-show="!(showFlipTab && swap.view.value === 'flip')"
      ref="tradeService"
      :filters="searched.filters"
      :stats="searched.stats"
      :item="item"
      :stale="resultsStale"
      :narrow="narrowed"
      :dim="resultsDimmed"
      @glow="searchGlow = $event"
      @any-rarity="searchAnyRarity"
      @reset="resetTradeResults">
      <template v-if="mapEx" #chips>
        <button type="button" class="w-pc-bulk ml-1" data-exchange-chip :title="exchangeTitle" @click="searchExchange">Exchange</button>
      </template>
    </trade-listing>
    <!-- woke: an item you have listed at Faustus: set a new price on it (Net worth › Listed). -->
    <woke-listed-price-bar v-if="listedBarOn" :item="item" />
    <trade-bulk
      v-if="(tradeAPI === 'bulk' || exchangeView) && doSearch"
      ref="tradeService"
      :filters="itemFilters"
      :item="bulkItem"
      @reset="resetTradeResults">
      <template v-if="exchangeView" #chips>
        <button type="button" class="w-pc-bulk on" aria-pressed="true" data-exchange-chip
          :title="mapEx?.backTitle" @click="leaveExchange">Exchange</button>
      </template>
      <template v-if="exchangeView" #error-actions>
        <button class="btn" @click="leaveExchange">Back to listings</button>
      </template>
    </trade-bulk>
    <p v-if="showComplexityHint" :class="$style.complexityHint">
      <i class="fas fa-info-circle" />
      {{ t('item.complexity_hint') }}
    </p>
    <stack-value :filters="itemFilters" :item="item"/>
    <!-- woke: upstream's Patreon box is gone from the price check; Settings › Credits thanks Awakened PoE Trade, poe.ninja and poeprices. -->
  </div>
</template>

<script lang="ts">
import { defineComponent, PropType, watch, ref, nextTick, computed, provide, inject, shallowRef, onUnmounted, ComponentPublicInstance, toRaw } from 'vue'
import { lazyPart } from '@/web/price-check/lazy-part'
import { isWarmItem } from '@/web/price-check/warm-state'
import { useI18n } from '@/web/i18n'
import { ItemRarity, ItemCategory, ParsedItem } from '@/parser'
import { failureReason } from '@/parser/Parser'
import { uiTrace } from '../woke/app/ui-trace'
import TradeListing from './trade/TradeListing.vue'
import TradeLinks from './trade/TradeLinks.vue'
import { proposeSearchName } from '@/web/woke/trade-searches/propose-name'
import { apiToSatisfySearch, getTradeEndpoint } from './trade/common'
import PriceTrend from './trends/PriceTrend.vue'
import FiltersBlock from './filters/FiltersBlock.vue'
import { createPresets } from './filters/create-presets'
import PricePrediction from './price-prediction/PricePrediction.vue'
import StackValue from './expected-value/StackValue.vue'
import WokeRollPresets from '@/web/woke/price-insight/RollPresets.vue'
import WokeFilterVerdictChip from '@/web/woke/loot-filter/FilterVerdictChip.vue'
import FilterName from './filters/FilterName.vue'
import { provideSwap } from '@/web/woke/harvest-swap/useSwap'
import { provideStatActions } from '@/web/woke/price-insight/stat-actions'
import { applyConquestPick, conquestPick } from '@/web/woke/related-family/conquest-pick'
import { applyTickPrefs } from '@/web/woke/price-insight/tick-prefs'
import { applyMagicBase } from '@/web/woke/price-insight/magic-base'
import { implicitTable } from '@/web/woke/price-insight/eldritch-listing'
import { refillEldritchRows } from '@/web/woke/price-insight/eldritch-refill'
import { provideCatalystFilter } from '@/web/woke/price-insight/catalyst-filter'
import { WTabs } from '@/web/woke/ui'
import { CATEGORY_TO_TRADE_ID, createTradeRequest } from './trade/pathofexile-trade'
import { forActiveGame, tradeSitePath } from './trade/poe2-trade'
import { isPoe2Data } from '@/assets/data'
import { isRetiredItem } from '@/web/woke/price-insight/retired-item'
import { specialPanel } from '@/web/woke/special-items/panel'
import { rawClone } from '@/web/woke/raw-clone'
import { rolledSwap, swapRolledUnique } from '@/web/woke/price-insight/rolled-unique-swap'
import type { ResultsState } from '@/web/woke/price-insight/local-filter'
// woke: loaded with the first search, not at startup (the startup JS budget).
type LocalFilter = typeof import('@/web/woke/price-insight/local-filter')
const loadLocalFilter = () => import('@/web/woke/price-insight/local-filter')
import { AppConfig } from '@/web/Config'
import { poe2DefaultCurrency } from './trade/poe2-currency'
import { isModuleOn, isWidgetTypeOn } from '@/web/woke/modules'
import { FilterOrGroup, FilterPreset, ItemFilters } from './filters/interfaces'
import { PriceCheckWidget } from '../overlay/interfaces'
import { useLeagues } from '@/web/background/Leagues'
import { priceView, ninjaCardOpen } from '@/web/woke/price-insight/view'
import { holdBulkSearch, fixedPriceItem, isUnidUniqueJewel, isUnidVariableUnique, isPoe2UnidUnique, chaosOrbRow } from '@/web/woke/price-insight/ninja-first'
import { exactDetailsId } from './trends/getDetailsId'
import { usePoeninja } from '@/web/background/Prices'
import { poeMode, poeOn, poeKitFailed, loadPoeKit } from '@/web/woke/price-insight/window-style'

const SEARCH_HOVER_MS = 150

export default defineComponent({
  name: 'CheckedItem',
  components: {
    // woke: lazy, so the map strip and its checks stay out of the startup bundle.
    WokeMapStrip: lazyPart(() => import('@/web/woke/map-mods/MapModStrip.vue')),
    WokePoe2MapStrip: lazyPart(() => import('@/web/woke/map-mods/poe2/Poe2Strip.vue')),
    WokePoe2ExpeditionStrip: lazyPart(() => import('@/web/woke/map-mods/poe2/Poe2ExpeditionStrip.vue')),
    WokeListedPriceBar: lazyPart(() => import('@/web/woke/net-worth/ListedPriceBar.vue')),
    WokeValdoStrip: lazyPart(() => import('@/web/woke/valdo/ValdoStrip.vue')),
    // Loads when the Flip tab is first opened.
    WokeSwapFlip: lazyPart(() => import('@/web/woke/harvest-swap/SwapFlip.vue')),
    WokeGemVersions: lazyPart(() => import('@/web/woke/gem-versions/GemVersions.vue')),
    WokeVaalChip: lazyPart(() => import('@/web/woke/gem-versions/VaalChip.vue')),
    WokeImbueChip: lazyPart(() => import('@/web/woke/soul-cores/ImbueChip.vue')),
    WokeVisceraStrip: lazyPart(() => import('@/web/woke/wickerman/VisceraStrip.vue')),
    WokeUltimatumStrip: lazyPart(() => import('@/web/woke/special-items/UltimatumStrip.vue')),
    WokeTempleStrip: lazyPart(() => import('@/web/woke/special-items/TempleStrip.vue')),
    WokeCardDrops: lazyPart(() => import('@/web/woke/card-drops/CardDrops.vue')),
    WokeNightmareStrip: lazyPart(() => import('@/web/woke/boss-runs/NightmareStrip.vue')),
    // The poe.ninja verdict before an exchange search (WOKEPOET-479).
    WokeNinjaVerdict: lazyPart(() => import('@/web/woke/price-insight/NinjaVerdict.vue')),
    WTabs,
    // woke: chips for a few kinds of item load with their first check (the startup JS budget).
    WokeDustChip: lazyPart(() => import('@/web/woke/price-insight/DustChip.vue')),
    WokeDustVerdictChip: lazyPart(() => import('@/web/woke/disenchant/DustVerdictChip.vue')),
    WokeRollPresets,
    // Loaded on the first check: out of startup (it brings the build model).
    WokeBuildFitChip: lazyPart(() => import('@/web/woke/pob-builds/BuildFitChip.vue')),
    WokeUniquePremiums: lazyPart(() => import('@/web/woke/price-insight/UniquePremiums.vue')),
    WokeHighRollChip: lazyPart(() => import('@/web/woke/price-insight/HighRollChip.vue')),
    WokeBaseNinjaChip: lazyPart(() => import('@/web/woke/price-insight/BaseNinjaChip.vue')),
    WokeFilterVerdictChip,
    WokeDeckVerdictChip: lazyPart(() => import('@/web/woke/stacked-decks/DeckVerdictChip.vue')),
    PricePrediction,
    TradeListing,
    // woke: only exchange items need it, so it loads when one is checked (startup JS budget).
    TradeBulk: lazyPart(() => import('./trade/TradeBulk.vue')),
    TradeLinks,
    PriceTrend,
    FiltersBlock,
    FilterName,
    StackValue
  },
  props: {
    item: {
      type: Object as PropType<ParsedItem>,
      required: true
    },
    advancedCheck: {
      type: Boolean,
      required: true
    },
    /** woke: asked for from inside the overlay (a menu's Price check, Ctrl+Space), so it wants listings. */
    live: {
      type: Boolean,
      default: false
    },
    /** woke: the hidden window's warm-up item (warm-check.ts): never searches, asks no website. */
    warm: {
      type: Boolean,
      default: false
    }
  },
  emits: ['build-error'],
  setup (props, { emit }) {
    const widget = computed(() => AppConfig<PriceCheckWidget>('price-check')!)
    const leagues = useLeagues()

    const verdictSlot = shallowRef<HTMLElement | null>(null)
    provide('price-verdict-slot', verdictSlot)
    // poe.ninja's mark on the name line: PriceVerdict puts its own there after a search.
    const ninjaSlot = shallowRef<HTMLElement | null>(null)
    provide('price-ninja-slot', ninjaSlot)
    const chartSlot = shallowRef<HTMLElement | null>(null)
    provide('price-chart-slot', chartSlot)
    const searchStatusSlot = shallowRef<HTMLElement | null>(null)
    provide('price-search-status-slot', searchStatusSlot)
    provide('price-check-search', () => { nextTick(() => { doSearch.value = true }) })
    // woke: few whites listed (TradeListing's nudge): the rarity chip to Any, then search.
    function searchAnyRarity () {
      const rarity = itemFilters.value.rarity
      if (rarity) { rarity.value = 'nonunique'; rarity.disabled = false }
      nextTick(() => { doSearch.value = true })
    }

    const poeninja = usePoeninja()
    // woke: poe.ninja's price for the exact item, read when the item comes in.
    const ninjaChaos = shallowRef<number | null>(null)
    let waitingForPrices = false
    function readNinjaChaos (item: ParsedItem): number | null {
      const q = exactDetailsId(item)
      if (!q || itemFilters.value.trade.league !== leagues.selectedId.value) return null
      return (chaosOrbRow(item, poeninja.xchgRate.value) ?? poeninja.findPriceByQuery(q))?.chaos || null
    }
    // poe.ninja loads for this league (Prices.ts) and hasn't yet.
    function pricesPending (): boolean {
      const league = leagues.selected.value
      return poeninja.updatedAt.value == null && Boolean(league?.isPopular) && league?.realm === 'pc-ggg' &&
        itemFilters.value.trade.league === league?.id
    }

    const presets = ref<{ active: string, presets: FilterPreset[] }>(null!)
    const itemFilters = computed(() => presets.value.presets.find(preset => preset.id === presets.value.active)!.filters)
    const itemStats = computed(() => presets.value.presets.find(preset => preset.id === presets.value.active)!.stats)
    // woke: a map's mods and numbers are set on the map strip, so the rows leave them out.
    // The trade ids the map strip shows as chips, set by the strip while it's up (MapModStrip.vue).
    const stripProps = shallowRef<ReadonlySet<string> | null>(null)
    provide('map-strip-owns', stripProps)
    const rowStats = computed(() => {
      // Only while the strip is up: with Map mods off, the map's mods stay rows.
      // A Valdo map's Void filter is on the Valdo strip, which is always up.
      const onStrip = (s: FilterOrGroup) => !s.group && (!!s.roomStrip || !!s.valdoVoid || !!s.mapKind || !!s.mapExtra || (stripProps.value != null && (!!s.mapMod || !!s.mapLine || stripProps.value.has(s.tradeId[0]))))
      return itemStats.value.some(onStrip) ? itemStats.value.filter(s => !onStrip(s)) : itemStats.value
    })
    const doSearch = ref(false)
    // woke: chaos for divines trades in the game's Currency Exchange; the trade site's
    // offers are mostly stray "1 div per chaos" notes, so a Chaos Orb never searches
    // there (Guy's pick Z, WOKEPOET-768). Sync, so no search starts in between.
    // Only while poe.ninja's verdict shows instead (ninjaHolds): with poe.ninja first off, or
    // another league than poe.ninja's, a Chaos Orb searches as before.
    // woke: PoE 1's exchange items the trade site dropped (items.ndjson tradeRetired,
    // scripts/trade-retired.mjs): no search at all, the window says it's retired.
    const retired = computed(() => isRetiredItem(props.item, leagues.selectedId.value))
    const noLiveSearch = computed(() => props.warm || retired.value || (widget.value.wokeNinjaFirst !== false &&
      chaosOrbRow(props.item, poeninja.xchgRate.value) != null && readNinjaChaos(props.item) != null))
    watch(doSearch, (on) => { if (on && noLiveSearch.value) doSearch.value = false }, { flush: 'sync' })
    let searchHover: ReturnType<typeof setTimeout> | undefined
    function cancelSearchHover () {
      clearTimeout(searchHover)
    }
    onUnmounted(cancelSearchHover)

    // woke: PoE mode searches on Enter, wherever focus is in the window (or nowhere,
    // as when the overlay has just opened or a clicked line turned into a row).
    // A button reached with Tab keeps its own Enter; one the mouse clicked doesn't.
    function searchOnEnter (e: KeyboardEvent) {
      if (e.key !== 'Enter' || !poeOn.value || e.repeat || e.isComposing || e.defaultPrevented) return
      const win = document.getElementById('price-window')
      // Hidden, the window keeps its last item: Enter must never search for it.
      if (!win || win.offsetParent == null) return
      const el = e.target as HTMLElement
      if (el !== document.body && !win.contains(el)) return
      if (el.closest('textarea, select, [contenteditable], [role="menu"], a')) return
      if (el instanceof HTMLInputElement && (el.type === 'checkbox' || el.type === 'radio')) return
      if (el.closest('button, [role="button"]') && el.matches(':focus-visible')) return
      e.preventDefault()
      doSearch.value = true
    }
    // Listening only while PoE mode is on.
    watch(poeOn, (on) => {
      if (on) document.addEventListener('keydown', searchOnEnter)
      else document.removeEventListener('keydown', searchOnEnter)
    }, { immediate: true })
    watch(poeMode, (on) => { if (on) loadPoeKit().catch(() => {}) }, { immediate: true })
    onUnmounted(() => document.removeEventListener('keydown', searchOnEnter))
    // woke: what the listings on screen were searched with. A copy, so ticking a mod
    // can't reach them before the next search. Trade options are shared: the listing's
    // own controls change them, and that searches again (see the watcher below).
    const searched = shallowRef<{ filters: ItemFilters, stats: FilterOrGroup[] } | null>(null)
    const resultsStale = computed(() => !doSearch.value && searched.value != null && tradeAPI.value === 'trade')
    const tradeAPI = ref<'trade' | 'bulk'>('bulk')

    // woke: a map's bulk exchange entry, shown by TradeBulk instead of the listings
    // after the Exchange click (WOKEPOET-523). Any other search goes back to listings.
    // Loaded with the first map checked, not at startup (startup JS budget).
    const mapExMod = shallowRef<typeof import('@/web/woke/price-insight/map-exchange') | null>(null)
    watch(() => props.item, (item) => {
      if (item.category === ItemCategory.Map && !mapExMod.value) {
        import('@/web/woke/price-insight/map-exchange').then(m => { mapExMod.value = m }, () => {})
      }
    }, { immediate: true })
    const mapEx = computed(() => mapExMod.value?.mapExchange(props.item) ?? null)
    const exchangeView = shallowRef(false)
    const bulkItem = computed(() => exchangeView.value && mapEx.value && mapExMod.value ? mapExMod.value.asExchangeItem(props.item, mapEx.value.tag) : props.item)
    // woke: the eldritch implicits' ranges arrive a moment after the session's first check.
    // Only the bar changes, not the query: results on screen don't go stale for it.
    let eldritchRefill = false
    watch(implicitTable, () => {
      if (!presets.value) return
      eldritchRefill = true
      for (const p of presets.value.presets) refillEldritchRows(p.stats, props.item, widget.value.searchStatRange)
      nextTick(() => { eldritchRefill = false })
    })
    watch(() => [props.item, doSearch.value], () => { if (!doSearch.value) exchangeView.value = false })
    watch(() => props.item, () => { exchangeView.value = false })
    // A search starts on doSearch's change, so a running one is stopped first.
    function searchExchange () {
      doSearch.value = false
      nextTick(() => {
        if (!mapEx.value) return
        exchangeView.value = true
        doSearch.value = true
      })
    }
    function leaveExchange () {
      doSearch.value = false
      nextTick(() => { doSearch.value = true })
    }

    // TradeListing.vue OR TradeBulk.vue
    const tradeService = ref<{ execSearch(bulk?: boolean): void } | null>(null)
    // woke: a search started before the trade listing was there to run it (see below).
    let searchWaiting = false
    // woke: Search bulk's click, for the search it starts (and one still waiting for the listing).
    let bulkClick = false
    let bulkWaiting = false
    // FiltersBlock.vue
    const filtersComponent = ref<ComponentPublicInstance>(null!)
    // FilterName.vue, which holds the tiles and chips
    const nameComponent = ref<ComponentPublicInstance>(null!)
    const rollPresets = ref<{ runBase: () => void } | null>(null)

    // woke: a throw while the rows are built (The Taming in PoE 2, PR 1716) used
    // to leave the window on the previous item's rows. Now the window shows the
    // item's error box instead (PriceCheckWindow's @build-error).
    const buildFailed = shallowRef(false)

    // woke: a rolled unique priced by name opens unidentified; a click on its
    // Unidentified chip (FilterName) swaps in an identified copy with its mods
    // and picker, another swaps back (price-insight/rolled-unique-swap.ts).
    // Only the click: other code sets the chip too (a premium chip's variant).
    const replaceItem = inject<((other: ParsedItem) => void) | null>('price-check-replace-item', null)
    let swapHold = false
    provide('price-check-unid-clicked', () => {
      const item = props.item
      const unid = itemFilters.value.unidentified
      if (!unid || !replaceItem || rolledSwap(item) !== (unid.disabled ? 'identify' : 'unidentify')) return
      const off = unid.disabled
      swapRolledUnique(item).then(other => {
        // Moved on, or clicked back before the mods loaded.
        if (!other || props.item !== item || itemFilters.value.unidentified?.disabled !== off) return
        swapHold = true
        replaceItem(other)
      }).catch(() => {})
    })
    watch(() => props.item, (item, prevItem) => {
      try {
        takeItem(item, prevItem)
        buildFailed.value = false
      } catch (e) {
        buildFailed.value = true
        // On the first item (overlay start, or right after an error box) there
        // are no rows from before: an empty stand-in, so the rest of setup and
        // the watchers that read the filters don't throw before the window swaps.
        if (presets.value == null) {
          const filters = {
            searchExact: {},
            trade: {
              offline: false,
              onlineInLeague: false,
              merchantOnly: widget.value.merchantOnly,
              listed: null,
              currency: null,
              league: leagues.selectedId.value ?? '',
              collapseListings: widget.value.collapseListings,
              collapseMerchant: false
            }
          } as ItemFilters
          presets.value = { active: 'filters.preset_exact', presets: [{ id: 'filters.preset_exact', filters, stats: [] }] }
        }
        const why = e instanceof Error ? e.message : String(e)
        uiTrace(`price check: rows failed: ${failureReason(e)}`)
        emit('build-error', why)
      }
    }, { immediate: true })

    function takeItem (item: ParsedItem, prevItem: ParsedItem | undefined) {
      // The fake-game test of the guard above (price-check-rows-error.spec.ts) sets this.
      if (localStorage.getItem('woke-test-break-rows') === '1') throw new Error('rows broken on purpose (test)')
      cancelSearchHover()
      // Read once: a build that throws below mustn't hold a later item's search.
      const held = swapHold
      swapHold = false
      searched.value = null
      const prevCurrency = (presets.value != null) ? itemFilters.value.trade.currency : null

      presets.value = createPresets(item, {
        league: leagues.selectedId.value!,
        merchantOnly: widget.value.merchantOnly,
        collapseListings: widget.value.collapseListings,
        activateStockFilter: widget.value.activateStockFilter,
        searchStatRange: widget.value.searchStatRange,
        useEn: AppConfig().useIntlSite,
        currency: (prevItem && !isWarmItem(prevItem) &&
          item.info.namespace === prevItem.info.namespace &&
          item.info.refName === prevItem.info.refName
        ) ? prevCurrency : (isPoe2Data() ? poe2DefaultCurrency(AppConfig()) : widget.value.defaultCurrency)
      })
      // woke: the right-click menu's Always tick / Never tick (price-insight/tick-prefs.ts).
      for (const p of presets.value.presets) {
        if (p.id !== 'filters.preset_bulk') applyTickPrefs(p.stats)
      }
      // woke: magic gear starts on its remembered base type or category (price-insight/magic-base.ts).
      applyMagicBase(item, presets.value.presets)

      if ((!props.advancedCheck && !widget.value.smartInitialSearch) ||
          (props.advancedCheck && !widget.value.lockedInitialSearch)) {
        doSearch.value = false
      } else if (item.category === ItemCategory.Map) {
        // woke: maps get checked by habit (danger, juice): no trade search
        // until you press Search (Guy, 2026-11-20).
        doSearch.value = false
      } else {
        doSearch.value = Boolean(
          (item.rarity === ItemRarity.Unique) ||
          (presets.value.active === 'filters.preset_bulk') ||
          (item.mapCompletionReward) ||
          (item.category === ItemCategory.HeistContract) ||
          (item.category === ItemCategory.HeistBlueprint) ||
          (item.category === ItemCategory.SanctumRelic) ||
          (item.category === ItemCategory.Charm) ||
          (item.category === ItemCategory.Idol) ||
          // A Viscera's price is its base and implicit roll, which the first search has.
          (item.category === ItemCategory.Viscera) ||
          (!CATEGORY_TO_TRADE_ID.has(item.category!) &&
            item.info.refName !== 'Mercenary Warrant') ||
          (item.isUnidentified) ||
          (item.isVeiled) ||
          // woke: priced by name from a click (Ctrl+Space's Enter, a menu's
          // Price check): a base has no mods to pick first, so that click searches.
          (props.live && item.rawText === 'VIRTUAL_ITEM')
        )
      }

      // woke: the other copy of a rolled unique, from its Unidentified chip:
      // you pick its mods first, so no search spent on the swap.
      if (held) doSearch.value = false

      tradeAPI.value = apiToSatisfySearch(props.item, itemStats.value, itemFilters.value)

      // woke: an exchange item poe.ninja prices exactly shows that price and
      // searches only on a click (ninja-first.ts, WOKEPOET-479).
      ninjaChaos.value = readNinjaChaos(item)
      waitingForPrices = false
      if (!doSearch.value) return
      const hold = { api: tradeAPI.value, enabled: widget.value.wokeNinjaFirst, live: props.live, fixed: fixedPriceItem(item) || isUnidUniqueJewel(item) || isUnidVariableUnique(item) || isPoe2UnidUnique(item) }
      if (holdBulkSearch({ ...hold, chaos: ninjaChaos.value })) {
        doSearch.value = false
      } else if (ninjaChaos.value == null && pricesPending() && holdBulkSearch({ ...hold, chaos: 1 })) {
        // poe.ninja hasn't loaded yet (app start, league change): wait for it
        // rather than spend a search it might make unneeded (watcher below).
        doSearch.value = false
        waitingForPrices = true
      }
    }

    // woke: prices arrived for an exchange item held while they loaded. Priced:
    // the verdict shows; not priced: the search it would have run starts now.
    watch(() => poeninja.updatedAt.value, (at) => {
      if (at == null || !waitingForPrices) return
      waitingForPrices = false
      if (doSearch.value || searched.value) return
      ninjaChaos.value = readNinjaChaos(props.item)
      if (ninjaChaos.value == null) doSearch.value = true
    })

    // woke: swappable mods (harvest-swap/). Made after the presets exist.
    const swap = provideSwap(computed(() => props.item), itemFilters, itemStats, computed(() => tradeAPI.value === 'trade'))
    const showFlipTab = computed(() => swap.candidates.value.length > 0)
    // woke: the Q tag on rows a catalyst raised.
    provideCatalystFilter(itemStats)
    // woke: pseudo split and the stat rows' right-click menu.
    provideStatActions(computed(() => props.item), itemStats,
      // The same range the item's other rows got (create-stat-filters.ts).
      () => props.item.rarity === ItemRarity.Normal ? 100 : widget.value.searchStatRange, swap, itemFilters)

    // woke: a keystone clicked in the side list: that conqueror's line alone,
    // any number, and the one search the click asked for.
    watch(conquestPick, pick => {
      if (!pick || toRaw(pick.item) !== toRaw(props.item)) return
      conquestPick.value = null
      if (!applyConquestPick(itemStats.value, pick.id)) return
      cancelSearchHover()
      doSearch.value = false
      nextTick(() => { doSearch.value = true })
    })

    watch(() => [props.item, doSearch.value], () => {
      // A new item or a cancelled search drops one still waiting for the listing.
      searchWaiting = false
      const bulk = bulkClick
      bulkClick = false
      if (doSearch.value === false) return

      tradeAPI.value = apiToSatisfySearch(props.item, itemStats.value, itemFilters.value)
      searched.value = {
        // woke: rawClone, as split rows hold reactive parts structuredClone throws on.
        filters: { ...rawClone(itemFilters.value), trade: itemFilters.value.trade },
        stats: rawClone(itemStats.value)
      }
      // woke: an exchange search leaves no listings behind to show once it's gone.
      if (exchangeView.value) searched.value = null

      // NOTE: child `trade-xxx` component renders/receives props on nextTick
      nextTick(() => {
        if (tradeService.value) {
          searchWaiting = false
          tradeService.value.execSearch(bulk)
        } else {
          searchWaiting = true
          bulkWaiting = bulk
        }
      })
    }, { deep: false, immediate: true })

    // woke: the window's body (and so the trade listing) can mount after the search
    // started: PoE mode holds it back until its code loads. The first check after
    // the overlay starts then searched into nothing and sat at "Matched: ..." for good.
    watch(tradeService, (service) => {
      if (!service) return
      if (!searchWaiting || !doSearch.value) return
      searchWaiting = false
      service.execSearch(bulkWaiting)
      bulkWaiting = false
    })

    watch(() => [props.item, doSearch.value, itemStats.value, itemFilters.value], (curr, prev) => {
      const cItem = curr[0]; const pItem = prev[0]
      const cIntaracted = curr[1]; const pIntaracted = prev[1]

      if (cItem === pItem && cIntaracted === true && pIntaracted === true) {
        // woke: an eldritch implicit's range arriving late (eldritch-refill.ts) isn't an edit.
        if (eldritchRefill) return
        // woke: the exchange search reads none of the item's filters, only the trade
        // options, which the watcher below re-searches (WOKEPOET-523).
        if (exchangeView.value) return
        // force user to press Search button on change
        doSearch.value = false
      }
    }, { deep: true })

    // woke: results on screen are stale whenever the query they came from differs
    // from the one the filters make now. The watcher above misses a change made in
    // the same tick as a search (a split while results load), which left old
    // results showing as current with no Search button.
    // Never throws: this runs on every filter change, and an error here (e.g. an
    // unknown category) would break starting a search, not just the stale check.
    const liveQuery = (): string | null => {
      try { return JSON.stringify(createTradeRequest(itemFilters.value, itemStats.value)) } catch { return null }
    }
    // Taken from the live rows when the search starts: the snapshot's copies lose
    // what the request reads off the rows themselves, so they never compare equal.
    const searchedQuery = shallowRef<string | null>(null)
    watch(() => searched.value, (snap) => { searchedQuery.value = snap && tradeAPI.value === 'trade' ? liveQuery() : null }, { flush: 'sync' })
    watch(() => searched.value && tradeAPI.value === 'trade' ? liveQuery() : null, (now) => {
      if (now != null && doSearch.value && searchedQuery.value != null && now !== searchedQuery.value) {
        doSearch.value = false
      }
    })
    // woke: tighter ranges filter the listings already loaded (no search spent);
    // anything the old search couldn't have returned keeps them dimmed for a new search.
    const localFilter = shallowRef<LocalFilter | null>(null)
    watch(searched, (snap) => {
      if (snap && !localFilter.value) loadLocalFilter().then(mod => { localFilter.value = mod }, () => {})
    })
    const resultsState = computed<ResultsState | null>(() => {
      if (!resultsStale.value || !searched.value) return null
      // Until it loads, the results need a search as before.
      if (!localFilter.value) return { kind: 'stale' }
      return localFilter.value.compareToSearched(searchedQuery.value, searched.value.stats, itemFilters.value, itemStats.value)
    })
    const narrowed = computed(() => resultsState.value?.kind === 'narrowed' ? resultsState.value : null)
    const resultsDimmed = computed(() => resultsStale.value && resultsState.value?.kind === 'stale')
    // The rows filtering here get a mark in the filters.
    const localRows = computed(() => narrowed.value?.checks.map(c => toRaw(c.row)) ?? [])
    // Search glows when only a new search can help: dimmed results, or a filtered list with nothing left to load.
    const searchGlow = ref(false)

    watch(() => [props.item, JSON.stringify(itemFilters.value.trade), presets.value.active], (curr, prev) => {
      const cItem = curr[0]; const pItem = prev[0]
      const cTrade = curr[1]; const pTrade = prev[1]

      if (cItem === pItem && cTrade !== pTrade) {
        // woke: another preset's own trade options aren't a change to search for.
        // The exchange's sellers answered the old ones, so that view closes.
        if (curr[2] !== prev[2]) {
          if (exchangeView.value) doSearch.value = false
          return
        }
        // woke: the online filter on the exchange view searches the exchange again.
        if (exchangeView.value) {
          searchExchange()
          return
        }
        nextTick(() => {
          doSearch.value = true
        })
      }
    }, { deep: false })

    const showPredictedPrice = computed(() => {
      if (props.warm || !widget.value.requestPricePrediction ||
          AppConfig().language !== 'en' ||
          !leagues.selected.value!.isPopular) return false

      if (presets.value.active === 'filters.preset_base_item') return false

      return props.item.rarity === ItemRarity.Rare &&
        props.item.category !== ItemCategory.Map &&
        props.item.category !== ItemCategory.CapturedBeast &&
        props.item.category !== ItemCategory.HeistContract &&
        props.item.category !== ItemCategory.HeistBlueprint &&
        props.item.category !== ItemCategory.Chart &&
        props.item.category !== ItemCategory.Invitation &&
        props.item.info.refName !== 'Expedition Logbook' &&
        !props.item.isUnidentified
    })

    const show = computed(() => {
      return !buildFailed.value && !(props.item.rarity === ItemRarity.Unique &&
        props.item.isUnidentified &&
        props.item.info.unique == null)
    })

    function handleSearchMouseenter (e: MouseEvent) {
      // woke: an exchange item poe.ninja prices searches only on a click (WOKEPOET-479).
      if (ninjaHolds.value) return
      const from = e.relatedTarget as HTMLElement
      if ((filtersComponent.value.$el as HTMLElement).contains(from) ||
          (nameComponent.value.$el as HTMLElement).contains(from)) {
        // Old results sit below this row now, so passing through on the way to them
        // mustn't spend a search: the mouse has to stop here for a moment.
        cancelSearchHover()
        searchHover = setTimeout(() => {
          doSearch.value = true
          if (document.activeElement instanceof HTMLElement) {
            document.activeElement.blur()
          }
        }, resultsStale.value ? SEARCH_HOVER_MS : 0)
      }
    }

    const { t } = useI18n()

    const wokeVerdictShown = computed(() => priceView.value === 'improved' && tradeAPI.value === 'trade' && searched.value != null)
    // woke: before an exchange search, poe.ninja's price is the verdict.
    // In Classic view too: it holds the search the same way.
    // An unidentified unique jewel too (WOKEPOET-481), and any unidentified
    // variable unique: their price is unidentified listings, on a click.
    const isFixed = computed(() => fixedPriceItem(props.item) || isUnidUniqueJewel(props.item) || isUnidVariableUnique(props.item) || isPoe2UnidUnique(props.item))
    // An item poe.ninja prices whose search waits for a click: exchange items, and fixed ones (cards, beasts, keys).
    const ninjaHolds = computed(() => ninjaChaos.value != null && widget.value.wokeNinjaFirst !== false &&
      (tradeAPI.value === 'bulk' || isFixed.value))
    const ninjaVerdictShown = computed(() => !doSearch.value && ninjaHolds.value && (isFixed.value
      // A fixed item's listings bring their own verdict.
      ? searched.value == null
      // A ticked stat makes the next search an item search, which the card doesn't offer.
      : apiToSatisfySearch(props.item, itemStats.value, itemFilters.value) === 'bulk'))

    const isPoe2 = isPoe2Data()
    // A PoE 2 waystone or tablet: Map mods' PoE 2 strip, never PoE 1's.
    const poe2MapItem = computed(() => isPoe2 && /^Item Class: (Waystones|Tablets?|Precursor Tablets?|Tower Augmentations?)\s*$/m.test(props.item.rawText))
    const poe2ExpeditionItem = computed(() => isPoe2 && /^(?:Expedition Logbook|(?:Medved|Vorana|Uhtred|Olroth|Aldur)'s Saga)$/.test(props.item.info.refName))
    return {
      noLiveSearch,
      searchAnyRarity,
      retired,
      isPoe2,
      poe2MapItem,
      poe2ExpeditionItem,
      proposeSearchName,
      poeMode,
      poeOn,
      poeKitFailed,
      swap,
      showFlipTab,
      verdictSlot,
      ninjaSlot,
      chartSlot,
      wokeVerdictShown,
      isGem: computed(() => props.item.category === ItemCategory.Gem),
      isViscera: computed(() => props.item.category === ItemCategory.Viscera),
      special: computed(() => specialPanel(props.item.info.refName, isPoe2)),
      isDivCard: computed(() => props.item.category === ItemCategory.DivinationCard),
      // Net worth's type, written out: its widget module stays out of startup.
      // Only once its window is placed: no listing is known before that.
      listedBarOn: computed(() => isWidgetTypeOn(AppConfig(), 'woke-net-worth') && AppConfig().widgets.some(w => w.wmType === 'woke-net-worth')),
      isNightmareMap: computed(() => props.item.info.refName === 'Nightmare Map' && isModuleOn(AppConfig(), 'boss-runs')),
      ninjaCardOpen,
      ninjaVerdictShown,
      showTrendCard: computed(() => !wokeVerdictShown.value && !ninjaVerdictShown.value && !showPredictedPrice.value),
      t,
      itemFilters,
      itemStats,
      rowStats,
      stripProps,
      searched,
      resultsStale,
      resultsState,
      resultsDimmed,
      narrowed,
      localRows,
      searchGlow,
      searchStatusSlot,
      doSearch,
      mapEx,
      exchangeView,
      bulkItem,
      searchExchange,
      leaveExchange,
      exchangeTitle: computed(() => mapEx.value?.title ?? ''),
      canSearchBulk: computed(() => apiToSatisfySearch(props.item, itemStats.value, itemFilters.value) === 'trade'),
      searchBulk () {
        bulkClick = true
        doSearch.value = true
      },
      tradeAPI,
      tradeService,
      filtersComponent,
      nameComponent,
      rollPresets,
      showPredictedPrice,
      show,
      handleSearchMouseenter,
      cancelSearchHover,
      showComplexityHint: computed(() => !widget.value.builtinBrowser && !doSearch.value && !searched.value &&
        props.item.info.refName === 'Mercenary Warrant'),
      presets: computed(() => presets.value.presets.map(preset =>
        ({ id: preset.id, active: (preset.id === presets.value.active) }))),
      selectPreset (id: string) {
        // woke: each preset has its own filters; the added mods go along.
        const added = itemFilters.value.addedMods
        const groups = itemFilters.value.addedGroups
        presets.value.active = id
        if (added) itemFilters.value.addedMods = added
        if (groups) itemFilters.value.addedGroups = groups
      },
      makeTradeLink () {
        return `https://${getTradeEndpoint()}${tradeSitePath('search', itemFilters.value.trade.league)}?q=${JSON.stringify(forActiveGame(createTradeRequest(itemFilters.value, itemStats.value)))}`
      },
      resetTradeResults () {
        doSearch.value = false
        searched.value = null
      },
      searchAfterPreset () {
        // stat edits reset doSearch first (watcher above), then search with the new ranges
        nextTick(() => { doSearch.value = true })
      }
    }
  }
})
</script>

<style lang="postcss" module>
/* Plain text: what a retired item is, no search controls under it. */
.retired {
  margin: 0 0 theme('spacing.2');
  padding: theme('spacing.2') theme('spacing.3');
  border-radius: theme('borderRadius.DEFAULT');
  background: theme('colors.gray.900');
  color: var(--w-dim);
  font-size: var(--w-fs-sm);
  text-wrap-style: pretty;
}
.retiredHead { display: block; color: var(--w-fg); font-weight: 600; }
.complexityHint {
  display: flex;
  align-items: baseline;
  gap: theme('spacing.2');
  margin-top: theme('spacing.4');
  padding: theme('spacing.2') theme('spacing.4') theme('spacing.2') theme('spacing.3');
  border-radius: theme('borderRadius.DEFAULT');
  background: theme('colors.gray.900');
  text-wrap-style: pretty;

  & > i {
    color: theme('colors.gray.600');
  }
}
</style>
