<template>
  <!-- woke: the listings part of the price check's one row (WOKEPOET-933, Guy's picks B + G, Dec 4):
       the cheapest and priciest listing used, a mini histogram between them (up to 8 slices of
       that range; taller = more listings there, the slice holding the price glows), and nothing
       else on the row. Each column's hover says how many listings ask that much and how many
       are instant; the ends' hover has the count used, what was left out and why (WOKEPOET-902).
       A thin market draws it faded (it stands in for the Thin badge). Loaded async from
       PriceVerdict, so startup JS doesn't grow. -->
  <span :class="$style.box" data-testid="price-listings">
    <template v-if="hist">
      <span class="w-num" :class="$style.end" data-testid="price-band-low" :title="hover" tabindex="0">{{ hist.low }}</span>
      <span :class="[$style.hist, { [$style.faint]: thin }]" data-testid="price-band" :data-low="hist.low" :data-high="hist.high"
        :data-confidence="confidence" :data-used="funnel.used" :data-seen="funnel.seen" :title="hover" tabindex="0">
        <i v-for="(c, i) in hist.cols" :key="i" :class="[$style.col, { [$style.me]: c.me, [$style.empty]: !c.count }]"
          :style="{ height: c.h + '%' }" :title="c.text" data-col :data-count="c.count" :data-me="c.me ? '' : undefined" />
      </span>
      <span class="w-num" :class="$style.end" data-testid="price-band-high" :title="hover">{{ hist.high }}</span><img :src="hist.coin" :class="$style.coin" :alt="hist.alt" data-testid="price-band-coin">
    </template>
    <template v-else>
      <span v-if="cheapest" class="w-num" :class="$style.end" data-testid="price-cheapest" title="The cheapest listing used">{{ cheapest }}</span>
      <span v-if="funnel.seen > 0" :class="[$style.used, { [$style.left]: parts.left }]" :title="hover" tabindex="0"
        data-testid="price-funnel-text" :data-used="funnel.used" :data-seen="funnel.seen">{{ short }}</span>
    </template>
  </span>
</template>

<script setup lang="ts">
import { computed, watchEffect } from 'vue'
import type { Insight } from './insight'
import { funnelParts, funnelShort, funnelText, funnelTitle, listingFunnel } from './listing-funnel'
import { listingHistogram, binText } from './listing-histogram'
import { priceBand } from './price-band'
import { formatAmount, formatChaos, worthADivine } from '../ui/format'
import { exaltChaos } from '../ui/small-unit'
import { coinSrc } from '../ui/coins'

const props = defineProps<{
  insight: Insight
  divine: number | undefined
  /** Fetched listings the price check's own filters hid before the verdict. */
  narrowed?: number
  /** The verdict's price: its column glows. */
  price: number | null
  /** "Not worth listing": no histogram. */
  lowValue?: boolean
  /** No account name set: the hover says your own listings may be counted. */
  accountMissing?: boolean
  /** The verdict's confidence (Thin draws the histogram faded) and its words, for the hover. */
  confidence?: string
  confidenceText?: string
}>()

const funnel = computed(() => listingFunnel(props.insight, props.narrowed ?? 0))
const parts = computed(() => funnelParts(funnel.value))
const short = computed(() => funnelShort(funnel.value))
// The histogram, in one unit for both ends: divines when its top is worth one, else
// the small unit (exalts in PoE 2).
const hist = computed(() => {
  if (props.lowValue) return null
  const h = listingHistogram(props.insight.kept, props.price, undefined, priceBand(props.insight))
  if (!h) return null
  const div = props.divine ? worthADivine(h.bins[h.bins.length - 1].to, props.divine) : false
  const ex = exaltChaos.value
  const at = (c: number) => formatAmount(div ? c / props.divine! : ex ? c / ex : c)
  const unit = div ? 'div' : ex ? 'ex' : 'chaos'
  const money = (c: number) => at(c) + (unit === 'chaos' ? 'c' : ' ' + unit)
  const cols = h.bins.map((b, i) => ({
    count: b.count,
    me: i === h.at,
    // An empty slice keeps a stub, so the gap reads as a gap and not a missing column.
    // Against at least 3, so a handful of one-listing slices doesn't read as a solid block.
    h: b.count ? 25 + 75 * b.count / Math.max(3, h.peak) : 8,
    text: binText(b, money, i === h.at)
  }))
  // The ends are the cheapest and priciest listings used (the end columns hold them).
  const low = at(h.bins[0].from)
  const high = at(h.bins[h.bins.length - 1].to)
  // Both ends the same once rounded: nothing to draw between them.
  if (low === high) return null
  return { low, high, cols, coin: coinSrc(unit), alt: unit === 'chaos' ? 'c' : unit }
})
// PriceVerdict hides its badge only while the histogram is really drawn (it stands in for it).
const emit = defineEmits<{ histogram: [drawn: boolean] }>()
watchEffect(() => emit('histogram', hist.value != null))
const thin = computed(() => props.confidence === 'low')
const hover = computed(() => [
  ...(props.confidenceText ? [props.confidenceText] : []),
  funnelText(funnel.value),
  funnelTitle(funnel.value, c => formatChaos(c, props.divine)),
  ...(hist.value ? ['Each column is a slice of the price range: taller means more listings ask that much. The bright one holds the price.'] : []),
  ...(props.accountMissing ? ['Your own listings may be counted. Add your account name in Settings to leave them out.'] : [])
].filter(Boolean).join('\n'))
// No histogram (under 3 listings, or all asking the same): the cheapest one used.
const cheapest = computed(() => !props.lowValue && props.insight.range ? formatChaos(props.insight.range.low, props.divine) : '')
</script>

<style module>
.box { display: inline-flex; align-items: center; gap: 4px; min-width: 0; color: var(--w-dim); font-size: var(--w-fs-sm); white-space: nowrap; }
.end { color: var(--w-fg); font-weight: 600; cursor: help; }
.end:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
/* Pick G: dim bronze columns on the text's baseline, the price's column pale gold with a glow. */
.hist:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
.hist { display: inline-flex; align-items: flex-end; gap: 1px; flex: none; height: calc(14px * var(--w-text-scale, 1)); padding: 0 1px; cursor: help; }
.col { display: block; width: calc(5px * var(--w-text-scale, 1)); min-height: 1px; background: #6b5232; border-radius: 1px 1px 0 0; }
.col.empty { background: var(--w-line); }
.col.me { background: #f0c070; box-shadow: 0 0 5px color-mix(in srgb, #f0c070 70%, transparent); }
/* A thin market (the Thin badge's job before): the histogram faded, the price's column still bright. */
.faint .col:not(.me) { opacity: .45; }
.coin { width: calc(13px * var(--w-text-scale, 1)); height: calc(13px * var(--w-text-scale, 1)); margin-left: -2px; }
.used { cursor: help; }
.left { text-decoration: underline dotted; text-decoration-color: color-mix(in srgb, var(--w-dim) 60%, transparent); text-underline-offset: 3px; }
.used:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
</style>
