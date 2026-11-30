<template>
  <div :class="[$style.card, insight ? $style[insight.confidence] : undefined]">
    <template v-if="insight">
      <div :class="$style.eyebrow">
        <span :class="$style.badge" :title="CONFIDENCE_HINT[insight.confidence]">{{ CONFIDENCE_LABEL[insight.confidence] }}</span>
        <span>{{ unit === 'c' ? 'Chaos' : 'Divine' }} offers<template v-if="need > 1 && !insight.fewWithStock">, with stock for your {{ need }}</template></span>
        <span class="flex-1" />
        <span :class="$style.count">{{ insight.sellers }} {{ insight.sellers === 1 ? 'seller' : 'sellers' }}</span>
      </div>
      <!-- One line, the detail behind the "?" (Guy's pick A, WOKEPOET-768). Under 1 each,
           the item goes on the left at a count worth one whole currency, as the game's
           Currency Exchange shows it ("120c ⇄ 1 div"); a click flips it to the price each. -->
      <div :class="$style.value" data-goto-spot="seller-spread">
        <span :class="[$style.headline, { [$style.flip]: ratio || flipped }]" data-testid="bulk-verdict-price" :title="ratio || flipped ? 'Click to flip' : undefined" @click="onFlip">
          <template v-if="ratio"><span>{{ ratio.n }}</span><img v-if="itemIcon" :src="itemIcon" :alt="itemName" :class="$style.coin"><span v-else :class="$style.itemName" data-no-item-tip="the checked item, named in the window's heading">{{ itemName }}</span><span :class="$style.arr">⇄</span><w-price-text :text="ratio.one" /></template>
          <w-price-text v-else :text="amount(insight.fair)" />
        </span>
        <WInfo :text="detail" data-testid="bulk-verdict-info" />
      </div>
    </template>
    <div v-else :class="$style.eyebrow">
      <span :class="$style.badge">{{ loading ? '…' : 'No data' }}</span>
      <span>{{ loading ? 'Reading offers…' : 'No offers that can be filled' }}</span>
      <WInfo v-if="!loading && junk" :text="junkLine" data-testid="bulk-verdict-info" />
    </div>
  </div>
</template>

<script setup lang="ts">
import WInfo from '../ui/WInfo.vue'
import WPriceText from '../ui/WPriceText.vue'
import { computed, shallowRef, watch } from 'vue'
import type { Confidence } from './insight'
import { bulkAmount, spreadText, JUNK_OVER_NINJA } from './bulk-insight'
import type { BulkInsight } from './bulk-insight'

const props = defineProps<{
  insight: BulkInsight | null
  /** The currency of the offers: 'c' or 'div'. */
  unit: string
  need: number
  loading: boolean
  /** poe.ninja's price each, in the same currency, to compare with (WOKEPOET-479). */
  ninja?: number | null
  /** The other currency's offers, to show next to these (WOKEPOET-487). */
  other?: { unit: string, fair?: number, sellers?: number, failed?: boolean, unsearched?: boolean } | null
  /** One divine in chaos, from poe.ninja. */
  divineInChaos?: number | null
  /** Asks far over poe.ninja left out as stray notes (dropJunkAsks, WOKEPOET-768). */
  junk?: number
  /** The item checked, for its side of "120c ⇄ 1 div". */
  itemIcon?: string
  itemName?: string
}>()

// Normal case: the badge's caps come from the --w-caps-* tokens.
const CONFIDENCE_LABEL: Record<Confidence, string> = { high: 'Solid', medium: 'OK', low: 'Thin', none: 'No data' }
const CONFIDENCE_HINT: Record<Confidence, string> = {
  high: 'Several sellers ask about the same',
  medium: 'A few sellers, a bit spread out',
  low: 'Few or widely spread sellers: treat the price as a rough guess',
  none: 'No usable offers'
}

function amountIn (value: number, unit: string) {
  return `${bulkAmount(value)}${unit === 'c' ? 'c' : ' div'}`
}
function amount (value: number) {
  return amountIn(value, props.unit)
}

const spreadLine = computed(() => props.insight ? spreadText(props.insight.spread, props.insight.sellers, amount) : null)

// The other currency's price, in both currencies, and how it compares.
const otherNote = computed(() => {
  const other = props.other
  const fair = props.insight?.fair
  const rate = props.divineInChaos
  if (!other || !fair) return null
  const name = other.unit === 'c' ? 'Chaos' : 'Divine'
  if (other.failed) return `${name} offers didn't load, so this may not be the cheaper side. Click its button above to try again.`
  if (other.unsearched) return `${name} offers weren't searched yet, so this may not be the cheaper side. Click its button above to load them.`
  if (other.fair == null || other.sellers == null) return null
  const price = amountIn(other.fair, other.unit)
  if (!rate) return `${name} offers ask ${price} each`
  const otherChaos = other.unit === 'c' ? other.fair : other.fair * rate
  const shownChaos = props.unit === 'c' ? fair : fair * rate
  const conv = other.unit === 'c' ? amountIn(other.fair / rate, 'div') : amountIn(otherChaos, 'c')
  const ratio = otherChaos / shownChaos
  const gap = ratio >= 1.15
    ? (ratio >= 3 ? `${Math.round(ratio)}× as much` : `${Math.round((ratio - 1) * 100)}% more`)
    : ratio > 0.87
      ? 'about the same'
      : other.sellers < 3
        ? `cheaper, but only ${other.sellers} ${other.sellers === 1 ? 'seller' : 'sellers'}`
        : ratio <= 1 / 3
          ? `1/${Math.round(1 / ratio)} of the price`
          : `${Math.round((1 - ratio) * 100)}% cheaper`
  return `${name} offers ask ${price} each (≈ ${conv}), ${gap}`
})

// poe.ninja's price next to the live one, and how far apart they are.
const ninjaNote = computed(() => {
  const ninja = props.ninja
  const fair = props.insight?.fair
  if (!ninja || !fair) return null
  const pct = Math.round((fair / ninja - 1) * 100)
  const gap = pct === 0 ? 'the same as live' : `live is ${Math.abs(pct)}% ${pct < 0 ? 'under' : 'over'} it`
  return `poe.ninja ${amount(ninja)} each · ${gap}`
})

// The item's side first, at a count worth one whole currency, when one costs under 1.
const flipped = shallowRef(false)
watch(() => props.insight, () => { flipped.value = false })
function onFlip () {
  if (ratio.value || flipped.value) flipped.value = !flipped.value
}
const ratio = computed(() => {
  const fair = props.insight?.fair
  if (!fair || fair >= 1 || flipped.value) return null
  return { n: bulkAmount(1 / fair), one: amountIn(1, props.unit) }
})

const junkLine = computed(() => props.junk
  ? `${props.junk} ${props.junk === 1 ? 'ask' : 'asks'} over ${JUNK_OVER_NINJA}× poe.ninja left out: stray notes nobody fills`
  : null)

// Everything but the price, for the "?" (help-tip format: a lead line, then "- " bullets).
const detail = computed(() => {
  const i = props.insight
  if (!i) return ''
  const rate = props.divineInChaos
  const lead = `${amount(i.fair)} each` + (props.unit !== 'c' && rate ? ` ≈ ${bulkAmount(i.fair * rate)}c` : '')
  const lines: string[] = []
  if (props.need > 1 && !i.fewWithStock) lines.push(`For your ${props.need}: ${amount(i.fair * props.need)}`)
  if (spreadLine.value) lines.push(spreadLine.value)
  lines.push(`Sell fast: ${amount(fast.value)} each` + (amount(i.fair) !== amount(fast.value) ? `, patient: ${amount(i.fair)}` : ''))
  if (i.floor > i.low) lines.push(`One offer at ${amount(i.low)} is far under the rest: maybe worth buying`)
  if (i.lowStock) lines.push(`${i.lowStock} ${i.lowStock === 1 ? 'offer' : 'offers'} with under ${props.need} in stock left out`)
  if (i.fewWithStock && props.need > 1) lines.push(`Few offers have stock for ${props.need}, so smaller ones count too`)
  if (junkLine.value) lines.push(junkLine.value)
  if (ninjaNote.value) lines.push(ninjaNote.value)
  if (otherNote.value) lines.push(otherNote.value)
  return [lead, ...lines.map(l => `- ${l}`)].join('\n')
})

// Just under the floor. Under 10 a cut of 3% isn't a price anyone types.
const fast = computed(() => {
  const floor = props.insight?.floor ?? 0
  return floor >= 10 ? floor * 0.97 : floor
})
</script>

<style module>
.card {
  display: flex;
  flex-direction: column;
  gap: 6px;
  margin: 0 -1rem 8px;
  padding: 10px 1rem;
  border-top: 1px solid var(--w-line-soft);
  border-bottom: 1px solid var(--w-line);
  background: var(--w-pc-well, var(--w-panel-solid));
  color: var(--w-fg);
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
  font-variant-numeric: tabular-nums;
}
.eyebrow { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; min-width: 0; color: var(--w-dim); font-size: var(--w-fs-sm); line-height: calc(16px * var(--w-text-scale, 1)); }
.count { color: var(--w-dim); font-size: var(--w-fs-xs); white-space: nowrap; }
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
.value { display: flex; align-items: baseline; gap: 8px; min-width: 0; }
.headline { font-family: var(--w-num); font-size: calc(28px * var(--w-text-scale, 1)); line-height: calc(32px * var(--w-text-scale, 1)); font-weight: 600; color: var(--w-accent); white-space: nowrap; }
.flip { cursor: pointer; }
.coin { width: calc(26px * var(--w-text-scale, 1)); height: calc(26px * var(--w-text-scale, 1)); object-fit: contain; vertical-align: -5px; margin-left: 2px; }
.itemName { font-size: var(--w-fs-md); margin-left: 4px; }
.arr { margin: 0 8px; color: var(--w-dim); font-size: var(--w-fs-md); }
</style>
