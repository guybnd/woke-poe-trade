<template>
  <span :class="[$style.price, bulkN != null ? $style.bulk : undefined]" class="w-num">
    <template v-if="chaos == null"><span class="w-faint" :title="none" data-no-price>—</span></template>
    <template v-else-if="bulkN != null">
      1<img :src="coinSrc('div')" :class="$style.coin" alt="div"><span :class="$style.per">/</span>{{ bulkText }}
    </template>
    <template v-else>
      {{ text }}<img :src="coinSrc(useDivine ? 'div' : small)" :class="$style.coin" :alt="useDivine ? 'div' : small === 'ex' ? 'ex' : 'c'">
    </template>
    <WThin v-if="thin && chaos != null" :title="typeof thin === 'string' ? thin : undefined" />
  </span>
</template>

<script setup lang="ts">
import { coinSrc } from '@/web/woke/ui/coins'
import { computed } from 'vue'
import WThin from './WThin.vue'
import { bulkPerDivine, formatAmount, NO_PRICE, worthADivine } from './format'
import { exaltChaos } from './small-unit'

// Shows a chaos value, switching to divines when it is worth at least one.
// Pass unit to force one, e.g. so "then" and "now" in a row use the same unit.
// Pass bulk on a one-item price: under 1c it reads "1 div / 12,000" (how many
// a divine buys). The item tooltip still gives the chaos price. Leave it off
// for totals and profits, where "1 div / N" would read as nonsense, and for
// a range unless both ends are under 1c.
const props = withDefaults(defineProps<{
  chaos: number | null | undefined
  divine?: number | null
  unit?: 'auto' | 'chaos' | 'div'
  bulk?: boolean
  // No price: a dim "—" with this reason on hover, the same on every screen.
  none?: string
  // A thin market: the shared "!" after the price (WThin); a string is its hover.
  thin?: boolean | string | null
  // PoE 2: an Exalted Orb's price in chaos. The small unit is then exalts
  // ('chaos' as `unit` means exalts too). Left out, PoE 2's poe.ninja rate
  // (small-unit.ts) is used; PoE 1 has neither.
  exalt?: number | null
}>(), { divine: null, unit: 'auto', bulk: false, none: NO_PRICE, thin: false, exalt: null })

const rate = computed(() => props.exalt ?? exaltChaos.value ?? null)
const small = computed<'chaos' | 'ex'>(() => rate.value != null && rate.value > 0 ? 'ex' : 'chaos')
// The price and the divine in the small unit.
const amount = computed(() => props.chaos == null ? null : small.value === 'ex' ? props.chaos / rate.value! : props.chaos)
const divineAmount = computed(() => !props.divine ? null : small.value === 'ex' ? props.divine / rate.value! : props.divine)

const useDivine = computed(() => {
  if (!divineAmount.value || amount.value == null || props.unit === 'chaos') return false
  return props.unit === 'div' || worthADivine(amount.value, divineAmount.value)
})
const text = computed(() => {
  if (amount.value == null) return ''
  // Thousands grouped like the rest of the app (498,837), so big prices read at a glance.
  const v = useDivine.value ? amount.value / divineAmount.value! : amount.value
  return Math.abs(v) >= 1000 ? Math.round(v).toLocaleString('en-US') : formatAmount(v)
})
const bulkN = computed(() => props.bulk && props.unit === 'auto' ? bulkPerDivine(amount.value, divineAmount.value) : null)
const bulkText = computed(() => bulkN.value?.toLocaleString('en-US') ?? '')
</script>

<style module>
.price { display: inline-flex; align-items: center; justify-content: flex-end; gap: 3px; }
.coin { width: 16px; height: 16px; object-fit: contain; flex: none; }
.bulk { gap: 2px; }
.per { opacity: 0.6; }
</style>
