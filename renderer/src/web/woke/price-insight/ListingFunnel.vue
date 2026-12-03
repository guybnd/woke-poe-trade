<template>
  <!-- woke: the listings part of the price check's one row (WOKEPOET-933, Guy's pick A):
       a list icon, the band (cheapest tenth to dearest tenth, the bar between, the price
       marked), the thin "!" under 20 listings, and "N used". Its hover lists what was left
       out and why (WOKEPOET-902). Loaded async from PriceVerdict, so startup JS doesn't grow. -->
  <span :class="$style.box" data-testid="price-listings">
    <svg :class="$style.icon" viewBox="0 0 16 16" aria-hidden="true"><path d="M2 4h12M2 8h12M2 12h8" /></svg>
    <template v-if="bandView">
      <span class="w-num" :class="$style.end" data-testid="price-band-low">{{ bandView.low }}</span>
      <span :class="$style.bar" data-testid="price-band" :data-low="bandView.low" :data-high="bandView.high"
        :title="barTitle"><i :class="$style.fill" :style="{ left: bandView.from + '%', width: (bandView.to - bandView.from) + '%' }" /><!--
        One tick per listing used, at its ask: instant buyouts blue, whisper listings short and grey (Guy, Dec 3).
        --><template v-if="bandView.ticks"><i v-for="(t, i) in bandView.ticks" :key="i" :class="[$style.tick, t.instant ? $style.instant : $style.whisper]" :style="{ left: t.at + '%' }" :data-tick="t.instant ? 'instant' : 'whisper'" /></template><b v-if="bandView.at != null" :class="$style.mark" :style="{ left: bandView.at + '%' }" data-testid="price-band-mark" /></span>
      <span class="w-num" :class="$style.end" data-testid="price-band-high">{{ bandView.high }}</span><img :src="bandView.coin" :class="$style.coin" :alt="bandView.alt" data-testid="price-band-coin">
      <!-- The ticks' key, counts only on the one row; its hover says which is which. -->
      <span v-if="bandView.ticks" class="w-num" :class="$style.key" data-testid="price-band-key" :title="splitText ?? undefined" tabindex="0"><span><i :class="[$style.sw, $style.instant]" />{{ funnel.instant }}</span><span><i :class="[$style.sw, $style.whisper]" />{{ funnel.used - funnel.instant }}</span></span>
    </template>
    <span v-else-if="cheapest" class="w-num" :class="$style.end" data-testid="price-cheapest" title="The cheapest listing used">{{ cheapest }}</span>
    <span v-if="few != null" :class="$style.few" data-testid="price-few" :title="fewTitle"><span class="w-thin" data-thin>!</span>{{ few }}</span>
    <span v-if="funnel.seen > 0" :class="[$style.used, { [$style.left]: parts.left }]" :title="hover" tabindex="0"
      data-testid="price-funnel-text" :data-used="funnel.used" :data-seen="funnel.seen">{{ short }}</span>
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { Insight } from './insight'
import { funnelParts, funnelShort, funnelText, funnelTitle, instantSplit, listingFunnel } from './listing-funnel'
import { fewFlag, priceBand, THIN_LISTINGS } from './price-band'
import { formatAmount, formatChaos, worthADivine } from '../ui/format'
import { exaltChaos } from '../ui/small-unit'
import { coinSrc } from '../ui/coins'

const props = defineProps<{
  insight: Insight
  divine: number | undefined
  /** Fetched listings the price check's own filters hid before the verdict. */
  narrowed?: number
  /** The verdict's price, marked on the band. */
  price: number | null
  /** "Not worth listing": no band. */
  lowValue?: boolean
  /** No account name set: the hover says your own listings may be counted. */
  accountMissing?: boolean
}>()

const funnel = computed(() => listingFunnel(props.insight, props.narrowed ?? 0))
const parts = computed(() => funnelParts(funnel.value))
const short = computed(() => funnelShort(funnel.value))
const hover = computed(() => [
  funnelText(funnel.value),
  funnelTitle(funnel.value, c => formatChaos(c, props.divine)),
  ...(props.accountMissing ? ['Your own listings may be counted. Add your account name in Settings to leave them out.'] : [])
].join('\n'))
// The band, in one unit for both ends: divines when its top is worth one, else
// the small unit (exalts in PoE 2). Same ends once rounded: no band.
const bandView = computed(() => {
  const b = priceBand(props.insight)
  if (!b || props.lowValue) return null
  const div = props.divine ? worthADivine(b.high, props.divine) : false
  const ex = exaltChaos.value
  const at = (c: number) => formatAmount(div ? c / props.divine! : ex ? c / ex : c)
  const low = at(b.low)
  const high = at(b.high)
  if (low === high) return null
  const unit = div ? 'div' : ex ? 'ex' : 'chaos'
  // The track: the cheapest to the dearest listing used.
  const min = Math.min(...props.insight.kept.map(k => k.chaos))
  const max = Math.max(...props.insight.kept.map(k => k.chaos))
  const pct = (c: number) => max > min ? Math.min(100, Math.max(0, (c - min) / (max - min) * 100)) : 50
  // A price outside the listings used (poe.ninja's, say) has no place on the track: no mark.
  const price = props.price ?? b.low
  const mark = price >= min && price <= max ? pct(price) : null
  // Ticks only when the listings used mix instant buyouts and whispers: all of one kind needs no key.
  const ticks = props.insight.kept.some(k => k.instant) && props.insight.kept.some(k => !k.instant)
    ? props.insight.kept.map(k => ({ at: pct(k.chaos), instant: Boolean(k.instant) }))
    : null
  return { low, high, from: pct(b.low), to: pct(b.high), at: mark, coin: coinSrc(unit), alt: unit === 'chaos' ? 'c' : unit, ticks }
})
const splitText = computed(() => instantSplit(funnel.value))
const barTitle = computed(() => 'What the listings used ask: the fill runs from the cheapest tenth to the dearest tenth (p10 to p90), the mark is the price' +
  (bandView.value?.ticks ? `\nEach tick is one listing used: blue an instant buyout (anyone can buy it now), grey a whisper listing. ${splitText.value}.` : ''))
// No band (under 3 listings, or all asking the same): the cheapest one used.
const cheapest = computed(() => !props.lowValue && props.insight.range ? formatChaos(props.insight.range.low, props.divine) : '')

// Few listings used: the thin "!" with the count (pick 6 B).
const few = computed(() => fewFlag(props.insight, props.lowValue))
const fewTitle = computed(() => `Thin market: only ${few.value} ${few.value === 1 ? 'listing' : 'listings'} used (under ${THIN_LISTINGS}), so one seller can move this price. Check by hand.`)
</script>

<style module>
.box { display: inline-flex; align-items: center; gap: 5px; min-width: 0; color: var(--w-dim); font-size: var(--w-fs-sm); white-space: nowrap; }
.icon { flex: none; width: calc(12px * var(--w-text-scale, 1)); height: calc(12px * var(--w-text-scale, 1)); fill: none; stroke: currentColor; stroke-width: 1.6; }
.end { color: var(--w-fg); font-weight: 600; }
/* Pick 6 B: a dark track, brown-gold fill, pale gold mark taller than the bar. */
.bar { position: relative; flex: none; width: calc(64px * var(--w-text-scale, 1)); height: 6px; background: #070605; border: 1px solid var(--w-line); }
.fill { position: absolute; top: 0; bottom: 0; background: #7a6340; pointer-events: none; }
.mark { position: absolute; top: -4px; width: 2px; height: 12px; margin-left: -1px; background: #ffe2a0; pointer-events: none; }
/* Instant buyouts against whisper listings: --w-info blue, --w-dim grey (short), as ticks on the bar and in the key. */
.tick { position: absolute; bottom: -1px; width: 2px; margin-left: -1px; pointer-events: none; }
.tick.instant { height: 8px; }
.tick.whisper { height: 5px; }
.instant { background: var(--w-info); }
.whisper { background: var(--w-dim); }
.key { display: inline-flex; gap: 5px; cursor: help; }
.key:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
.key > span { display: inline-flex; align-items: center; gap: 2px; }
.sw { display: inline-block; width: 3px; height: calc(10px * var(--w-text-scale, 1)); }
.sw.whisper { height: calc(6px * var(--w-text-scale, 1)); }
.coin { width: calc(13px * var(--w-text-scale, 1)); height: calc(13px * var(--w-text-scale, 1)); margin-left: -2px; }
.few { color: var(--w-warn); cursor: help; }
.few :global(.w-thin) { margin: 0 1px 0 0; }
.used { cursor: help; }
.left { text-decoration: underline dotted; text-decoration-color: color-mix(in srgb, var(--w-dim) 60%, transparent); text-underline-offset: 3px; }
.used:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
</style>
