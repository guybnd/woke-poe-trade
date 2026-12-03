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
      <template v-if="!deal.reward.unpriced">
        <WPrice v-if="loaded" :chaos="value.reward" :divine="divine" :none="`No poe.ninja price for ${deal.reward.name}`" />
        <span v-else class="w-faint" title="Loading poe.ninja prices" data-ultimatum-loading>…</span>
      </template>
    </div>
    <div :class="$style.row" data-ultimatum-sacrifice>
      <span :class="$style.label">Sacrifice</span>
      <span :class="$style.what">
        <span v-if="deal.sacrifice.count > 1" class="w-num">{{ deal.sacrifice.count }}×</span>
        <span v-if="deal.sacrifice.unpriced">{{ deal.sacrifice.name }}</span>
        <span v-else v-item-tip="{ name: deal.sacrifice.name }">{{ deal.sacrifice.name }}</span>
      </span>
      <template v-if="!deal.sacrifice.unpriced">
        <WPrice v-if="loaded" :chaos="value.sacrifice" :divine="divine" :none="`No poe.ninja price for ${deal.sacrifice.name}`" />
        <span v-else class="w-faint" title="Loading poe.ninja prices" data-ultimatum-loading>…</span>
      </template>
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
import { readUltimatum, unitPrice, valueDeal } from './ultimatum'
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

const unit = (part: DealPart) => unitPrice(part, cheapest)
// Prices load in the background: nothing reads as unpriced until they have.
const loaded = computed(() => ninja.updatedAt.value != null)

const own = computed(() => loaded.value ? cheapest('ITEM', 'Inscribed Ultimatum') : null)

const value = computed(() => valueDeal(deal.value!, loaded.value ? unit : () => null, own.value))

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
