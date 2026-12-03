<template>
  <!-- woke: under the verdict, the band bar (WOKEPOET-906, Guy's pick 6 B) and the listing
     funnel (WOKEPOET-902, pick 2 A): one dim line, the left-out part underlined, its hover
     lists each reason and ask. Loaded async from PriceVerdict, so startup JS doesn't grow;
     What's new's Show me spot is PriceVerdict's room around it, drawn without waiting for this chunk. -->
  <div>
    <!-- woke: the band bar under the price (WOKEPOET-906, Guy's pick 6 B): the track runs from
         the cheapest to the dearest listing used, the fill from the cheapest tenth to the
         dearest tenth (p10 to p90), the marker at the verdict's price. -->
    <!-- The few-listings "!" shows without a band too: 1-2 listings, or asks all the same, are the thinnest cases. -->
    <div v-if="bandView || few != null" ref="boxEl" :class="$style.bandBox">
      <div v-if="bandView" :class="$style.bar" data-testid="price-band" :data-low="bandView.low" :data-high="bandView.high"
        :title="barTitle"><i :class="$style.fill" :style="{ left: bandView.from + '%', width: (bandView.to - bandView.from) + '%' }" /><!--
        One tick per listing used, at its ask: instant buyouts blue, whisper listings short and grey (Guy, Dec 3).
        --><template v-if="bandView.ticks"><i v-for="(t, i) in bandView.ticks" :key="i" :class="[$style.tick, t.instant ? $style.instant : $style.whisper]" :style="{ left: t.at + '%' }" :data-tick="t.instant ? 'instant' : 'whisper'" /></template><b v-if="bandView.at != null" :class="$style.mark" :style="{ left: bandView.at + '%' }" data-testid="price-band-mark" /></div>
      <div ref="textEl" :class="$style.bandText" class="w-num"><template v-if="bandView"><span data-testid="price-band-text">{{ bandView.low }} · {{ bandView.high }}</span><img :src="bandView.coin" :class="$style.bandCoin" :alt="bandView.alt"></template><span v-if="few != null" :class="$style.few" data-testid="price-few" :title="fewTitle"><span class="w-thin" data-thin>!</span> {{ few }} {{ few === 1 ? 'listing' : 'listings' }}</span><span v-if="bandView?.ticks && keyFit !== 'none'" :class="$style.key" data-testid="price-band-key" :data-fit="keyFit" :title="splitText ?? undefined" tabindex="0"><span><i :class="[$style.sw, $style.instant]" />{{ funnel.instant }}<template v-if="keyFit === 'full'"> instant</template></span><span><i :class="[$style.sw, $style.whisper]" />{{ funnel.used - funnel.instant }}<template v-if="keyFit === 'full'"> whisper</template></span></span></div>
    </div>
    <div v-if="funnel.seen > 0" :class="$style.funnel" data-testid="price-funnel">
      <span data-testid="price-funnel-text" :data-used="funnel.used" :data-seen="funnel.seen">{{ parts.used }}<template v-if="parts.left"> · <span
        :class="$style.left" :title="hover" tabindex="0" data-testid="price-funnel-left">{{ parts.left }}</span> left out</template></span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import type { Insight } from './insight'
import { funnelParts, funnelTitle, instantSplit, listingFunnel } from './listing-funnel'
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
}>()

const funnel = computed(() => listingFunnel(props.insight, props.narrowed ?? 0))
const parts = computed(() => funnelParts(funnel.value))
const hover = computed(() => funnelTitle(funnel.value, c => formatChaos(c, props.divine)))
// The band under the price, in one unit for both ends: divines when its top is
// worth one, else the small unit (exalts in PoE 2). Same ends once rounded: no band.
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
const barTitle = computed(() => 'What the listings used ask: the fill runs from the cheapest tenth to the dearest tenth (p10 to p90), the mark is the price above' +
  (bandView.value?.ticks ? `\nEach tick is one listing used: blue an instant buyout (anyone can buy it now), grey a whisper listing. ${splitText.value}.` : ''))

// Few listings used: the thin "!" with the count (pick 6 B).
const few = computed(() => fewFlag(props.insight, props.lowValue))
const fewTitle = computed(() => `Thin market: only ${few.value} ${few.value === 1 ? 'listing' : 'listings'} used (under ${THIN_LISTINGS}), so one seller can move this price. Check by hand.`)
// The key must fit the band's one line (the room has a fixed height): words first,
// then counts only, then none (the bar's hover still has the split).
const keyFit = ref<'full' | 'short' | 'none'>('full')
const boxEl = ref<HTMLElement>()
const textEl = ref<HTMLElement>()
const over = () => !!textEl.value && textEl.value.scrollWidth > textEl.value.clientWidth + 0.5
async function fitKey () {
  keyFit.value = 'full'
  await nextTick()
  if (!over()) return
  keyFit.value = 'short'
  await nextTick()
  if (over()) keyFit.value = 'none'
}
// Measured against the box, whose width is the panel's, so the key's own size never re-triggers it.
let ro: ResizeObserver | undefined
watch(boxEl, el => {
  ro?.disconnect()
  if (el && typeof ResizeObserver !== 'undefined') { ro = new ResizeObserver(() => { fitKey().catch(() => {}) }); ro.observe(el) }
})
watch(() => [bandView.value?.ticks?.length, bandView.value?.low, bandView.value?.high, few.value, funnel.value.instant], () => { fitKey().catch(() => {}) })
onBeforeUnmount(() => ro?.disconnect())
</script>

<style module>
.funnel { padding: 0 calc(1rem - 4px) 3px 1rem; line-height: calc(14px * var(--w-text-scale, 1)); font-family: var(--w-body); font-size: var(--w-fs-xs); color: var(--w-dim); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.left { text-decoration: underline; text-decoration-color: color-mix(in srgb, var(--w-dim) 60%, transparent); text-underline-offset: 2px; cursor: help; }
/* Pick 6 B: an 8px bar (dark track, brown-gold fill, pale gold mark taller than the bar). */
.bandBox { display: flex; flex-direction: column; align-items: flex-start; gap: 2px; padding: 2px calc(1rem - 4px) 3px 1rem; }
.bar { position: relative; box-sizing: border-box; width: 100%; max-width: calc(260px - 2rem + 4px); height: 8px; margin: 3px 0; background: #070605; border: 1px solid var(--w-line); }
.fill { position: absolute; top: 0; bottom: 0; background: #7a6340; pointer-events: none; }
.mark { position: absolute; top: -4px; width: 2px; height: 14px; margin-left: -1px; background: #ffe2a0; pointer-events: none; }
.bandText { display: inline-flex; align-items: center; gap: 3px; max-width: 100%; overflow: hidden; height: calc(14px * var(--w-text-scale, 1)); font-size: var(--w-fs-xs); color: var(--w-dim); white-space: nowrap; }
.bandText > * { flex-shrink: 0; }
.bandCoin { width: calc(12px * var(--w-text-scale, 1)); height: calc(12px * var(--w-text-scale, 1)); }
.few { color: var(--w-warn); font-size: var(--w-fs-xs); cursor: help; }
.bandCoin + .few { margin-left: 8px; }
.left:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
.few :global(.w-thin) { margin-left: 0; }
/* Instant buyouts against whisper listings: --w-info blue, --w-dim grey (short), as ticks on the bar and in the key. */
.tick { position: absolute; bottom: -1px; width: 2px; margin-left: -1px; pointer-events: none; }
.tick.instant { height: 10px; }
.tick.whisper { height: 6px; }
.instant { background: var(--w-info); }
.whisper { background: var(--w-dim); }
.key { display: inline-flex; gap: 8px; margin-left: 8px; cursor: help; }
.key[data-fit="short"] { gap: 5px; }
.key:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
.key > span { display: inline-flex; align-items: center; gap: 3px; }
.sw { display: inline-block; width: 3px; height: calc(10px * var(--w-text-scale, 1)); }
.sw.whisper { height: calc(6px * var(--w-text-scale, 1)); }
.bandCoin + .key, .few + .key { margin-left: 8px; }
</style>
