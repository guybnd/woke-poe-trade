<template>
  <span :class="[$style.price, bulkN != null ? $style.bulk : undefined]" class="w-num">
    <template v-if="chaos == null"><span class="w-faint" :title="none" data-no-price>—</span></template>
    <template v-else-if="bulkN != null">
      1<img :src="coinSrc('div')" :class="$style.coin" alt="div"><span :class="$style.per">/</span>{{ bulkText }}
    </template>
    <template v-else>
      {{ text }}<img :src="coinSrc(coin)" :class="$style.coin" :alt="coin === 'chaos' ? 'c' : coin">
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
}>(), { divine: null, unit: 'auto', bulk: false, none: NO_PRICE, thin: false })

const useDivine = computed(() => {
  if (!props.divine || props.chaos == null || props.unit === 'chaos') return false
  return props.unit === 'div' || worthADivine(props.chaos, props.divine)
})
// PoE 2: under a divine, exalts (small-unit.ts); a forced 'chaos' means them too.
const exalt = computed(() => useDivine.value ? undefined : exaltChaos.value)
const coin = computed(() => useDivine.value ? 'div' : exalt.value ? 'ex' : 'chaos')
const text = computed(() => {
  if (props.chaos == null) return ''
  return formatAmount(useDivine.value ? props.chaos / props.divine! : exalt.value ? props.chaos / exalt.value : props.chaos)
})
// In PoE 2 "1 div / N" only under an exalt, the small unit there.
const bulkN = computed(() => props.bulk && props.unit === 'auto' && !(exalt.value && props.chaos != null && props.chaos >= exalt.value) ? bulkPerDivine(props.chaos, props.divine) : null)
const bulkText = computed(() => bulkN.value?.toLocaleString('en-US') ?? '')
</script>

<style module>
.price { display: inline-flex; align-items: center; justify-content: flex-end; gap: 3px; }
.coin { width: 16px; height: 16px; object-fit: contain; flex: none; }
.bulk { gap: 2px; }
.per { opacity: 0.6; }
</style>
