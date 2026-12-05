<template>
  <!-- woke: the instant price check for an exchange item poe.ninja prices: a small card by
       the item instead of the window (WOKEPOET-480). Space opens the window and searches. -->
  <div ref="el" :class="[$style.anchor, { [$style.flipped]: flipped, [$style.reach]: reach }]" :style="anchorStyle" data-testid="instant-ninja-card" data-w-window-sized>
    <!-- The card by the mouse with its graph box under it, the related lists beside
         them (Guy's pick L2, 2026-11-25); left of the mouse, the lists go on the far side. -->
    <div :class="$style.main" data-main>
    <!-- The game's own tooltip look (Guy's pick I2, 2026-11-25): its header art and
         separators, the exchange rates, then what your stack is worth. -->
    <div :class="[$style.card, $style[frame]]" data-card data-goto-spot="ninja-card">
      <header :class="[$style.head, { [$style.art]: headArt }]" :style="headArt">
        <span v-item-tip="{ name: item.info.refName }" :class="$style.name"><TierArt v-if="item.info.icon" :src="item.info.icon" :name="item.info.refName" alt="" :img-class="$style.headIcon" :class="$style.headArt" /><span :class="$style.nameText">{{ item.info.refName }}</span></span>
      </header>
      <!-- A corpse: the spectre it raises (tips/corpses.json, the PoE wiki's table). -->
      <section v-if="corpse" :class="$style.block" data-testid="instant-ninja-corpse">
        <div :class="$style.line">Raise Spectre corpse · <span :class="$style.fg">{{ corpse.c }}</span></div>
        <div v-for="a in corpse.a" :key="a" :class="$style.ability">{{ a }}</div>
        <div v-if="corpse.m" :class="$style.line">Mirage areas only</div>
      </section>
      <!-- The item against a chaos and a divine, as the game's Currency Exchange shows it. -->
      <section :class="[$style.block, $style.rates]">
        <div v-for="(r, i) in rates" :key="i" :class="$style.rate" :data-testid="i === 0 ? 'instant-ninja-price' : 'instant-ninja-rate'">
          <span :class="$style.side"><span>{{ r.left.n }}</span><TierArt v-if="sideIcon(r.left.of)" :src="sideIcon(r.left.of)" :name="sideName(r.left.of)" :alt="sideName(r.left.of)" :img-class="$style.coin" /></span>
          <span :class="$style.arr">⇄</span>
          <span :class="[$style.side, $style.them]"><span>{{ r.right.n }}</span><TierArt v-if="sideIcon(r.right.of)" :src="sideIcon(r.right.of)" :name="sideName(r.right.of)" :alt="sideName(r.right.of)" :img-class="$style.coin" /></span>
        </div>
        <div v-if="!rates.length" :class="[$style.rate, { [$style.none]: !info }]" data-testid="instant-ninja-price">{{ info ? '—' : 'No poe.ninja price yet' }}</div>
        <div v-if="stack" :class="$style.line" data-testid="instant-ninja-stack">Your {{ have }} = <span :class="$style.fg"><w-price-text :text="stack" /></span></div>
        <!-- How sure poe.ninja's price is: Net worth's fake-price checks (ninja-trust.ts, WOKEPOET-534). -->
        <div v-if="doubtLine" :class="$style.doubt" data-testid="instant-ninja-doubt" :data-doubt="doubt?.kind"><w-price-text :text="doubtLine" /></div>
      </section>
      <!-- A clean gem: what a Vaal Orb's good results sell for, from poe.ninja's corrupted
           rows (Guy's pick A, WOKEPOET-916). PoE 1 only (gem-versions/targets.ts). -->
      <section v-if="targets.length" :class="$style.block" data-testid="instant-ninja-gem-targets" data-goto-spot="gem-targets">
        <div :class="$style.targets">
          <span v-for="t in targets" :key="t.id" :class="$style.target" :title="targetTitle(t)" data-testid="instant-ninja-gem-target" :data-target="t.id">{{ t.label }} <b><w-price :chaos="t.chaos" :divine="xchgRate" /></b></span>
        </div>
      </section>
      <!-- A clean skill gem: which Soul Core pays on it, the cores and best rolls on
           hover (Guy's picks C + H3, WOKEPOET-939). PoE 1 only: PoE 2 has no imbuing. -->
      <section v-if="imbueOk" :class="[$style.block, $style.imbue]" data-goto-spot="imbue"><ImbueChip :item="item" :league="imbueLeague" /></section>
      <!-- PoE 2: what it trades at in each pair of the in-game Currency Exchange, and a
           flip when the pairs disagree enough (poe.ninja's detail page, exchange-read.ts). -->
      <section v-if="exchange" :class="$style.block" data-testid="instant-ninja-exchange">
        <div :class="$style.label">Exchange</div>
        <div v-for="p in exchange.pairs" :key="p.id" :class="$style.pair" data-testid="instant-ninja-pair"><TierArt :src="pairIcon(p.id)" :name="PAIR_ITEM[p.id]" :alt="PAIR_ITEM[p.id]" :img-class="$style.coin" /><span>{{ p.text }}</span><span v-if="p.thin" :class="$style.thin">thin</span></div>
        <div v-if="exchange.flip" :class="$style.flip" data-testid="instant-ninja-flip">{{ exchange.flip }}</div>
      </section>
      <!-- The item's own verdict, where it has one (Stacked Deck: open or sell). -->
      <section v-if="$slots.verdict" :class="$style.block"><slot name="verdict" /></section>
      <!-- A divination card: what its full set gives and is worth, then where it drops. -->
      <section v-if="isCard" :class="$style.block"><CardSetLine :name="item.info.refName" :chaos="info?.chaos ?? null" @check="$emit('check', $event)" /></section>
      <section v-if="isCard" :class="$style.block"><CardDrops :name="item.info.refName" compact /></section>
      <!-- Live offers only add something when poe.ninja's price is in doubt (Guy, 2026-11-25:
           "not sure price check actually even matters"). Space and the hotkey again always work.
           A beast always shows it: its Blood Altar list beside the card read as the whole check,
           and beasts poe.ninja doesn't price open the trade window, so the way there is shown. -->
      <button v-if="doubt || !info || isBeast" type="button" :class="$style.pc" data-testid="instant-ninja-live" :title="liveTitle" @click="$emit('live')">
        Price check<w-kbd keys="Space" :class="$style.kbd" /><span :class="$style.slash">/</span><svg :class="$style.lmb" viewBox="0 0 12 16" width="11" height="15" aria-label="left click"><rect x="0.75" y="0.75" width="10.5" height="14.5" rx="5.25" fill="none" stroke="currentColor" stroke-width="1.3" /><path d="M6 0.75 V6.5 H0.75 V6 A5.25 5.25 0 0 1 6 0.75 Z" fill="currentColor" /></svg>
      </button>
    </div>
    <!-- The price over 24h, 3 days or 7 days in its own box under the card: a click on a
         range or the mouse wheel steps through them (Guy, 2026-11-25). -->
    <!-- The graph box, and beside it a divine's parts in chaos (Guy, 2026-11-25). -->
    <div :class="$style.aside" data-aside>
    <div v-if="info" :class="$style.gbox" data-testid="instant-ninja-graph" :title="hasHistory ? 'Scroll or click: 24h, 3 days, 7 days' : undefined" @wheel="onWheel">
      <div v-if="hasHistory" :class="$style.gtabs">
        <button v-for="r in RANGES" :key="r.id" type="button" tabindex="-1" :class="{ [$style.on]: r.id === range }" :data-testid="`instant-ninja-range-${r.id}`" @mousedown.prevent @click="setRange(r.id)">{{ r.id }}</button>
      </div>
      <!-- The graph stretches to the box's width, which fills the card's width (Guy, 2026-11-25). -->
      <div v-if="spark.length > 1" ref="plot" :class="$style.plot" data-testid="instant-ninja-plot"><w-spark :values="spark" :width="plotSize.w" :height="plotSize.h" /></div>
      <div v-else-if="hasHistory && !(range === '24h' && savedLoading)" :class="$style.nograph">No change yet</div>
      <span v-if="change != null" :class="change >= 0 ? 'w-up' : 'w-down'" :title="changeTitle" data-testid="instant-ninja-change">{{ change >= 0 ? '▲' : '▼' }}{{ Math.abs(change) }}%</span>
      <span :class="$style.src" data-testid="instant-ninja-badge" :title="badgeTip" :data-tip-keys="isChaos ? null : (againKeys ?? 'Space')">poe.ninja<template v-if="age">, {{ age }}</template></span>
    </div>
    <!-- A Divine Orb or Chaos Orb: 0.1 to 1 div in chaos (PoE 2: exalts) beside the card, for paying part of a divine. -->
    <div v-if="tenths" :class="$style.tenths" data-testid="instant-ninja-tenths">
      <div :class="$style.tenthsHead"><span>{{ exalt ? 'Divine in exalts' : 'Divine in chaos' }}</span></div>
      <table :class="$style.tenthsTable">
        <tbody>
          <tr v-for="t in tenths" :key="t.div"><td><w-price-text :text="t.div" /></td><td><w-price-text :text="t.chaos" /></td></tr>
        </tbody>
      </table>
    </div>
    </div>
    </div>
    <!-- Related items (the item's family, what drops it), as beside the window. -->
    <div :class="$style.lists" data-lists><slot /></div>
  </div>
</template>

<script setup lang="ts">
import { coinSrc } from '@/web/woke/ui/coins'
// Every price icon here; PoE 2 also marks the currency tier (PriceArt.vue).
import TierArt from './PriceArt.vue'
import { computed, defineAsyncComponent, nextTick, onMounted, onUnmounted, shallowRef, watch } from 'vue'
import type { ParsedItem } from '@/parser'
import { ItemCategory } from '@/parser'
import { usePoeninja } from '@/web/background/Prices'
import { ninjaTotal, divineTenths, chaosOrbRow, ninjaRates, invertSaved } from './ninja-first'
import { isPoe2Data } from '@/assets/data'
import { isCorpse } from '../shared/corpses'
import { loadTipCorpse } from '../ui/tooltip/item-tip'
import type { TipCorpse } from '../ui/tooltip/tip-content'
import type { RateSide } from './ninja-first'
import type { PriceCheckInput } from '../ui/tooltip/item-menu-logic'
import { instantCardKey, onKeyboardFocusedControl } from './instant-card-key'
import { useNinjaDoubt } from './use-ninja-doubt'
import { doubtText } from './ninja-trust'
import { exactDetailsId } from '@/web/price-check/trends/getDetailsId'
import { useLeagues } from '@/web/background/Leagues'
import { savedPriceSeries } from '../market/db'
import { typeForSlug } from '../market/types'
import { ninjaRange, savedRange } from '../market/ranges'
import type { CardPair } from '../search/poe2/exchange-flips'
import { itemGemTargets, type GemTarget } from '../gem-versions/targets'
import type { NinjaGemRow } from '../gem-versions/versions'

const DAY_MS = 24 * 3600 * 1000
// One point every 4 hours.
const DAY_POINTS = 7
const SAVED_WAIT_MS = 400
import { WSpark, WKbd, WPrice, WPriceText, agoPhrase, vItemTip } from '../ui'
import { wheelStep } from '../dock/wheel'

const CardDrops = defineAsyncComponent(() => import('../card-drops/CardDrops.vue'))
const CardSetLine = defineAsyncComponent(() => import('./CardSetLine.vue'))
const ImbueChip = defineAsyncComponent(() => import('../soul-cores/ImbueChip.vue'))

const props = defineProps<{
  item: ParsedItem
  /** The cursor when the item was checked, in the overlay's CSS px. */
  at: { x: number, y: number }
  /** The price check is showing: a hidden card (widgets hide with v-show) takes no keys. */
  active: boolean
  /** The price check hotkey: pressed again on the item, it opens live offers. */
  againKeys: string | null
}>()
const emit = defineEmits<{
  /** `byKey`: Space or Enter, not a click. */
  live: [byKey?: boolean]
  close: []
  /** Where the card ended up, in the overlay's CSS px, so the mouse can be tracked into it. */
  placed: [rect: DOMRect]
  /** A price check of something the card names (a card's reward). */
  check: [input: PriceCheckInput]
}>()

// Keeps clear of the cursor and the game's own tooltip, which opens up and to the right of it.
// The pointer (about 20 x 32 px at 100%) hangs down and right of its hotspot:
// the card starts right of it, its top a little above the hotspot. On the left
// side the pointer is no obstacle, so a small gap does.
const RIGHT_GAP = 40
const LEFT_GAP = 16
const ABOVE = 12

const { findPriceByQuery, findPricesByName, xchgRate, updatedAt, exaltRate } = usePoeninja()
// A Chaos Orb's line is the Divine Orb's, turned over (chaosOrbRow).
const DIVINE_QUERY = { ns: 'ITEM', name: 'Divine Orb', variant: undefined }
const divineRow = computed(() => props.item.info.refName === 'Chaos Orb' && xchgRate.value ? findPriceByQuery(DIVINE_QUERY) : null)
const info = computed(() => {
  const q = exactDetailsId(props.item)
  const row = chaosOrbRow(props.item, xchgRate.value, divineRow.value?.graph) ?? (q && findPriceByQuery(q))
  return row && row.chaos > 0 ? row : null
})

// Guy's wording (2026-11-22); the key shows boxed under it (title-tip.ts).
// A Chaos Orb has no live offers (CheckedItem noLiveSearch): no key to promise.
const badgeTip = computed(() => isChaos.value
  ? "This is used to provide instant pricing without any delay. Chaos for divines trades in the game's Currency Exchange."
  : `This is used to provide instant pricing without any delay. For live data, press${props.againKeys ? ' the price check key again' : ''}:`)

// A clean gem's corruption targets (none in PoE 2, nor for a corrupted gem).
const targets = computed<GemTarget[]>(() => info.value && props.item.category === ItemCategory.Gem
  ? itemGemTargets(props.item, (ns, name) => findPricesByName(ns, name) as NinjaGemRow[])
  : [])
function targetTitle (t: GemTarget): string {
  const what = t.id === 'level' ? 'adds a level' : 'adds quality'
  return `A corrupted ${t.label} on poe.ninja: what a Vaal Orb that ${what} makes it worth`
}

const isCard = computed(() => props.item.category === ItemCategory.DivinationCard)
const imbueOk = computed(() => !isPoe2Data() && props.item.category === ItemCategory.Gem && !props.item.isCorrupted && !!info.value)
// The chip renders nothing for a gem it has no data for (a support): the section hides then.
const imbueLeague = computed(() => leagues.selectedId.value ?? '')
const isBeast = computed(() => props.item.info.namespace === 'CAPTURED_BEAST')
const isDivine = computed(() => props.item.info.refName === 'Divine Orb')
// A corpse's spectre, read only for a corpse.
const corpse = shallowRef<TipCorpse | null>(null)
watch(() => props.item.info.refName, (name) => {
  corpse.value = null
  if (!isCorpse(name)) return
  loadTipCorpse(name).then(c => { if (props.item.info.refName === name) corpse.value = c }).catch(() => {})
}, { immediate: true })
// A Chaos Orb is 1c: its stack in chaos says nothing.
const isChaos = computed(() => props.item.info.refName === 'Chaos Orb')
const have = computed(() => props.item.stackSize?.value ?? 1)
// PoE 2: an Exalted Orb's price, the everyday unit there (Guy, 2026-11-30),
// and its small price unit under a divine (small-unit.ts, pick P1 A).
const isExalt = computed(() => props.item.info.refName === 'Exalted Orb')
const exalt = computed(() => isPoe2Data() ? exaltRate.value : undefined)
// The unit the item's own prices read in: an Exalted Orb's never in exalts.
const smallEx = computed(() => isExalt.value ? undefined : exalt.value)
const stack = computed(() => {
  if (!info.value || have.value <= 1 || isChaos.value) return null
  const chaos = info.value.chaos * have.value
  return ninjaTotal(chaos, isDivine.value ? undefined : xchgRate.value, smallEx.value)
})
const tenths = computed(() => {
  if (isDivine.value && info.value) return divineTenths(info.value.chaos, exalt.value)
  if (isChaos.value && xchgRate.value) return divineTenths(xchgRate.value, exalt.value)
  return null
})
const age = computed(() => agoPhrase(updatedAt.value))
const rates = computed(() => info.value ? ninjaRates(info.value.chaos, xchgRate.value, isDivine.value ? 'divine' : isChaos.value ? 'chaos' : isExalt.value ? 'exalted' : null, exalt.value) : [])
function sideIcon (of: RateSide['of']): string {
  return of === 'c' ? coinSrc('chaos') : of === 'div' ? coinSrc('div') : of === 'ex' ? coinSrc('ex') : (props.item.info.icon ?? '')
}
function sideName (of: RateSide['of']): string {
  return of === 'c' ? 'Chaos Orb' : of === 'div' ? 'Divine Orb' : of === 'ex' ? 'Exalted Orb' : props.item.info.refName
}
// The game's header art for the item's kind; a card, like the game, has its own colour.
const frame = computed(() => props.item.category === ItemCategory.DivinationCard ? 'divcard'
  : props.item.info.namespace === 'ITEM' ? 'currency'
    : props.item.category === ItemCategory.Gem ? 'gem' : 'normal')
const headArt = computed(() => {
  if (frame.value === 'divcard') return undefined
  // A gem: the normal header art, in the gem's colour.
  const art = frame.value === 'gem' ? 'normal' : frame.value
  const file = (side: string) => `url(/images/item-frame/header-${art}-${side}.png)`
  return { backgroundImage: `${file('left')}, ${file('right')}, ${file('middle')}` }
})
const doubt = useNinjaDoubt(info)
const doubtLine = computed(() => doubt.value ? doubtText(doubt.value, c => ninjaTotal(c, xchgRate.value, smallEx.value)) : null)
// The last day (Guy, 2026-11-23): the prices this app saved about every 30
// minutes when it was running a day ago, else poe.ninja's last two daily prices.
const leagues = useLeagues()
// PoE 2: the currency's pairs on the in-game exchange, read from poe.ninja when
// the card opens (exchange-read.ts, loaded on demand so PoE 1 never has it).
// Nothing shows until they're in, nor when poe.ninja doesn't answer.
const PAIR_ITEM: Record<string, string> = { divine: 'Divine Orb', exalted: 'Exalted Orb', chaos: 'Chaos Orb' }
const pairIcon = (id: string) => coinSrc(id === 'divine' ? 'div' : id === 'exalted' ? 'ex' : 'chaos')
const exchange = shallowRef<{ pairs: CardPair[], flip: string | null } | null>(null)
const exchangeKey = computed(() => {
  const row = info.value
  const league = leagues.selectedId.value
  if (!isPoe2Data() || !row || !league) return null
  // A Chaos Orb's row is the divine's turned over, with no page of its own.
  return { league, slug: row.slug || (isChaos.value ? 'currency' : undefined), name: row.name, id: `${league}|${row.slug}|${row.name}` }
})
watch(() => exchangeKey.value?.id, async () => {
  exchange.value = null
  const key = exchangeKey.value
  if (!key) return
  try {
    const { cardExchange } = await import('../search/poe2/exchange-read')
    const got = await cardExchange(key.league, key.slug, key.name)
    if (exchangeKey.value?.id === key.id) exchange.value = got
  } catch { /* the card keeps poe.ninja's price */ }
}, { immediate: true })
const saved = shallowRef<Array<number | null> | null>(null)
// Waiting for the saved prices: the change shows once they're in, or after a
// short wait with poe.ninja's, so it never flips while the card is up.
const savedLoading = shallowRef(false)
const dayTrend = computed(() => {
  const row = info.value
  if (!row || savedLoading.value) return null
  if (saved.value) {
    const own = savedRange(row.chaos, saved.value)
    if (own) return { ...own, from: 'saved' as const }
  }
  const ninja = ninjaRange(row.chaos, row.graph, 1)
  return ninja.change == null ? null : { ...ninja, from: 'ninja' as const }
})
// The graph box's range, remembered for every card: 24h from the prices this
// app saves (else poe.ninja's last day), 3 and 7 days from poe.ninja's daily line.
const RANGES = [
  { id: '24h', long: 'the last 24 hours' },
  { id: '3d', long: 'the last 3 days' },
  { id: '7d', long: 'the last 7 days' }
] as const
type CardRange = typeof RANGES[number]['id']
const RANGE_KEY = 'woke.instantRange'
function readRange (): CardRange {
  try {
    const v = localStorage.getItem(RANGE_KEY)
    return RANGES.some(r => r.id === v) ? v as CardRange : '24h'
  } catch { return '24h' }
}
const range = shallowRef<CardRange>(readRange())
function setRange (id: CardRange) {
  range.value = id
  try { localStorage.setItem(RANGE_KEY, id) } catch { /* not kept: fine */ }
}
function stepRange (by: number) {
  const at = RANGES.findIndex(r => r.id === range.value)
  setRange(RANGES[(at + by + RANGES.length) % RANGES.length].id)
}
const shownTrend = computed(() => {
  const row = info.value
  if (!row) return null
  if (range.value === '24h') return dayTrend.value
  const days = range.value === '3d' ? 3 : Array.isArray(row.graph) ? row.graph.length - 1 : 6
  const ninja = ninjaRange(row.chaos, row.graph, days)
  return ninja.change == null ? null : { ...ninja, from: 'ninja' as const }
})
// No line at all (a new item, the app not running yesterday): the box keeps only poe.ninja's age.
const hasHistory = computed(() => {
  const g = info.value?.graph
  return (Array.isArray(g) && g.filter(v => typeof v === 'number').length > 1) || (saved.value?.some(v => v != null) ?? false)
})
function onWheel (e: WheelEvent) {
  if (!hasHistory.value) return
  e.preventDefault()
  // A touchpad's many small deltas add up to one notch (dock/wheel.ts).
  const dir = wheelStep(e)
  if (dir) stepRange(dir)
}
const spark = computed(() => shownTrend.value?.trend ?? [])
const change = computed(() => shownTrend.value?.change != null ? Math.round(shownTrend.value.change) : null)
const changeTitle = computed(() => {
  const long = RANGES.find(r => r.id === range.value)!.long
  return shownTrend.value?.from === 'saved'
    ? `Change over ${long}, from the prices this app saves about every 30 minutes`
    : `Change over ${long}, from poe.ninja's daily prices`
})
const liveTitle = computed(() => `Live offers from the trade site: Space, a click${props.againKeys ? `, or ${props.againKeys} again` : ''}`)
// Types the app's snapshots leave out (market/parse.ts, Prices.ts lookup-only).
const NOT_SAVED = new Set(['ClusterJewel', 'BaseType'])
watch(info, async (row) => {
  saved.value = null
  savedLoading.value = false
  const league = leagues.selectedId.value
  // A Chaos Orb reads the Divine Orb's saved prices, turned over.
  const chaosOf = row && !row.slug ? divineRow.value : null
  const src = chaosOf ?? row
  const type = src ? typeForSlug(src.slug) : undefined
  if (!row || !src || !league || !type || NOT_SAVED.has(type)) return
  savedLoading.value = true
  const wait = setTimeout(() => { if (info.value === row) savedLoading.value = false }, SAVED_WAIT_MS)
  try {
    const got = await savedPriceSeries(league, type, DAY_MS, [src.name], DAY_POINTS, 5000)
    const line = got.rows[`${src.name}\u0000${src.variant ?? ''}`] ?? null
    if (info.value === row && savedLoading.value) saved.value = chaosOf ? invertSaved(line, chaosOf.chaos) : line
  } catch {
    // No saved prices: poe.ninja's daily line stands in.
  } finally {
    clearTimeout(wait)
    if (info.value === row) savedLoading.value = false
  }
}, { immediate: true })

// Left of the cursor when the right side has no room, above it when the bottom has none.
const el = shallowRef<HTMLElement | null>(null)
const pos = shallowRef({ left: props.at.x + RIGHT_GAP, top: props.at.y - ABOVE })
const anchorStyle = computed(() => ({ left: `${pos.value.left}px`, top: `${pos.value.top}px` }))
// Left of the mouse: the card goes on the mouse's side, the lists beyond it.
const flipped = computed(() => pos.value.left < props.at.x)

// Right of and below the cursor; left of it when the right has no room, and up
// as far as the screen needs when the bottom has none.
function place () {
  const node = el.value
  if (!node) return
  const w = node.offsetWidth
  // Only the card and the graph box under it decide the height, so the card stays
  // by the mouse (Guy, 2026-11-25); the lists beside fold groups to fit the screen.
  const head = node.querySelector('[data-main]')?.getBoundingClientRect().height ?? node.offsetHeight
  const { x, y } = props.at
  const left = x + RIGHT_GAP + w <= window.innerWidth ? x + RIGHT_GAP : Math.max(0, x - LEFT_GAP - w)
  const top = Math.max(0, Math.min(y - ABOVE, window.innerHeight - head))
  if (left !== pos.value.left || top !== pos.value.top) pos.value = { left, top }
}
// Related items load after the card, and change its size.
let resize: ResizeObserver | undefined
// The plot's own size (clientWidth is in the box's zoomed CSS px, as the svg's).
const plot = shallowRef<HTMLElement | null>(null)
const plotSize = shallowRef({ w: 92, h: 32 })
const plotResize = new ResizeObserver(() => {
  const p = plot.value
  if (!p) return
  const w = Math.max(40, Math.floor(p.clientWidth))
  const h = Math.max(24, Math.floor(p.clientHeight))
  if (w !== plotSize.value.w || h !== plotSize.value.h) plotSize.value = { w, h }
})
watch(plot, (now, was) => {
  if (was) plotResize.unobserve(was)
  if (now) plotResize.observe(now)
})
let stopKids: (() => void) | undefined

function onKey (e: KeyboardEvent) {
  if (!props.active || e.defaultPrevented || e.repeat || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey) return
  // Typing in another panel (Ctrl+Space search, Settings) is never for the card.
  const t = e.target as HTMLElement | null
  if (t && t !== document.body && !el.value?.contains(t)) return
  if (t?.closest('input, textarea, select, [contenteditable]')) return
  // A focused button keeps its own Enter and Space.
  const action = instantCardKey(e.key, onKeyboardFocusedControl(t))
  if (action === 'live') {
    e.preventDefault()
    emit('live', true)
  } else if (action === 'close') {
    emit('close')
  }
}

// Room around the card and its related items that still counts as on them, so
// a move between the two (or along an edge) doesn't hand the mouse back to the game.
const TRACK_PAD = 24
const CURSOR_CLEAR = 12

// Everything the card shows: the card and the related items under it, which can
// reach past the anchor's own box (it's capped at the screen's height).
function shownRect (node: HTMLElement): DOMRect | null {
  // Hidden (the widget is display:none): nothing to track.
  if (!node.offsetWidth) return null
  let { left, top, right, bottom } = node.getBoundingClientRect()
  for (const child of node.querySelectorAll(':scope > *, :scope .w-pc-side, :scope [data-aside]')) {
    const r = child.getBoundingClientRect()
    if (!r.width || !r.height) continue
    left = Math.min(left, r.left); top = Math.min(top, r.top)
    right = Math.max(right, r.right); bottom = Math.max(bottom, r.bottom)
  }
  left -= TRACK_PAD; right += TRACK_PAD; top -= TRACK_PAD; bottom += TRACK_PAD
  // Never over the item that was checked: a click or move there is for the game.
  const { x } = props.at
  if (left > x - TRACK_PAD) left = Math.max(left, x + CURSOR_CLEAR)
  else right = Math.min(right, x - CURSOR_CLEAR)
  return new DOMRect(left, top, right - left, bottom - top)
}

// The lists reach down to the graph box's bottom only when they nearly do on
// their own (Guy's pick C, 2026-11-29): a short list (a card's few rows) ends
// after its rows, with no empty box under them.
const REACH_SHARE = 2 / 3
const reach = shallowRef(false)
function measureReach () {
  const node = el.value
  const main = node?.querySelector<HTMLElement>('[data-main]')
  const lists = node?.querySelector<HTMLElement>('[data-lists]')
  if (!node || !main || !lists || !lists.offsetHeight) { reach.value = false; return }
  // Their own height, unstretched: measured and put back before the next paint.
  node.setAttribute('data-fit-probe', '')
  const own = lists.getBoundingClientRect().height
  node.removeAttribute('data-fit-probe')
  reach.value = own >= main.getBoundingClientRect().height * REACH_SHARE
}

async function placeAndReport () {
  // The widget can still be display:none in the flush that mounts the card.
  await new Promise(resolve => requestAnimationFrame(resolve))
  measureReach()
  place()
  await nextTick()
  const rect = el.value && shownRect(el.value)
  if (rect) emit('placed', rect)
}

onMounted(() => {
  document.addEventListener('keydown', onKey)
  placeAndReport()
  resize = new ResizeObserver(() => { placeAndReport() })
  resize.observe(el.value!)
  // The related items appear after the card; watch them too, not only the anchor.
  const kids = new MutationObserver(() => {
    for (const child of el.value?.children ?? []) resize?.observe(child)
  })
  kids.observe(el.value!, { childList: true })
  for (const child of el.value!.children) resize.observe(child)
  const aside = el.value!.querySelector('[data-aside]')
  if (aside) resize.observe(aside)
  // Folding a group, or a group loading late, changes the lists' rows without
  // changing their box while they reach down: measure again then.
  let queued = false
  const rows = new MutationObserver(() => {
    if (queued) return
    queued = true
    requestAnimationFrame(() => { queued = false; placeAndReport() })
  })
  const lists = el.value!.querySelector('[data-lists]')
  if (lists) rows.observe(lists, { childList: true, subtree: true })
  stopKids = () => { kids.disconnect(); rows.disconnect() }
})
watch(() => props.at, placeAndReport)
onUnmounted(() => {
  document.removeEventListener('keydown', onKey)
  resize?.disconnect()
  plotResize.disconnect()
  stopKids?.()
})
</script>

<style module>
/* The card reads at a glance by a stash cell: 40% over the app's UI size
   (Guy, 2026-11-24, "small and hard to read"). The list beside it follows. */
.anchor { --w-instant-scale: 1.4; --w-instant-gap: calc(6px * var(--w-ui-size, 1) * var(--w-instant-scale, 1)); position: absolute; pointer-events: auto; z-index: 5; display: flex; align-items: flex-start; gap: var(--w-instant-gap); max-height: 100%; }
.flipped { flex-direction: row-reverse; }
/* No game showing through anywhere on the card or beside it (Guy, 2026-11-25), whatever
   the panel see-through setting says: it beats theme.css's #overlay-window * rule. */
:global(#overlay-window) .anchor.anchor.anchor, :global(#overlay-window) .anchor.anchor.anchor * {
  --w-panel: var(--w-panel-solid-base);
  --w-panel-solid: var(--w-panel-solid-base);
  --w-panel-2: var(--w-panel-2-base);
  --w-pc-well: var(--w-pc-well-base);
  --w-tip-bg: #060504;
}
/* The boxes meet edge to edge (Guy, 2026-11-25, "corners all touching"): the lists are
   as tall as the card and its graph box when they nearly are already (.reach, set by
   measureReach); a short list ends after its rows (Guy's pick C, 2026-11-29). The card
   and graph box are as wide as each other. .main keeps its own height, which place()
   keeps by the mouse. */
.anchor.reach { align-items: stretch; }
.main { align-self: flex-start; display: flex; flex-direction: column; align-items: flex-start; gap: var(--w-instant-gap); }
.flipped .main { align-items: flex-end; }
.lists { display: flex; flex-direction: column; gap: var(--w-instant-gap); min-height: 0; max-height: 100%; }
.lists:empty { display: none; }
/* The last list grows to the bottom of the graph box. */
.reach .lists > :last-child { flex-grow: 1; }
/* measureReach reads the lists' own height. */
.anchor[data-fit-probe] { align-items: flex-start; }
.anchor[data-fit-probe] .lists > :last-child { flex-grow: 0; }
.card {
  zoom: calc(var(--w-ui-size, 1) * var(--w-instant-scale, 1));
  --tip: var(--w-r-normal);
  --tip-rgb: 200, 200, 200;
  display: flex;
  flex-direction: column;
  min-width: 15rem;
  max-width: 20rem;
  text-align: center;
  border: 1px solid rgba(var(--tip-rgb), .55);
  background: var(--w-tip-bg, rgba(0, 0, 0, .92));
  box-shadow: 0 6px 24px rgba(0, 0, 0, .7);
  color: var(--w-dim);
  font-family: var(--w-head);
  font-size: var(--w-fs-sm);
  line-height: 1.3;
  font-variant-numeric: tabular-nums;
}
.normal { --tip: var(--w-r-normal); --tip-rgb: 200, 200, 200; --sep: url(/images/item-frame/separator-normal.png); }
.currency { --tip: var(--w-r-currency); --tip-rgb: 170, 158, 130; --sep: url(/images/item-frame/separator-currency.png); }
.gem { --tip: var(--w-r-gem); --tip-rgb: 27, 162, 155; --sep: url(/images/item-frame/separator-normal.png); }
.divcard { --tip: var(--w-r-divination); --tip-rgb: 127, 181, 214; }
/* As GameTooltip's header: the game's art, ends fixed and the middle repeated; a card gets a colour band. */
.head {
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 26px;
  padding: 2px 26px;
  color: var(--tip);
  font-size: var(--w-fs-md, 13px);
  background: linear-gradient(90deg, rgba(var(--tip-rgb), .08), rgba(var(--tip-rgb), .26) 22%, rgba(var(--tip-rgb), .26) 78%, rgba(var(--tip-rgb), .08));
  border-bottom: 1px solid rgba(var(--tip-rgb), .7);
}
.art { background-position: left center, right center, center; background-size: auto 100%; background-repeat: no-repeat, no-repeat, repeat-x; border-bottom: 0; }
.name { display: inline-flex; align-items: center; min-width: 0; white-space: nowrap; }
.nameText { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.block { display: flex; flex-direction: column; align-items: center; gap: 3px; padding: 5px 12px; }
/* The game's fading line between sections. */
.block + .block { background: var(--sep, none) center top / auto 6px no-repeat, linear-gradient(90deg, transparent, rgba(var(--tip-rgb), .5), transparent) top / 80% 1px no-repeat; padding-top: 8px; }
.ability { color: var(--w-r-magic, #8888ff); font-size: calc(15px * var(--w-text-scale, 1)); margin-top: 2px; }
.line { color: var(--w-dim); font-size: calc(15px * var(--w-text-scale, 1)); margin-top: 2px; }
.rates { gap: 0; }
.rate { display: grid; grid-template-columns: 1fr auto 1fr; align-items: center; gap: 10px; width: 100%; font-family: var(--w-num); font-size: calc(19px * var(--w-text-scale, 1)); color: #fff; line-height: 1.5; }
.side { display: inline-flex; align-items: center; justify-content: flex-end; gap: 4px; }
.them { justify-content: flex-start; }
.arr { color: var(--w-dim); font-size: var(--w-fs-sm); }
.coin { width: 1.3em; height: 1.3em; object-fit: contain; }
.none { display: block; text-align: center; color: var(--w-dim); font-family: inherit; font-size: calc(15px * var(--w-text-scale, 1)); }
/* The pairs: labels only, as the game's own tooltip lines. */
.label { color: var(--w-dim); font-size: calc(13px * var(--w-text-scale, 1)); }
.pair { display: inline-flex; align-items: center; gap: 4px; color: #fff; font-family: var(--w-num); font-size: calc(15px * var(--w-text-scale, 1)); }
.thin { color: var(--w-dim); font-family: var(--w-head); font-size: var(--w-fs-xs); }
.flip { color: var(--w-r-magic, #8888ff); font-size: calc(15px * var(--w-text-scale, 1)); margin-top: 2px; }
/* The gem's corruption targets: one chip each (the app's chip look), the price in gold with its currency icon. */
.imbue { display: flex; justify-content: center; }
.imbue:empty { display: none; }
.targets { display: flex; flex-wrap: wrap; justify-content: center; gap: 6px; }
.target { display: inline-flex; align-items: center; gap: 4px; padding: 1px 7px; border: 1px solid var(--w-chip-line); background: var(--w-chip-ground); color: var(--w-dim); font-family: var(--w-num); font-size: calc(14px * var(--w-text-scale, 1)); white-space: nowrap; }
.target b { color: var(--w-gold); font-weight: 600; }
.doubt { color: var(--w-warn, #e0a03c); max-width: 18rem; }
.fg { color: var(--w-r-magic, #8888ff); }
/* The graph box and, for a divine, its parts in chaos: side by side under the card. */
/* As wide as the card, the graph box taking the width the table leaves (Guy, 2026-11-25: width, not height). */
.aside { align-self: stretch; display: flex; align-items: flex-start; gap: var(--w-instant-gap); }
.tenths {
  zoom: calc(var(--w-ui-size, 1) * var(--w-instant-scale, 1));
  border: 1px solid var(--w-line-strong, var(--w-line));
  border-radius: var(--w-r-sm);
  background: var(--w-pc-well, var(--w-panel-solid));
  box-shadow: 0 4px 18px rgba(0, 0, 0, .6);
  color: var(--w-fg);
  font-family: var(--w-body);
  font-size: var(--w-fs-sm);
  font-variant-numeric: tabular-nums;
  overflow: hidden;
}
.tenthsHead { padding: 4px 10px; border-bottom: 1px solid var(--w-line); color: var(--w-accent); font-family: var(--w-head); letter-spacing: var(--w-head-track, 0); white-space: nowrap; }
.tenthsTable { border-collapse: collapse; width: 100%; }
.tenthsTable td { padding: 0 8px; line-height: calc(16px * var(--w-text-scale, 1)); white-space: nowrap; }
.tenthsTable td:first-child { color: var(--w-dim); }
.tenthsTable td:last-child { text-align: right; }
.tenthsTable tr:nth-child(even) td { background: color-mix(in srgb, var(--w-fg) 5%, transparent); }
.tenthsTable tr:last-child td { color: var(--w-accent); font-weight: 600; }
.headIcon { flex: none; width: 1.4em; height: 1.4em; object-fit: contain; }
.headArt { margin-right: 4px; }
.gbox {
  zoom: calc(var(--w-ui-size, 1) * var(--w-instant-scale, 1));
  flex: 1 1 0;
  min-width: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2px;
  padding: 4px 6px 5px;
  border: 1px solid rgba(170, 158, 130, .55);
  background: var(--w-tip-bg, rgba(0, 0, 0, .92));
  box-shadow: 0 6px 24px rgba(0, 0, 0, .7);
  color: var(--w-dim);
  font-family: var(--w-head);
  font-size: var(--w-fs-sm);
  font-variant-numeric: tabular-nums;
}
.gtabs { display: flex; gap: 2px; }
.gtabs button { background: none; border: 1px solid transparent; color: var(--w-dim); font: inherit; font-size: var(--w-fs-xs); padding: 0 5px; cursor: pointer; }
.gtabs button:hover { color: var(--w-fg); }
.gtabs .on { color: var(--w-r-currency); border-color: rgba(170, 158, 130, .55); background: rgba(170, 158, 130, .1); }
/* Out of the flow, so the graph never sets the box's size, only fills it. */
.plot { position: relative; align-self: stretch; height: 32px; }
.plot > svg { position: absolute; inset: 0; }
.nograph { font-size: var(--w-fs-xs); padding: 8px 0; }
.src { font-size: var(--w-fs-xs); opacity: .8; }
/* One game-style button at the foot (Guy's pick I2). */
.pc {
  display: flex;
  justify-content: center;
  align-items: center;
  gap: 5px;
  width: 100%;
  padding: 4px 8px;
  border: 0;
  border-top: 1px solid rgba(var(--tip-rgb), .55);
  background: linear-gradient(#2a2117, #1a140e);
  color: var(--w-r-currency);
  font-family: var(--w-head);
  font-size: var(--w-fs-sm);
  cursor: pointer;
}
.pc:hover { background: linear-gradient(#3a2e20, #241b12); }
.kbd { margin-left: 2px; }
.slash { color: var(--w-dim); }
.lmb { flex: none; color: var(--w-dim); }
</style>
