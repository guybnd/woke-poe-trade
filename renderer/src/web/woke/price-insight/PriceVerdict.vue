<template>
  <!-- woke: no price row ("people will never trust it enough and will just price check anyway"). What's left:
       poe.ninja's mark on the name line, icon only, with its price, change and gap to the listings in the hover; a
       click opens the chart here. The listings' warnings are a row under the table (TradeListing). This still logs
       the check and feeds the chart. -->
  <teleport v-if="ninjaSlot && (ninjaInfo || ranges.length)" :to="ninjaSlot">
    <ninja-mark-button :on="expanded" :apart="ninjaApart" :faded="ninjaNotCounted" :mine="!ninjaInfo"
      :title="chipTitle" data-testid="price-ninja-chip" data-goto-spot="price-chart" @click="verdictExpanded = !verdictExpanded" />
  </teleport>
  <teleport v-if="chartShown" :to="chartSlot || 'body'" :disabled="!chartSlot">
    <div :class="$style.card" data-price-chart-card>
      <p v-if="age?.stale" :class="$style.note" :style="{ color: 'var(--w-warn)' }">{{ age.text }}</p>
      <price-history-chart :ranges="ranges" :series="series" :divine="divine"
        :loading="leagueLoading" :last-league="lastLeague" :open-on="openOn" :ninja-url="ninjaInfo?.url" @range="onRange" />
    </div>
  </teleport>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, inject, onUnmounted, shallowRef, toRef, watch } from 'vue'
import type { Ref, ShallowRef } from 'vue'
import { ParsedItem } from '@/parser'
import { formatChaos, nowMinute } from '../ui/format'
import { usePoeninja } from '@/web/background/Prices'
import { dataAge } from './data-age'
import { verdictExpanded, collapseForNewItem } from './view'
import { Insight } from './insight'
import { thinText } from '../shared/thin-market'
import { useNinjaDoubt } from './use-ninja-doubt'
import { blendNinjaThin } from './sources'
import { seriesChange, HistoryRange } from './history'
import NinjaMarkButton from './NinjaMarkButton.vue'
import { useSmartPrice } from './useSmartPrice'
import { daysText, pastOf } from '../market/past'

const props = defineProps<{
  item: ParsedItem
  insight: Insight
  divine: number | undefined
  /** Identifies this search in the price log, or null before it runs. */
  logKey: string | null
  league: string
  /** False when the search looks for something poe.ninja's price doesn't cover. */
  ninjaFits: boolean
}>()

// Only drawn once the chart is open: keep it out of startup JS.
const PriceHistoryChart = defineAsyncComponent(() => import('./PriceHistoryChart.vue'))

watch(() => props.item, collapseForNewItem, { immediate: true })
const expanded = computed(() => verdictExpanded.value)

// The name line's place for the mark (CheckedItem); a test page has none.
const ninjaSlot = inject<ShallowRef<HTMLElement | null>>('price-ninja-slot', shallowRef(null))
// Its chart goes under the name line; without one (a test page) it stays here.
const chartSlot = inject<ShallowRef<HTMLElement | null>>('price-chart-slot', shallowRef(null))

// The price check window says when it's on screen; elsewhere (a test page) it always is.
const windowShown = inject<Ref<boolean>>('price-check-shown', computed(() => true))
const smart = useSmartPrice(toRef(props, 'item'), toRef(props, 'insight'), toRef(props, 'divine'), toRef(props, 'logKey'), toRef(props, 'league'), toRef(props, 'ninjaFits'), windowShown)
onUnmounted(smart.stop)
const { ninjaInfo, blend, ranges, series, leagueLoading, lastLeague, openOn } = smart
// Opening the chart reads the last 24 hours of saved prices, for its 24h view.
// Again when the item's poe.ninja row turns up after the chart was opened.
watch([verdictExpanded, smart.dayKey], ([on]) => { if (on) smart.loadDay().catch(() => {}) }, { immediate: true })

const { updatedAt, isLoading: ninjaLoading, exaltRate } = usePoeninja()
const age = computed(() => dataAge(props.divine, updatedAt.value, nowMinute.value, ninjaLoading.value, exaltRate.value))

const ninjaNotCounted = computed(() => blend.value.points.some(p => p.key === 'ninja' && p.weight === 0))

// How far the listings sit from poe.ninja, as a fraction (-0.04 = 4% under). The
// mark gets an amber edge at a quarter or more apart.
const ninjaGap = computed(() => {
  const fair = props.insight.range?.fair
  const ninja = ninjaInfo.value?.chaos
  return fair && ninja ? fair / ninja - 1 : null
})
const ninjaApart = computed(() => ninjaGap.value != null && Math.abs(ninjaGap.value) >= 0.25)

const chartShown = computed(() => Boolean(expanded.value && ranges.value.length))
// The hover's change: poe.ninja's 7 days, else this search's own checks.
const sparkRange = computed<HistoryRange>(() => ranges.value.includes('week') ? 'week' : ranges.value.includes('mine') ? 'mine' : ranges.value[0] ?? 'mine')
const sparkChange = computed(() => seriesChange(series(sparkRange.value)))

// The mark's hover: everything about poe.ninja's price, said once.
const chipTitle = computed(() => {
  const n = ninjaInfo.value
  const ch = sparkChange.value
  const change = ch != null ? `${ch >= 0 ? 'up' : 'down'} ${Math.abs(Math.round(ch * 100))}%` : ''
  const click = verdictExpanded.value ? 'Click to close the chart' : 'Click for the chart'
  if (!n) return `My checks of this search${change ? `: ${change} since the first one` : ''}. ${click}.`
  const over = sparkRange.value === 'week' ? ` in ${daysText(pastOf(n.chaos, n).covers)}` : sparkRange.value === 'day' ? ' in 24 hours' : sparkRange.value === 'mine' ? ' since your first check' : ''
  const lines = ['poe.ninja · typical rolls',
    `${formatChaos(n.chaos, props.divine)}${change ? `, ${change}${over}` : ''}`]
  const gap = ninjaGap.value
  if (gap != null) {
    const pct = Math.round(Math.abs(gap) * 100)
    lines.push(pct === 0 ? 'Listings ask about the same' : `Listings ask ${pct}% ${gap < 0 ? 'under' : 'over'} it${ninjaApart.value ? ': trust the listings for rolls and corruption, poe.ninja for the going rate' : ''}`)
  }
  if (ninjaNotCounted.value) lines.push('Does not fit this search')
  if (typeof ninjaThin.value === 'string') lines.push(ninjaThin.value)
  if (age.value) lines.push(age.value.text)
  lines.push(click)
  return lines.join('\n')
})

function onRange (r: HistoryRange) {
  if (r === 'league') smart.loadLeague()
}

// The one thin-market look (shared/thin-market.ts), in the hover: when the blend counts
// poe.ninja lightly for its missing days, else when the instant card's doubt calls it thin.
const ninjaDoubtNow = useNinjaDoubt(ninjaInfo)
const ninjaThin = computed(() => {
  const gaps = blend.value.points.some(p => p.key === 'ninja') ? blendNinjaThin(ninjaInfo.value) : null
  if (gaps != null) return thinText({ gaps })
  return ninjaDoubtNow.value?.kind === 'thin' ? thinText(ninjaDoubtNow.value) : false
})

</script>

<style module>
.card {
  display: flex;
  flex-direction: column;
  margin: 0 -1rem 8px;
  color: var(--w-fg);
  background: var(--w-pc-well, var(--w-panel-solid));
  border-bottom: 1px solid var(--w-line);
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
  font-variant-numeric: tabular-nums;
}
.note { margin: 0; padding: 6px 1rem 0; color: var(--w-dim); font-size: var(--w-fs-sm); line-height: calc(17px * var(--w-text-scale, 1)); }
</style>
