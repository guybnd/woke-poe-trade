<template>
  <!-- The search row sits right under the tabs, as on Map, Movers and Watchlist
       (pick mkt-search A); the table keys cover it, the side list and the rows. -->
  <div v-table-keys :class="$style.wrap">
    <div :class="$style.tools">
      <WSearchField v-model="query" :things="category ? category.label : 'prices'" class="grow" />
      <WSegmented v-model="range" role="group" aria-label="Time range for the price line and change" :options="rangeOptions" data-time-window />
      <WCorruptedFilter v-if="category?.type === 'SkillGem'" v-model="corrupted" />
      <WChip clickable :active="config.priceSkipThin" :title="skipThinTitle()"
        @click="config.priceSkipThin = !config.priceSkipThin">Skip low confidence</WChip>
    </div>
    <!-- Hits for the typed word in the other categories: a click goes there, the word kept. -->
    <div v-if="also.length" :class="$style.hits" data-also-in>
      <span class="w-faint">Also in</span>
      <WChip v-for="a in also" :key="a.category.type" clickable :data-also-in-type="a.category.type"
        :title="`${a.count} ${a.count === 1 ? 'hit' : 'hits'} for &quot;${query.trim()}&quot; in ${a.category.label}, before filters`" @click="jump(a.category.type)">
        <WIcon :src="categoryIcon(a.category)" />{{ a.category.label }} <b class="w-num">{{ a.count }}</b>
      </WChip>
    </div>

    <div :class="$style.split">
      <nav :class="[$style.side, 'w-scroll']" aria-label="Categories">
        <template v-for="g in groups" :key="g.label">
          <div class="w-group-label" :class="$style.sec">{{ g.label }}</div>
          <button v-for="c in g.categories" :key="c.type" type="button" :class="[$style.cat, { [$style.on]: c.type === category?.type }]"
            :aria-current="c.type === category?.type ? 'true' : undefined" @click="pick(c.type)">
            <WIcon :src="categoryIcon(c)" size="md" /><span :class="$style.catName">{{ c.label }}</span><span :class="$style.n">{{ c.count }}</span>
          </button>
        </template>
        <WSkeleton v-if="!groups.length && waiting" :rows="10" />
      </nav>

      <div :class="$style.main">
        <div :class="[$style.rows, 'w-scroll']">
          <WSkeleton v-if="!category && waiting" :rows="12" />
          <WEmpty v-else-if="!category && leagueId" :art="{ currency: 'divine' }" data-market-state="no-prices">
            No poe.ninja prices yet
            <template #actions><button type="button" class="w-btn" @click="poeninja.queuePricesFetch()"><i class="fas fa-redo" /> Try again</button></template>
          </WEmpty>
          <WEmpty v-else-if="!category" :art="{ currency: 'divine' }" data-market-state="no-league">
            No league picked
            <template #actions><button type="button" class="w-btn" @click="openSettingsPage(wm, 'Game & league')"><i class="fas fa-cog" /> Pick a league</button></template>
          </WEmpty>
          <template v-else>
            <div class="w-row w-row--head" :class="$style.grid">
              <WSortHead label="Name" :active="config.priceSort === 'name'" :desc="config.priceDesc" @sort="sortBy('name')" />
              <WSortHead label="Value" :active="config.priceSort === 'value'" :desc="config.priceDesc" align="right" :class="$style.right" @sort="sortBy('value')" />
              <WSortHead :label="rangeLong" :active="config.priceSort === 'change'" :desc="config.priceDesc" align="right" :class="$style.right" :title="rangeTitle" data-tip-acts="click:Sort" @sort="sortBy('change')" />
            </div>
            <WNoMatch v-if="!shown.length && query.trim()" :query="query" @clear="query = ''" />
            <WEmpty v-else-if="!shown.length" icon="fas fa-search">No {{ category.label.toLowerCase() }} here.</WEmpty>
            <div v-for="r in shown" :key="r.key" v-item-tip="tipOf(r)" class="w-row" :class="$style.grid" @contextmenu="rowMenu($event, r)" @keydown.enter.self="rowMenuAt($event, r)">
              <span class="w-trunc inline-flex items-center gap-2" :class="rarityClass(r.type)">
                <WIcon :src="rowIcon(r)" size="md" />
                <!-- A long variant (a Viscera's effect), or a PoE 2 unique's base, gets its own line under the name. -->
                <span v-if="twoLine(r)" :class="$style.twoLine">
                  <span class="w-trunc">{{ r.name }}</span><span class="w-trunc w-dim" :class="$style.sub" :title="r.variant">{{ r.variant }}</span>
                </span>
                <span v-else class="w-trunc">{{ r.name }}<span v-if="r.variant" class="w-dim ml-1">{{ r.variant }}</span></span>
              </span>
              <span v-if="r.noPrice" :class="$style.value"><WPrice :chaos="null" :none="NO_PRICE_TITLE" /></span>
              <span v-else-if="r.est" :class="[$style.value, $style.est]" :title="EST_TITLE">
                <WPrice :chaos="r.chaos" :divine="divine" :exalt="exaltFor(r)" :unit="mainUnit(r)" bulk />
              </span>
              <span v-else :class="$style.value">
                <WPrice :chaos="r.chaos" :divine="divine" :exalt="exaltFor(r)" :unit="mainUnit(r)" bulk :thin="thinTip(r)" />
                <WPrice v-if="subUnit(r)" :chaos="r.chaos" :divine="divine" :exalt="exaltFor(r)" :unit="subUnit(r)!" class="w-faint" :class="$style.sub" />
              </span>
              <span :class="$style.trend">
                <span v-if="r.est" class="w-faint text-xs" :title="EST_TITLE">est.</span>
                <!-- No price: the dash under Value says it; nothing repeated here. -->
                <span v-else-if="r.noPrice" data-no-price-row />
                <template v-else-if="r.change != null">
                  <WSpark v-if="r.trend.length >= 2" :values="r.trend" :width="Math.max(10, Math.round(64 * rangePart(range, r.short)))" :times="r.times" :marks="patchMarks" />
                  <span v-if="r.short" class="w-faint text-xs" :title="`Over ${daysText(r.short)}: there is no older price of it for this time`" data-price-short>{{ r.short }}d</span>
                  <WDelta :value="r.change / 100" :class="$style.delta" />
                </template>
                <span v-else-if="savedLoading" class="w-faint text-xs">…</span>
                <span v-else class="w-faint text-xs" :title="noDataTitle">Not enough data</span>
              </span>
            </div>
            <div v-if="filtered.length > ROW_LIMIT" class="w-faint text-xs" :class="$style.note">
              First {{ ROW_LIMIT }} of {{ filtered.length }}. Filter to find the rest.
            </div>
          </template>
        </div>
      </div>
    </div>

    <!-- One footer row (pick mkt-foot A): the table's keys left; the count,
         the unpriced counts, the divine's rate and the prices' age right. -->
    <div v-if="category" :class="$style.foot" data-prices-foot>
      <WTableKeys v-if="shown.length" time :class="$style.keys" />
      <span class="flex-1" />
      <span class="w-chip" data-price-count :title="`${filtered.length} of ${rows.length} ${rows.length === 1 ? 'item' : 'items'} shown`">
        <span class="w-num">{{ filtered.length }}</span>/<span class="w-num">{{ rows.length }}</span></span>
      <span v-if="unpriced.est" class="w-chip" :title="EST_TITLE"><span class="w-num">{{ unpriced.est }}</span> est.</span>
      <!-- Rows with no price: their count beside the shared no-price dash (WPrice null). -->
      <span v-if="unpriced.none" class="w-chip" :title="NO_PRICE_TITLE" data-unpriced-count><span class="w-num">{{ unpriced.none }}</span> × <WPrice :chaos="null" :none="NO_PRICE_TITLE" /></span>
      <span v-if="divine" class="w-chip" data-divine-rate :title="`A Divine Orb is worth ${exalt ? `${Math.round(divine / exalt)} Exalted Orbs` : `${Math.round(divine)} Chaos Orbs`} on poe.ninja`">
        1 <WIcon currency="divine" /> = <span class="w-num">{{ exalt ? Math.round(divine / exalt) : Math.round(divine) }}</span><WIcon :currency="exalt ? 'exalted' : 'chaos'" /></span>
      <WAgeDot :at="loadedAt" :loading="!chunks && poeninja.isLoading.value" :fresh-min="40" :stale-min="180" source="poe.ninja" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, inject, onScopeDispose, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { useLeagues } from '@/web/background/Leagues'
import { ITEMS_ITERATOR, isPoe2Data } from '@/assets/data'
import { usePoeninja } from '@/web/background/Prices'
import { ninjaArt } from './ninja-icons'
import { WChip, WDelta, WEmpty, WIcon, WPrice, WSegmented, WSkeleton, WSpark, itemArt, ninjaIcon, openMenu, vItemTip, formatSigned } from '../ui'
import WAgeDot from '../ui/WAgeDot.vue'
import type { ItemTipRef } from '../ui/tooltip/item-tip'
import { openSettingsPage } from '../dock/dock'
import { alsoIn, rowTipNote } from './prices-extras'
import type { MenuEntry } from '../ui/layer'
import WCorruptedFilter from '../ui/WCorruptedFilter.vue'
import WSortHead from '../ui/WSortHead.vue'
import WSearchField from '../ui/WSearchField.vue'
import WNoMatch from '../ui/WNoMatch.vue'
import WTableKeys from '../ui/WTableKeys.vue'
import { vTableKeys } from '../ui/table-keys'
import { rarityClass } from '../search/search'
import { lastWokePrices, onWokePricesLoaded, wokeStandInLeague, wokeStandIns } from './hook'
import { feedDays } from './parse'
import type { DenseChunk } from './parse'
import { ICON_ITEMS, categoryGroups, extraRows, filterRows, parseCategory, sortRows } from './browser'
import type { ExtraRow, UniqueItem } from './poe2/catalogue'
import type { Category, MarketLayout, MarketRow, MarketSort } from './browser'
import { marketState } from './widget'
import type { MarketTrackerWidget } from './widget'
import { isCorrupted, namespaceForType } from './types'
import { thinMark, thinTip, skipThinTitle } from '../shared/thin-market'
import type { CorruptedFilter } from './types'
import { PRICE_RANGES, rangeInfo, rangePart, rowRange, rowRangeTimes } from './ranges'
import { daysText } from './past'
import { usePatchMarks } from '../shared/use-patch-marks'
import { itemChaos } from '../shared/price-row'
import type { PriceRange } from './ranges'
import { savedPriceSeries } from './db'
import { priceUnit } from '../ui/small-unit'
import { worthADivine } from '../ui/format'
import { useCollectorState } from './collector'

// The Market window's Prices tab: poe.ninja's categories, like its economy pages.
const props = defineProps<{ config: MarketTrackerWidget, open: boolean }>()
const wm = inject<WidgetManager>('wm')!

// Only while the window is open: nothing is read or parsed while it's closed.
// Hiding with the overlay keeps what it has, so reopening costs nothing.
const isOpen = computed(() => props.open)

const leagues = useLeagues()
const leagueId = computed(() => leagues.selectedId.value)
const poeninja = usePoeninja()

// The prices APT holds; not a copy.
const chunks = shallowRef<DenseChunk[] | null>(null)
// Skeleton only while a download runs; a failed or skipped one shows the note.
const waiting = computed(() => !chunks.value && !!leagueId.value && poeninja.isLoading.value)

// When poe.ninja's prices were loaded, for the footer's age dot.
const loadedAt = shallowRef<number | null>(null)
function take (league: string, list: DenseChunk[], at: number) {
  if (league !== leagueId.value) return
  chunks.value = list
  loadedAt.value = at
}
let stop: (() => void) | null = null
watch([isOpen, leagueId], ([open]) => {
  stop?.()
  stop = null
  chunks.value = null
  loadedAt.value = null
  if (!open) return
  stop = onWokePricesLoaded(take)
  const last = lastWokePrices()
  if (last) take(last.leagueId, last.chunks, last.at)
}, { immediate: true })
onScopeDispose(() => { stop?.() })
// Each time it comes on screen: APT skips this while its prices are fresh.
watch(() => isOpen.value && wm.active.value, (shown) => {
  if (shown) poeninja.queuePricesFetch()
}, { immediate: true })

// PoE 2's own side list (poe2/market.ts), loaded only in PoE 2.
const layout = shallowRef<MarketLayout | null>(null)
if (isPoe2Data()) import('./poe2/market').then(m => { layout.value ??= m.POE2_MARKET }).catch(() => {})
// PoE 2: every item of each category, poe.ninja's or not (poe2/catalogue.ts):
// a day-one estimate where there is one, else "no price". Immediate: the tab
// can open with prices already loaded (another tab, What's new's Show me).
const extras = shallowRef<Map<string, ExtraRow[]> | undefined>(undefined)
let extrasSeq = 0
watch(chunks, async (list) => {
  const mine = ++extrasSeq
  if (!list || !isPoe2Data()) { extras.value = undefined; return }
  try {
    const [{ marketExtras }, { loadExchangeGroups, BUNDLED_EXCHANGE_GROUPS }, { poe2MarketLayout }] = await Promise.all([
      import('./poe2/catalogue'), import('@/web/background/poe2/exchange-groups'), import('./poe2/market')
    ])
    const live = await loadExchangeGroups()
    const groups = live ?? BUNDLED_EXCHANGE_GROUPS
    const standIns = wokeStandInLeague() === leagueId.value ? wokeStandIns() : []
    const uniques = ITEMS_ITERATOR('"namespace":"UNIQUE"') as Iterable<UniqueItem>
    if (mine !== extrasSeq) return
    // A newer groups file's names for the categories it brings.
    if (live) layout.value = poe2MarketLayout(live)
    extras.value = marketExtras(list, standIns, groups, uniques)
  } catch (err) {
    console.error('[woke/market]', err)
  }
}, { immediate: true })
const groups = computed(() => chunks.value && (layout.value || !isPoe2Data()) ? categoryGroups(chunks.value, layout.value ?? undefined, extras.value) : [])
const category = computed(() => {
  const all = groups.value.flatMap(g => g.categories)
  return all.find(c => c.type === marketState(props.config).priceCategory) ?? all[0] ?? null
})
const leagueDays = computed(() => chunks.value ? feedDays(chunks.value) : 7)
const parsed = computed<MarketRow[]>(() => {
  const c = category.value
  if (!c) return []
  const rows = parseCategory(c.type, c.chunk, leagueDays.value)
  return c.extra?.length ? [...rows, ...extraRows(c.type, c.extra)] : rows
})
const unpriced = computed(() => {
  let est = 0
  let none = 0
  for (const r of parsed.value) {
    if (r.est) est++
    else if (r.noPrice) none++
  }
  return { est, none }
})
const EST_TITLE = "poe.ninja has no price for this yet: what it was worth over the last league's first days."
const NO_PRICE_TITLE = 'poe.ninja has no price for this yet.'

// The time range of the line and % change. Under 3 days it reads the prices
// this app saved (main/src/woke/market-series.ts); poe.ninja has daily ones only.
const range = computed({
  get: (): PriceRange => rangeInfo(props.config.priceRange).id,
  set: (v: string) => { props.config.priceRange = rangeInfo(v).id }
})
// PoE 2: poe.ninja has no days of prices there we can use, so the app writes down one a day.
const rangeOptions = PRICE_RANGES.map(r => ({
  value: r.id,
  label: r.label,
  title: `${r.long}: ${r.local || isPoe2Data() ? 'from the prices this app saved' : "from poe.ninja's daily prices"}`
}))
const rangeLong = computed(() => rangeInfo(range.value).long)
const rangeTitle = computed(() => rangeInfo(range.value).local
  ? `Price line and change over the ${rangeLong.value.toLowerCase()}, from the prices this app saves about every 30 minutes.`
  : isPoe2Data()
    ? `Price line and change over the ${rangeLong.value.toLowerCase()}, from the price this app saves each day you play.`
    : `poe.ninja's price line and change over the ${rangeLong.value.toLowerCase()}.`)
const noDataTitle = computed(() => rangeInfo(range.value).local
  ? "No saved price from the start of this range: the app wasn't running then, or the item is new."
  : isPoe2Data()
    ? 'This app has a price of it for today only. It saves one each day you play.'
    : 'poe.ninja has too few prices for this item.')

const collector = useCollectorState()
const saved = shallowRef<Record<string, Array<number | null>> | null>(null)
// The snapshot time of each slot of `saved`'s lines.
let savedTimes: number[] = []
const savedLoading = shallowRef(false)
let savedSeq = 0
let savedFor = ''
watch([isOpen, leagueId, () => category.value?.type, range, collector.revision], async ([open, league, type, r]) => {
  const mine = ++savedSeq
  const info = rangeInfo(r)
  // 7d is poe.ninja's own line; the others try saved prices first.
  if (!open || !league || !type || !info.local) {
    savedFor = ''
    saved.value = null
    savedLoading.value = false
    return
  }
  // A new save keeps the old line on screen while it's read; a new
  // category or range must not show the last one's line.
  const key = `${league}\u0000${type}\u0000${info.id}`
  if (key !== savedFor || !saved.value) {
    savedFor = key
    saved.value = null
    savedLoading.value = true
  }
  try {
    const got = await savedPriceSeries(league, type, info.ms)
    if (mine === savedSeq) { savedTimes = got.times; saved.value = got.rows }
  } catch {
    if (mine === savedSeq) saved.value = null
  } finally {
    if (mine === savedSeq) savedLoading.value = false
  }
}, { immediate: true })

const rows = computed<MarketRow[]>(() => {
  const r = range.value
  // When each line's values were, for the patch marks (ranges.ts rowRangeTimes).
  const now = Date.now()
  const own = saved.value
  const withTimes = (row: MarketRow) => ({ ...row, times: rowRangeTimes(row, r, own ? { times: savedTimes, rows: own } : null, now) })
  if (r === '7d') return parsed.value.map(withTimes)
  // While saved prices load, show "…" rather than poe.ninja's numbers first.
  if (savedLoading.value && rangeInfo(r).local) return parsed.value.map(row => ({ ...row, trend: [], change: null, short: undefined }))
  return parsed.value.map(row => withTimes({ ...row, ...rowRange(row, r, own) }))
})
// Game patches over the last 8 days; each line keeps those inside its own times.
const patchMarks = usePatchMarks(() => {
  const now = rows.value.length >= 0 ? Date.now() : 0
  return [now - 8 * 24 * 3600e3, now]
})
const divine = computed(() => chunks.value ? poeninja.xchgRate.value || null : null)
// PoE 2: prices in Exalted Orbs (its everyday unit), an Exalted Orb's in chaos.
const exalt = computed(() => chunks.value && isPoe2Data()
  ? itemChaos(poeninja, 'Exalted Orb') || null
  : null)
// The Exalted Orb's own row reads as what a divine buys ("1 div / 250").
function exaltFor (r: MarketRow): number | null {
  return r.name === 'Exalted Orb' ? null : exalt.value
}

const query = shallowRef('')
// The player's unit (small-unit.ts), the same in every window.
const unit = computed(() => priceUnit.value === 'div' ? 'div' : 'chaos')
const corrupted = computed({
  get: () => props.config.priceCorrupted ?? 'any',
  set: (v: CorruptedFilter) => { props.config.priceCorrupted = v }
})

const ROW_LIMIT = 200
// Gem levels and links fit beside the name; longer text goes under it.
const LONG_VARIANT = 24
// PoE 2 uniques name their base (plain or Runemastered): always under the
// name, so every row of a unique category looks the same and none is cut.
function twoLine (r: MarketRow) {
  return r.variant.length > LONG_VARIANT || (!!r.variant && r.type.startsWith('Unique') && isPoe2Data())
}
// Sorted once per category or sort; typing only filters.
const sorted = computed(() => sortRows(rows.value, props.config.priceSort ?? 'value', props.config.priceDesc ?? true))
const filtered = computed(() => {
  let list = filterRows(sorted.value, query.value)
  if (props.config.priceSkipThin) list = list.filter(r => !r.est && !r.noPrice && !thinMark(r))
  if (category.value?.type === 'SkillGem' && corrupted.value !== 'any') {
    const want = corrupted.value === 'only'
    list = list.filter(r => isCorrupted(r) === want)
  }
  return list
})
const shown = computed(() => filtered.value.slice(0, ROW_LIMIT))

function pick (type: string) {
  marketState(props.config, true).priceCategory = type
  query.value = ''
}
// "Also in": the typed word's hits in the other categories (pick mkt-search A).
const also = computed(() => alsoIn(groups.value, query.value, category.value?.type))
// A chip's category, with the word kept.
function jump (type: string) {
  marketState(props.config, true).priceCategory = type
}

// The row's item tip, with poe.ninja's numbers for it under the text (pick
// mkt-menu A: they were greyed rows of the right-click menu). One per row and range.
const tipCache = new WeakMap<MarketRow, ItemTipRef>()
function tipOf (r: MarketRow): ItemTipRef {
  let ref = tipCache.get(r)
  if (!ref) {
    const info = rangeInfo(range.value)
    ref = { name: r.name, type: r.type, variant: r.variant, note: rowTipNote(r, info, pct, NO_PRICE_TITLE) }
    tipCache.set(r, ref)
  }
  return ref
}
function sortBy (sort: MarketSort) {
  if (props.config.priceSort === sort) props.config.priceDesc = !props.config.priceDesc
  else {
    props.config.priceSort = sort
    props.config.priceDesc = sort !== 'name'
  }
}

// The main value in the chosen unit; the other one under it once it's worth a divine.
// Under 1c it is 'auto', so WPrice's bulk shows "1 div / N" as poe.ninja does.
function mainUnit (r: MarketRow): 'chaos' | 'div' | 'auto' {
  if (r.chaos < (exaltFor(r) || 1) && divine.value) return 'auto'
  // Divines from one up, whatever the pick; the small unit stays beside it,
  // faint (subUnit).
  if (!divine.value || r.name === 'Divine Orb') return 'chaos'
  return unit.value === 'div' || worthADivine(r.chaos, divine.value) ? 'div' : 'chaos'
}
function subUnit (r: MarketRow): 'chaos' | 'div' | null {
  if (!divine.value || r.name === 'Divine Orb' || r.chaos < divine.value) return null
  return mainUnit(r) === 'div' ? 'chaos' : 'div'
}

// Game art, or poe.ninja's for items the game data lacks (Viscera).
function rowIcon (r: MarketRow): string | undefined {
  return ninjaIcon(r.type, r.name) ?? ninjaArt(r.type, r.name)
}

// poe.ninja's art for the category: its chosen item, or its first with art.
// The chosen item may live in another namespace (Forbidden Flame is a unique).
function categoryIcon (c: Category): string | undefined {
  const chosen = (layout.value?.icons ?? ICON_ITEMS)[c.type]
  if (chosen) {
    const src = ninjaIcon(c.type, chosen) ?? ninjaArt(c.type, chosen) ?? itemArt({ name: chosen })
    if (src) return src
  }
  for (const name of c.sample) {
    const src = ninjaIcon(c.type, name) ?? ninjaArt(c.type, name)
    if (src) return src
  }
  return undefined
}

const pct = (v: number) => formatSigned(v, x => `${x >= 10 ? Math.round(x) : x.toFixed(1)}%`)

// Right-click: the item strip (watch, trade, wiki…) from v-item-tip, then
// what poe.ninja says about the row.
// Enter on a row picked with the arrow keys: its right-click menu, under it.
function rowMenuAt (e: KeyboardEvent, r: MarketRow) {
  const box = (e.currentTarget as HTMLElement).getBoundingClientRect()
  e.preventDefault()
  rowMenu({ x: box.left + 24, y: box.bottom, from: e.currentTarget as Element }, r)
}
// poe.ninja's numbers for the row (1 day, 7 days, the range, the days priced)
// are in its item tip (tipOf); the menu keeps only actions.
function rowMenu (e: MouseEvent | { x: number, y: number, from: Element }, r: MarketRow) {
  const page = poeninja.findPriceByQuery({ ns: namespaceForType(r.type), name: r.name, variant: r.variant || undefined })?.url
  const items: MenuEntry[] = [
    { label: 'Open on poe.ninja', icon: 'fas fa-external-link-alt', disabled: !page, action: () => { if (page) window.open(page) } }
  ]
  openMenu(e, items)
}
</script>

<style module>
.wrap { display: flex; flex-direction: column; min-height: 0; height: 100%; }
.split { display: flex; flex: 1; min-height: 0; border-top: 1px solid var(--w-line); }
.hits { display: flex; flex-wrap: wrap; align-items: center; gap: var(--w-s1) var(--w-s2); padding: 0 8px 8px; font-size: var(--w-fs-xs); }
.foot {
  flex: none; display: flex; align-items: center; gap: var(--w-s2); min-width: 0;
  padding: var(--w-s1) var(--w-pad) var(--w-s1) 0; border-top: 1px solid var(--w-line-soft);
}
/* The keys give way first when the window is narrow. */
.keys { flex: 0 1 auto; min-width: 0; }
.side {
  /* As wide as the longest name, so none is cut off, but never more than a
     third of a narrow window: the price table needs the room more. */
  width: max-content; min-width: 11rem; max-width: min(18rem, 35%); flex: none;
  overflow-y: auto; scrollbar-gutter: stable; padding: var(--w-s1);
  display: flex; flex-direction: column; gap: 1px; border-right: 1px solid var(--w-line);
}
.sec { padding: var(--w-s2) var(--w-s2) 2px; white-space: nowrap; }
.cat {
  display: flex; align-items: center; gap: var(--w-s2); width: 100%; min-height: var(--w-row-h);
  padding: 0 var(--w-s2); border-radius: var(--w-r-sm); text-align: left; color: var(--w-dim);
}
.cat:hover { background: var(--w-accent-soft); color: var(--w-fg); }
.cat:focus-visible { outline: 1px solid var(--w-accent); }
.on { background: var(--w-accent-soft); box-shadow: inset 2px 0 0 var(--w-accent); color: var(--w-fg); }
/* Wraps a long category (Forgemarks & Bloodmarks) instead of cutting it. */
.catName { min-width: 0; line-height: 1.15; padding-block: 2px; overflow-wrap: anywhere; }
.n { margin-left: auto; min-width: 4ch; text-align: right; font-family: var(--w-num); font-size: var(--w-fs-xs); color: var(--w-faint); }
.main { flex: 1; min-width: 0; display: flex; flex-direction: column; min-height: 0; }
/* The same spot and spacing as the window's toolbar on the other tabs (WPanel .toolbar). */
.tools { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; padding: 8px; }
.rows { flex: 1; min-height: 0; overflow-y: auto; }
.grid { grid-template-columns: minmax(0, 1fr) 6.5rem 8.5rem; }
.right { justify-content: flex-end; }
.value { display: flex; flex-direction: column; align-items: flex-end; line-height: 1.15; }
/* A day-one estimate: greyed, so it never reads as poe.ninja's price. */
.est { opacity: 0.55; font-style: italic; }
.sub { font-size: var(--w-fs-xs); }
.twoLine { display: flex; flex-direction: column; min-width: 0; line-height: 1.2; }
.trend { display: flex; align-items: center; justify-content: flex-end; gap: var(--w-s2); }
.delta { min-width: 3.2rem; text-align: right; }
.note { padding: var(--w-s1) var(--w-pad); }
</style>
