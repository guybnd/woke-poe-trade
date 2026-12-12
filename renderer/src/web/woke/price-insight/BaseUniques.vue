<template>
  <!-- woke: the uniques this normal, magic or rare base can become (Guy, 12 Dec, pick A):
       the priciest two with their poe.ninja price, each with its own tooltip, then "+N more",
       whose hover is the base's tooltip listing every unique, priced. PoE 1 and PoE 2. -->
  <div v-if="chips.length" :class="$style.line" data-base-uniques data-goto-spot="base-uniques">
    <span v-item-tip="{ name: base }" :class="$style.head" data-base-uniques-head>Can be</span>
    <span v-for="c in chips.slice(0, SHOWN)" :key="c.refName" v-item-tip="{ name: c.refName }" :class="$style.chip" data-base-unique :data-unique="c.refName">
      <span :class="$style.name">{{ c.name }}</span>
      <b v-if="c.chaos != null" :class="$style.price" :title="c.est ? 'An estimate: poe.ninja has no price for it in this league yet' : undefined"><template v-if="c.est">~</template><w-price :chaos="c.chaos" :divine="xchgRate" /></b>
      <span v-else-if="c.varies" :class="$style.none" title="Its price depends on its rolls: hover for the details">price varies</span>
      <span v-else :class="$style.none" title="poe.ninja has no price for it yet">no price yet</span>
    </span>
    <span v-if="chips.length > SHOWN" v-item-tip="{ name: base }" :class="$style.more" data-base-uniques-more>+{{ chips.length - SHOWN }} more</span>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { ParsedItem } from '@/parser'
import { ITEMS_ITERATOR } from '@/assets/data'
import { usePoeninja } from '@/web/background/Prices'
import { WPrice, vItemTip } from '../ui'
import { usePrice } from '../shared/price'
import { baseUniqueChips, checksBase, SHOWN } from './base-uniques'

const props = defineProps<{ item: ParsedItem }>()
const { xchgRate, updatedAt } = usePoeninja()
const price = usePrice()

const base = computed(() => props.item.info.refName)
// This base's uniques, read from the item data for this base alone: the
// whole unique index (shared/uniques-on-base.ts) stays unbuilt until
// something needs it, which keeps the price check's memory as it was.
const onBase = computed(() => {
  if (!checksBase(props.item)) return []
  const out: Array<{ refName: string, name: string }> = []
  for (const u of ITEMS_ITERATOR(`"unique":{"base":${JSON.stringify(base.value)}`)) {
    if (u.namespace === 'UNIQUE' && u.unique?.base === base.value && !out.some(o => o.refName === u.refName)) out.push({ refName: u.refName, name: u.name })
  }
  return out
})
const chips = computed(() => {
  // The price lookups read no ref: this follows each poe.ninja load.
  if (!onBase.value.length || updatedAt.value === undefined) return []
  const names = new Map(onBase.value.map(u => [u.refName, u.name]))
  return baseUniqueChips(
    [...names.keys()],
    name => {
      // A rolled unique (Watcher's Eye) has no one price to show.
      if (price.isVariable(name)) return { chaos: null, varies: true }
      const found = price.priceOf(name, { ns: 'UNIQUE' })
      return found ? { chaos: found.chaos, est: found.row.est != null } : null
    },
    name => names.get(name) ?? name)
})
</script>

<style lang="postcss" module>
.line {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  font-size: calc(12.5px * var(--w-text-scale, 1));
  font-variant-numeric: tabular-nums;
  cursor: default;
}
.head {
  font-family: var(--w-head);
  letter-spacing: var(--w-head-track);
  font-size: calc(12px * var(--w-text-scale, 1));
  color: var(--w-dim);
  margin-right: 2px;
}
.chip {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  white-space: nowrap;
  padding: 1px 7px;
  border: 1px solid var(--w-chip-line);
  border-radius: var(--w-radius-sm);
  background: var(--w-chip-ground);
  min-width: 0;
}
.chip:hover, .more:hover { border-color: var(--w-frame-hi); }
.name { color: var(--w-r-unique); overflow: hidden; text-overflow: ellipsis; }
.price {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  font-weight: 600;
  font-size: calc(12px * var(--w-text-scale, 1));
  color: var(--w-gold);
  & img { width: calc(14px * var(--w-text-scale, 1)); height: calc(14px * var(--w-text-scale, 1)); }
}
.none { color: var(--w-dim); font-size: calc(11.5px * var(--w-text-scale, 1)); }
.more {
  white-space: nowrap;
  padding: 1px 7px;
  border: 1px solid transparent;
  border-radius: var(--w-radius-sm);
  color: var(--w-accent);
}
</style>
