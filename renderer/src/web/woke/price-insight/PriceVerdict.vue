<template>
  <div :class="[$style.card, $style[insight.confidence]]">
    <!-- woke: one row says it all (WOKEPOET-933, Guy's pick A): the price, the listings
         (band, "N used"), poe.ninja's chip. Each fact once; detail in hovers. The chip or the
         chevron opens the warnings and the chart. -->
    <div :class="$style.row">
      <span v-if="!insight.range && loading">Reading listings…</span>
      <template v-else-if="!insight.range">
        <w-price v-if="headline" :class="$style.price" :title="priceTitle" :chaos="headline.chaos" :divine="divine" />
        <span :class="$style.badge">{{ blankSearch ? 'No mods' : (headline ? 'No listings' : 'No data') }}</span>
        <span v-if="!headline" :class="$style.rowNote" :title="emptyText">{{ emptyText }}</span>
      </template>
      <template v-else>
        <span v-if="lowValue" :class="$style.priceText" :title="priceTitle">Not worth listing</span>
        <w-price v-else :class="$style.price" :title="priceTitle" :chaos="headline?.chaos ?? insight.range.fair" :divine="divine" />
        <!-- The histogram stands in for the badge (a thin market draws it faded; Guy's pick B, Dec 4). -->
        <span v-if="!drawsHistogram" :class="$style.badge" :title="CONFIDENCE_HINT[insight.confidence]">{{ CONFIDENCE_LABEL[insight.confidence] }}</span>
        <!-- woke: thin listings lead with the cheapest instant buyout (veteran critique, pick B1). -->
        <i v-if="!lowValue && headline?.from === 'buyout'" class="fas fa-bolt" :class="$style.bolt" data-instant-lead
          title="The cheapest trusted instant buyout: listings are few, so it leads over a blend" />
      </template>
      <!-- The listings: ends and mini histogram, or the cheapest + "N used" (WOKEPOET-902/906); What's new's spot. -->
      <span v-if="showFunnel" :class="$style.listings" data-goto-spot="funnel">
        <listing-funnel :insight="insight" :divine="divine" :narrowed="narrowed" :account-missing="accountMissing"
          :price="headline?.chaos ?? insight.range?.fair ?? null" :low-value="lowValue"
          :confidence="insight.confidence" @histogram="histogramDrawn = $event" :confidence-text="`${CONFIDENCE_LABEL[insight.confidence]}: ${CONFIDENCE_HINT[insight.confidence]}`" />
      </span>
      <button v-if="hasWarning" type="button" :class="[$style.warn, { [$style.warnHigh]: insight.range && insight.risk === 'high' }]" :title="warningTitle"
        @click="verdictExpanded = true">⚑<template v-if="riskLabel"> {{ riskLabel }}</template></button>
      <span class="flex-1" />
      <!-- poe.ninja, named once by its mark: price, trend line (hidden while the chart is open), change. -->
      <button v-if="ninjaInfo || ranges.length" type="button" :class="[$style.chip, { [$style.on]: expanded, [$style.apart]: ninjaApart, [$style.notCounted]: ninjaNotCounted }]"
        :title="chipTitle" data-testid="price-ninja-chip" data-goto-spot="price-chart" @click="verdictExpanded = !verdictExpanded">
        <ninja-mark v-if="ninjaInfo" />
        <i v-else class="fas fa-history" :class="$style.mineIcon" />
        <w-price v-if="ninjaInfo" :class="$style.ninjaPrice" :chaos="ninjaInfo.chaos" :divine="divine" :thin="ninjaThin" />
        <w-spark v-if="!(chartShown && chartReady) && sparkValues.length > 1" :values="sparkValues" :width="26" :height="12" data-verdict-spark />
        <span v-if="sparkChange != null" class="w-num" :class="sparkChange >= 0 ? 'w-up' : 'w-down'">{{ sparkChange >= 0 ? '+' : '' }}{{ Math.round(sparkChange * 100) }}%</span>
      </button>
      <button type="button" class="w-icon-btn" :title="expanded ? 'Show less' : 'Show more detail and what drives the price'"
        @click="verdictExpanded = !verdictExpanded">
        <i class="fas text-xs" :class="expanded ? 'fa-chevron-up' : 'fa-chevron-down'" />
      </button>
    </div>

    <template v-if="expanded">
      <p v-if="!insight.range && !loading && headline" :class="$style.note">{{ emptyText }}</p>
      <div v-if="insight.range && insight.signals.length" :class="$style.signals">
        <div v-for="s in insight.signals" :key="s.kind" :class="$style.signal"><span :class="$style.flag">⚑</span> {{ s.text }}</div>
      </div>
      <p v-if="age?.stale" :class="$style.note" :style="{ color: 'var(--w-warn)' }">{{ age.text }}</p>
    </template>

    <price-history-chart v-if="chartShown" :ranges="ranges" :series="series" :divine="divine"
      :loading="leagueLoading" :last-league="lastLeague" :open-on="openOn" :ninja-url="ninjaInfo?.url" @range="onRange" @ready="chartReady = true" />

    <p v-if="expanded && canAsk && usePoeprices && ppStatus" :class="$style.ppToggle">
      <span class="w-faint">poeprices.info: {{ ppStatus }}</span>
    </p>
  </div>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, inject, onUnmounted, shallowRef, toRef, watch } from 'vue'
import type { Ref } from 'vue'
import { ParsedItem } from '@/parser'
import { AppConfig } from '@/web/Config'
import { WPrice, WSpark } from '../ui'
import { formatChaos, nowMinute } from '../ui/format'
import { smallSuffix, toSmall } from '../ui/small-unit'
import { usePoeninja } from '@/web/background/Prices'
import { dataAge } from './data-age'
import { verdictExpanded, collapseForNewItem } from './view'
import { Insight, Confidence, FixRisk } from './insight'
import { thinText } from '../shared/thin-market'
import { useNinjaDoubt } from './use-ninja-doubt'
import { blendNinjaThin } from './sources'
import { seriesChange, HistoryRange } from './history'
import NinjaMark from './NinjaMark.vue'
import { useSmartPrice } from './useSmartPrice'
import { canAskPoeprices, poepricesState, usePoeprices, loadPoeprices } from './check-state'

const props = defineProps<{
  item: ParsedItem
  insight: Insight
  divine: number | undefined
  loading: boolean
  total: number | null
  /** Identifies this search in the price log, or null before it runs. */
  logKey: string | null
  league: string
  /** A rare searched with no mods: any rare would match, so there's no price to give. */
  blankSearch?: boolean
  /** A rare searched without one of its top mods: the price may still be right, "worthless" isn't. */
  skipsTopMods?: boolean
  /** False when the search looks for something poe.ninja's price doesn't cover. */
  ninjaFits: boolean
  /** Fetched listings the price check's own filters hid before the verdict (the funnel counts them). */
  narrowed?: number
}>()

// woke: the listing funnel and band (WOKEPOET-902, 906), async so startup JS doesn't grow.
const ListingFunnel = defineAsyncComponent(() => import('./ListingFunnel.vue'))
// Only drawn once the history panel is open: keep it out of startup JS.
const PriceHistoryChart = defineAsyncComponent(() => import('./PriceHistoryChart.vue'))

const LOW_VALUE = 3
watch(() => props.item, collapseForNewItem, { immediate: true })
const expanded = computed(() => verdictExpanded.value)

// 'OK', not 'Fair': this rates the data, and 'fair' already means the price.
// Normal case: the badge's caps come from the --w-caps-* tokens.
const CONFIDENCE_LABEL: Record<Confidence, string> = { high: 'Solid', medium: 'OK', low: 'Thin', none: 'No data' }
const CONFIDENCE_HINT: Record<Confidence, string> = {
  high: 'Plenty of listings that agree with each other',
  medium: 'Some listings, a bit spread out',
  low: 'Few or widely spread listings: treat the price as a rough guess',
  none: 'No usable listings'
}
const RISK_LABEL: Record<FixRisk, string> = { none: '', low: 'Fixing: low', medium: 'Fixing: medium', high: 'Fixing: high' }

// The price check window says when it's on screen; elsewhere (a test page) it always is.
const windowShown = inject<Ref<boolean>>('price-check-shown', computed(() => true))
const smart = useSmartPrice(toRef(props, 'item'), toRef(props, 'insight'), toRef(props, 'divine'), toRef(props, 'logKey'), toRef(props, 'league'), toRef(props, 'ninjaFits'), windowShown)
onUnmounted(smart.stop)
const { ninjaInfo, blend, headline, ranges, series, leagueLoading, lastLeague, openOn } = smart
// Opening the card reads the last 24 hours of saved prices, for the chart's 24h view.
// Again when the item's poe.ninja row turns up after the card was opened.
watch([verdictExpanded, smart.dayKey], ([on]) => { if (on) smart.loadDay().catch(() => {}) }, { immediate: true })

const { updatedAt, isLoading: ninjaLoading, exaltRate } = usePoeninja()
const age = computed(() => dataAge(props.divine, updatedAt.value, nowMinute.value, ninjaLoading.value, exaltRate.value))

// With divine listings left out, what's left may not be the real price: no advice on it.
const missingDivines = computed(() => props.insight.signals.some(s => s.kind === 'norate'))

// ListingFunnel says when its histogram is drawn: the badge steps aside only then
// (not while its chunk loads, nor when it falls back to the cheapest + "N used").
const histogramDrawn = shallowRef(false)
const drawsHistogram = computed(() => showFunnel.value && histogramDrawn.value)
const lowValue = computed(() => !props.skipsTopMods && !missingDivines.value && (headline.value?.chaos ?? props.insight.range?.fair ?? 0) < LOW_VALUE)

// A flag on the row, only for what changes what the price means. The text opens with the chevron.
// With no listings to go on, a price from other sources needs its reason flagged too.
const hasWarning = computed(() => Boolean(age.value?.stale) || (props.insight.range != null
  ? riskLabel.value !== '' ||
    props.insight.signals.some(s => s.kind === 'old' || s.kind === 'norate' || s.kind === 'snipe' || s.kind === 'oneseller')
  : !props.loading && headline.value != null))
const riskLabel = computed(() => props.insight.range && (props.insight.risk === 'medium' || props.insight.risk === 'high') ? RISK_LABEL[props.insight.risk] : '')
const warningTitle = computed(() => [
  ...(props.insight.range ? props.insight.signals.map(s => s.text) : (!props.loading && headline.value ? [emptyText.value] : [])),
  ...(age.value?.stale ? [age.value.text] : [])
].join('\n') || 'Some listings look placed to fake the price')

const accountMissing = computed(() => !AppConfig().accountName?.trim())

const ninjaNotCounted = computed(() => blend.value.points.some(p => p.key === 'ninja' && p.weight === 0))

// How far the listings sit from poe.ninja, as a fraction (-0.04 = 4% under). The
// chip turns amber at a quarter or more apart (it replaces the "Sources disagree" box).
const ninjaGap = computed(() => {
  const fair = props.insight.range?.fair
  const ninja = ninjaInfo.value?.chaos
  return fair && ninja ? fair / ninja - 1 : null
})
const ninjaApart = computed(() => ninjaGap.value != null && Math.abs(ninjaGap.value) >= 0.25)

const chartShown = computed(() => Boolean(expanded.value && ranges.value.length))
// The chart loads lazily: the chip's small line stays until it has mounted, so the chip never goes blank.
const chartReady = shallowRef(false)
watch(chartShown, on => { if (!on) chartReady.value = false })
// The chip's line: poe.ninja's 7 days, else this search's own checks.
const sparkRange = computed<HistoryRange>(() => ranges.value.includes('week') ? 'week' : ranges.value.includes('mine') ? 'mine' : ranges.value[0] ?? 'mine')
const sparkSeries = computed(() => series(sparkRange.value))
const sparkValues = computed(() => sparkSeries.value.map(p => p.chaos))
const sparkChange = computed(() => seriesChange(sparkSeries.value))

// The chip's hover: everything about poe.ninja's price, said once.
const chipTitle = computed(() => {
  const n = ninjaInfo.value
  const ch = sparkChange.value
  const change = ch != null ? `${ch >= 0 ? 'up' : 'down'} ${Math.abs(Math.round(ch * 100))}%` : ''
  if (!n) return `My checks of this search${change ? `: ${change} since the first one` : ''}. Click for the chart.`
  const over = sparkRange.value === 'week' ? ' in 7 days' : sparkRange.value === 'day' ? ' in 24 hours' : sparkRange.value === 'mine' ? ' since your first check' : ''
  const lines = ['poe.ninja · typical rolls',
    `${formatChaos(n.chaos, props.divine)}${change ? `, ${change}${over}` : ''}`]
  const gap = ninjaGap.value
  if (gap != null) {
    const pct = Math.round(Math.abs(gap) * 100)
    lines.push(pct === 0 ? 'Listings ask about the same' : `Listings ask ${pct}% ${gap < 0 ? 'under' : 'over'} it${ninjaApart.value ? ': trust the listings for rolls and corruption, poe.ninja for the going rate' : ''}`)
  }
  if (ninjaNotCounted.value) lines.push('Not counted in the price: it does not fit this search')
  if (typeof ninjaThin.value === 'string') lines.push(ninjaThin.value)
  if (age.value) lines.push(age.value.text)
  lines.push(verdictExpanded.value ? 'Click to close the chart' : 'Click for the chart')
  return lines.join('\n')
})

function onRange (r: HistoryRange) {
  if (r === 'league') smart.loadLeague()
}

const canAsk = computed(() => canAskPoeprices(props.item))
watch(usePoeprices, (on) => { if (on) loadPoeprices(props.item) })
const ppStatus = computed(() => {
  const s = poepricesState.value
  if (!s || s.item !== props.item) return ''
  if (s.status === 'loading') return 'asking…'
  if (s.status === 'error') return s.error ?? 'failed'
  return ''
})

const emptyText = computed(() => {
  if (props.blankSearch) return 'No mods are ticked, so these listings can\'t price this rare. Tick the mods that matter, then search.'
  if (props.total === 0) return 'Nobody is selling this with these filters'
  const noRate = props.insight.signals.find(s => s.kind === 'norate')
  if (noRate) return noRate.text
  if (props.insight.dropped.size) return 'All listings looked unreliable'
  return 'No listings yet'
})

// Once listings are in: how many the verdict used and why the rest were left out.
// Drawn as soon as the row shows a price, not after the table's short wait: that wait
// left the listings missing beside the price for about half a second (Guy, Dec 3: "empty forehead").
const showFunnel = computed(() => (!props.loading || props.insight.range) && !props.blankSearch &&
  (props.insight.kept.length + props.insight.dropped.size + (props.narrowed ?? 0)) > 0)

// The one thin-market look (shared/thin-market.ts). Shown whenever the blend counts
// poe.ninja lightly for its missing days (sources.ts, gear too: the row is greyed then),
// else when the instant card's doubt calls it thin (ninjaDoubt: PoE 2's volume).
const ninjaDoubtNow = useNinjaDoubt(ninjaInfo)
const ninjaThin = computed(() => {
  const gaps = blend.value.points.some(p => p.key === 'ninja') ? blendNinjaThin(ninjaInfo.value) : null
  if (gaps != null) return thinText({ gaps })
  return ninjaDoubtNow.value?.kind === 'thin' ? thinText(ninjaDoubtNow.value) : false
})

const blendTitle = computed(() => {
  const lines = blend.value.points.map(p =>
    `${p.label}: ${Math.round(toSmall(p.low))}${p.high > p.low ? '–' + Math.round(toSmall(p.high)) : ''}${smallSuffix()}${p.weight === 0 ? ' (not counted)' : ''}. ${p.note}`)
  if (headline.value?.from === 'buyout') lines.unshift('The cheapest trusted instant buyout, in line with other trusted asks. Listings are few, so it leads over a blend.')
  else if (headline.value?.from === 'blend') lines.unshift('Blend of every source, listings count most:')
  else if (headline.value?.chaos === props.insight.range?.low) lines.unshift('What sellers ask (no sales shown): the cheapest trusted listing.')
  else lines.unshift('What sellers ask (no sales shown): the middle of the cheapest trusted listings, online and recent sellers count more.')
  return lines.join('\n')
})

// The price's hover: how it was worked out, plus the divine rate it was read with.
const priceTitle = computed(() => [blendTitle.value, ...(age.value ? ['', age.value.text] : [])].join('\n'))

</script>

<style module>
.card {
  display: flex;
  flex-direction: column;
  color: var(--w-fg);
  background: var(--w-pc-well, var(--w-panel-solid));
  border-bottom: 1px solid var(--w-line);
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
  font-variant-numeric: tabular-nums;
}
/* The answer, on one row. It only wraps when the text is scaled past the window. */
.row { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 6px; min-height: 32px; padding: 2px calc(1rem - 4px) 2px 1rem; font-size: var(--w-fs-sm); color: var(--w-dim); white-space: nowrap; }
/* Stays on the row: a second line would push the mods down when a search finds nothing. */
.rowNote { flex: 1 1 0; min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.price { justify-content: flex-start; font-family: var(--w-num); font-size: var(--w-fs-lg); font-weight: 600; color: var(--w-accent); }
.price img { width: calc(16px * var(--w-text-scale, 1)); height: calc(16px * var(--w-text-scale, 1)); }
.priceText { font-family: var(--w-head); font-size: var(--w-fs-lg); color: var(--w-accent); }
.warn { color: var(--w-warn); }
.warnHigh { color: var(--w-down); }
.note { margin: 0; padding: 0 1rem 8px; color: var(--w-dim); font-size: var(--w-fs-sm); line-height: calc(17px * var(--w-text-scale, 1)); }
/* Beside the price: it is the cheapest instant buyout. */
.bolt { margin-left: -4px; font-size: calc(11px * var(--w-text-scale, 1)); color: var(--w-info); cursor: help; }
.ninjaPrice { color: var(--w-ninja); font-weight: 600; }
.notCounted { opacity: .6; }
.badge {
  flex: none;
  font-family: var(--w-caps-face);
  text-transform: var(--w-caps-case);
  font-size: var(--w-fs-caps);
  font-weight: 600;
  letter-spacing: .05em;
  line-height: calc(14px * var(--w-text-scale, 1));
  padding: 0 5px;
  border-radius: var(--w-r-sm);
  border: 1px solid var(--w-line);
  color: var(--w-dim);
}
.high .badge { color: var(--w-up); border-color: currentColor; }
.medium .badge { color: var(--w-accent); border-color: currentColor; }
.low .badge { color: var(--w-warn); border-color: currentColor; }
.signals { display: flex; flex-direction: column; gap: 2px; padding: 6px 1rem; color: var(--w-fg); background: color-mix(in srgb, var(--w-down) 10%, transparent); border-top: 1px solid color-mix(in srgb, var(--w-down) 35%, transparent); }
.signal { font-size: var(--w-fs-sm); line-height: calc(17px * var(--w-text-scale, 1)); }
.flag { color: var(--w-down); }
/* poe.ninja's chip: its mark, price, trend line and change in one button; amber when the
   listings sit a quarter or more from it, faded when it isn't counted. */
.chip { display: inline-flex; align-items: center; gap: 4px; flex: none; padding: 1px 4px; border-radius: var(--w-r-sm); border: 1px solid var(--w-line); background: var(--w-panel-3); color: var(--w-dim); }
.chip:hover, .chip.on { border-color: var(--w-line-strong); background: var(--w-panel-2, var(--w-panel-3)); }
.chip.apart { border-color: color-mix(in srgb, var(--w-warn) 70%, transparent); }
.chip.apart .ninjaPrice { color: var(--w-warn); }
.mineIcon { font-size: calc(11px * var(--w-text-scale, 1)); color: var(--w-faint); }
.listings { display: inline-flex; align-items: center; min-width: 0; }
.ppToggle { display: flex; align-items: center; gap: 6px; padding: 0 1rem 8px; font-size: var(--w-fs-sm); color: var(--w-dim); }
</style>
