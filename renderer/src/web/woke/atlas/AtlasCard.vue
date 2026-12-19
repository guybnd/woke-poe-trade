<template>
  <div style="padding: 4px var(--w-pad) 6px;" class="flex flex-col gap-0.5">
    <!-- Threads as in the loadout (pick atlthreads A): art in its colour edge, count, name, cost with its orb. -->
    <div v-for="(t, i) in threads" :key="'t' + i" v-item-tip="threadTip(t, fmt)" class="flex items-center gap-2">
      <ThreadArt :type="t.type" />
      <span class="w-num w-dim">{{ t.count }}×</span>
      <span class="w-trunc">{{ t.type }} Thread</span>
      <WPrice v-if="t.item" class="ml-auto" :chaos="t.item.chaos * t.count" :divine="divine" />
    </div>
    <div v-for="(p, i) in lines" :key="'c' + i" class="flex items-center justify-between gap-2">
      <span v-item-tip="p.item ?? { name: p.name }" class="flex items-center gap-1 min-w-0"><WIcon :src="p.item ? ninjaIcon(p.item.type, p.item.name) ?? undefined : undefined" fallback="fas fa-coins" /><span class="w-trunc">{{ p.qty > 1 ? p.qty + '× ' : '' }}{{ p.name }}</span></span>
      <WPrice v-if="p.item" class="w-dim" :chaos="p.item.chaos * p.qty" :divine="divine" />
    </div>
    <div v-if="cost != null" class="flex items-center justify-between"><span class="w-dim">Per map</span>
      <WPrice class="w-accent" :chaos="cost" :divine="divine" /></div>
    <div v-if="strategy.device.trim()" class="w-dim text-xs whitespace-pre-wrap">{{ strategy.device.trim() }}</div>
    <div v-for="r in regexes" :key="r.text" class="flex items-center gap-1 text-xs">
      <span class="w-dim w-trunc" style="max-width: 6rem;">{{ r.name }}</span>
      <code class="w-trunc" style="font-family: var(--w-num);">{{ r.text }}</code>
      <button class="w-icon-btn" title="Copy" @click="copy(r.text)"><i :class="copied === r.text ? 'fas fa-check' : 'far fa-copy'" /></button>
    </div>
  </div>
</template>

<script setup lang="ts">
// The hideout card: what the picked strategy puts in each map, priced, and its regexes.
import { computed } from 'vue'
import { WIcon, WPrice, useCopy, vItemTip } from '../ui'
import { ninjaIcon } from '../ui/game-icons'
import { usePriceText } from '../shared/price'
import { usePriceIndex } from '../market/price-index'
import { mapCostOf, parseCostLines, priceLines, priceThreads } from './loadout'
import type { AtlasStrategy } from './strategies'
import ThreadArt from './ThreadArt.vue'
import { threadTip } from './thread-art'

const props = defineProps<{ strategy: AtlasStrategy, regexes: Array<{ name: string, text: string }> }>()

const { copied, copy } = useCopy()
const prices = usePriceIndex()
const { fmt, divine } = usePriceText(prices.snapshot)
const items = computed(() => prices.snapshot.value?.items ?? null)
const lines = computed(() => {
  const l = parseCostLines(props.strategy.scarabs)
  return items.value ? priceLines(l, items.value) : l.map(x => ({ ...x, item: null }))
})
const threads = computed(() => items.value ? priceThreads(props.strategy.threads, items.value) : props.strategy.threads.map(t => ({ ...t, item: null })))
const cost = computed(() => mapCostOf(lines.value, threads.value))
</script>
