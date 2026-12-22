<template>
  <span :class="[$style.price, bulkN != null ? $style.bulk : undefined]" class="w-num" data-price @contextmenu="onMenu">
    <template v-if="chaos == null"><span class="w-faint" :title="none" data-no-price>—</span></template>
    <template v-else-if="bulkN != null">
      1<img :src="coinSrc('div')" :class="$style.coin" alt="div"><span :class="$style.per">/</span>{{ bulkN.toLocaleString('en-US') }}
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
import { bulkPerDivine, formatAmount, groupAmount, NO_PRICE, worthADivine } from './format'
import { divineChaos, exaltChaos, mixedExalt, priceUnit } from './small-unit'
import { offerPriceMenu } from './layer'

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

// Chaos picked: no exalts, even where a window passes its own rate.
// Chaos picked in PoE 2: an amount under 1c in exalts (mixedExalt), not in a column.
const rate = computed(() => priceUnit.value === 'chaos' ? (props.unit === 'auto' ? mixedExalt(props.chaos, props.exalt) ?? null : null) : props.exalt || exaltChaos.value)
const small = computed<'chaos' | 'ex'>(() => (rate.value ?? 0) > 0 ? 'ex' : 'chaos')
// The price and the divine in the small unit.
const amount = computed(() => props.chaos == null ? null : small.value === 'ex' ? props.chaos / rate.value! : props.chaos)
// Divines picked: every price reads in divines. Either way poe.ninja's rate
// stands in when none is passed, so a price worth a divine or more reads in
// divines on every screen (Guy 2026-12-22), not "25,298 ex".
const allDiv = computed(() => priceUnit.value === 'div' && !!(props.divine || divineChaos.value))
const divine = computed(() => props.divine || divineChaos.value || null)
const divineAmount = computed(() => !divine.value ? null : small.value === 'ex' ? divine.value / rate.value! : divine.value)

const useDivine = computed(() => {
  if (!divineAmount.value || amount.value == null) return false
  if (allDiv.value) return true
  if (props.unit === 'chaos') return false
  return props.unit === 'div' || worthADivine(amount.value, divineAmount.value)
})
const text = computed(() => {
  if (amount.value == null) return ''
  // Thousands grouped like the rest of the app (498,837), so big prices read at a glance.
  return groupAmount(formatAmount(useDivine.value ? amount.value / divineAmount.value! : amount.value))
})
const bulkN = computed(() => props.bulk && props.unit === 'auto' ? bulkPerDivine(amount.value, divineAmount.value) : null)
// Right-click on a price: the unit switch (price-unit-menu.ts), in this
// window's own menu if the row has one, else on its own.
function onMenu (e: MouseEvent) { offerPriceMenu(e) }
</script>

<style module>
.price { display: inline-flex; align-items: center; justify-content: flex-end; gap: 3px; }
.coin { width: 16px; height: 16px; object-fit: contain; flex: none; }
.bulk { gap: 2px; }
.per { opacity: 0.6; }
</style>
