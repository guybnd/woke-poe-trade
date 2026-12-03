<template>
  <!-- Guy's mock pick A (2026-12-03): reward, sacrifice and the net in three rows (WOKEPOET-907). -->
  <div v-if="deal" :class="$style.strip" data-woke-ultimatum data-goto-spot="ultimatum-deal">
    <div :class="$style.row" data-ultimatum-reward>
      <span :class="$style.label">Reward</span>
      <span :class="$style.what">
        <span v-if="deal.reward.count > 1" class="w-num">{{ deal.reward.count }}×</span>
        <span v-if="deal.reward.unpriced">{{ deal.reward.name }}</span>
        <span v-else v-item-tip="{ name: deal.reward.name }">{{ deal.reward.name }}</span>
      </span>
      <WPrice v-if="!deal.reward.unpriced" :chaos="value.reward" :divine="divine" :none="`No poe.ninja price for ${deal.reward.name}`" />
    </div>
    <div :class="$style.row" data-ultimatum-sacrifice>
      <span :class="$style.label">Sacrifice</span>
      <span :class="$style.what">
        <span v-if="deal.sacrifice.count > 1" class="w-num">{{ deal.sacrifice.count }}×</span>
        <span v-if="deal.sacrifice.unpriced">{{ deal.sacrifice.name }}</span>
        <span v-else v-item-tip="{ name: deal.sacrifice.name }">{{ deal.sacrifice.name }}</span>
      </span>
      <WPrice v-if="!deal.sacrifice.unpriced" :chaos="value.sacrifice" :divine="divine" :none="`No poe.ninja price for ${deal.sacrifice.name}`" />
    </div>
    <div v-if="value.verdict" :class="[$style.row, $style.net]" :title="verdictTitle">
      <b :class="value.verdict === 'run' ? 'w-up' : 'w-down'" data-ultimatum-verdict>{{ value.verdict === 'run' ? 'Worth running' : 'Not worth it' }}</b>
      <span v-if="own != null" class="w-dim" :class="$style.what" data-ultimatum-own>sells for <WPrice :chaos="own" :divine="divine" /></span>
      <span v-else :class="$style.what" />
      <b :class="value.profit! >= 0 ? 'w-up' : 'w-down'" data-ultimatum-net><WPriceText :text="signed(value.profit!)" /></b>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { ParsedItem } from '@/parser'
import { usePoeninja } from '@/web/background/Prices'
import WPrice from '../ui/WPrice.vue'
import WPriceText from '../ui/WPriceText.vue'
import { formatChaos, formatSigned } from '../ui/format'
import { vItemTip } from '../ui/tooltip/item-tip'
import { readUltimatum, valueDeal } from './ultimatum'
import type { DealPart, PriceNs } from './ultimatum'

const props = defineProps<{ item: ParsedItem }>()
const ninja = usePoeninja()
const divine = computed(() => ninja.xchgRate.value ?? null)

const deal = computed(() => readUltimatum(props.item.rawText))

// The cheapest of an item's poe.ninja rows (a unique has one per base or
// link); currency and cards have one row and no variant.
function cheapest (ns: PriceNs, name: string): number | null {
  const rows = ninja.findPricesByName(ns, name)
  if (rows.length) return Math.min(...rows.map(r => r.chaos))
  return ninja.findPriceByQuery({ ns, name, variant: undefined })?.chaos ?? null
}

const ALL_NS: PriceNs[] = ['UNIQUE', 'DIVINATION_CARD', 'ITEM']
function unit (part: DealPart): number | null {
  for (const ns of part.ns ? [part.ns] : ALL_NS) {
    const chaos = cheapest(ns, part.name)
    if (chaos != null) return chaos
  }
  return null
}

const own = computed(() => {
  // Prices load in the background: read again when they arrive.
  return ninja.updatedAt.value == null ? null : cheapest('ITEM', 'Inscribed Ultimatum')
})

const value = computed(() => {
  const loaded = ninja.updatedAt.value != null
  return valueDeal(deal.value!, loaded ? unit : () => null, own.value)
})

const signed = (chaos: number) => formatSigned(chaos, x => formatChaos(x, divine.value))

const verdictTitle = computed(() => {
  const against = own.value != null ? 'selling this Ultimatum' : 'nothing (poe.ninja has no price for the Ultimatum itself)'
  return `Reward less sacrifice, against ${against}. The trial's risk isn't counted.`
})
</script>

<style module>
.strip {
  display: flex;
  flex-direction: column;
  gap: 1px;
  padding: 6px 8px;
  border-radius: var(--w-r-md);
  border: 1px solid var(--w-line-strong);
  background: var(--w-panel);
  color: var(--w-fg);
  font-family: var(--w-body);
  font-size: var(--w-fs-sm);
}
.row { display: flex; align-items: baseline; gap: 8px; padding: 1px 0; border-bottom: 1px solid var(--w-line); }
.row:last-child { border-bottom: 0; }
.label { flex: none; min-width: 5.5em; color: var(--w-dim); font-family: var(--w-caps-face); }
.what { flex: 1; min-width: 0; display: inline-flex; align-items: baseline; gap: 4px; }
.net { font-size: var(--w-fs-md); }
</style>
