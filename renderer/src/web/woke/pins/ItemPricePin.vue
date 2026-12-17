<template>
  <WItemRow :item="item" action="price-check" :class="$style.row" data-item-price-pin>
    <span class="w-trunc" :class="$style.name">{{ item.name }}</span>
    <WPrice :chaos="chaos" :divine="divine" bulk :class="$style.price" data-pin-price />
  </WItemRow>
</template>

<script setup lang="ts">
// An item dragged out of a list (drag-pin.ts): its art, name and poe.ninja
// price, kept up to date as prices reload. Hover for the item tooltip, click
// for its price check, like the row it came from.
import { computed } from 'vue'
import WItemRow from '../ui/WItemRow.vue'
import WPrice from '../ui/WPrice.vue'
import { marketFor } from '../ui/tooltip/item-tip'
import type { ItemTipRef } from '../ui/tooltip/item-tip'
import { kindOfName } from '../ui/tooltip/item-menu-logic'
import { usePoeninja } from '@/web/background/Prices'
import { usePriceText } from '../shared/price'
import type { Pin } from './pins'

const props = defineProps<{ pin: Pin }>()

const ninja = usePoeninja()
const { divine } = usePriceText()

const item = computed<ItemTipRef>(() => ({
  name: props.pin.data.name ?? props.pin.title,
  ...(props.pin.data.type ? { type: props.pin.data.type } : {}),
  ...(props.pin.data.variant ? { variant: props.pin.data.variant } : {})
}))

const chaos = computed(() => {
  // Nothing yet while the first prices load; read again each time they reload.
  if (ninja.updatedAt.value == null && ninja.initialLoading()) return null
  const m = marketFor(item.value, kindOfName(item.value.name, { type: item.value.type }))
  return m && !m.varies ? m.chaos : null
})
</script>

<style module>
.row { display: flex; align-items: center; gap: var(--w-s2); min-width: 180px; max-width: 280px; padding: 4px var(--w-pad); }
.name { flex: 1; font-family: var(--w-caps-face); }
.price { flex: none; }
</style>
