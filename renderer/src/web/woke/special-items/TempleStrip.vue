<template>
  <!-- Guy's mock pick A (2026-12-03): a row per room worth naming, poe.ninja's price for a
       Chronicle with it, and a Search button that opens that room's trade search (WOKEPOET-908). -->
  <div v-if="rooms.length" :class="$style.strip" data-woke-temple data-goto-spot="temple-rooms"
    title="Open rooms: poe.ninja's price for a Chronicle with the room">
    <div v-for="r in rooms" :key="r.ref" :class="$style.room" :data-temple-room="r.name">
      <span v-item-tip="{ name: r.name, type: 'IncursionTemple', variant: 'Temple' }" :class="$style.name">{{ shortName(r.name) }}</span>
      <WPrice v-if="loaded" :chaos="r.chaos" :divine="divine" none="No poe.ninja price for this room" />
      <span v-else class="w-faint" title="Loading poe.ninja prices" data-temple-loading>…</span>
      <button v-if="r.tradeIds.length" type="button" class="w-btn w-btn--sm" :class="$style.search"
        :title="`Open the trade search for a Chronicle with ${r.name} open`" data-temple-trade
        @click="openTrade(r)">Search</button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, inject } from 'vue'
import type { ParsedItem } from '@/parser'
import { IncursionRoom } from '@/parser/ParsedItem'
import { ModifierType } from '@/parser/modifiers'
import { usePoeninja } from '@/web/background/Prices'
import { Host } from '@/web/background/IPC'
import { AppConfig } from '@/web/Config'
import type { PriceCheckWidget } from '@/web/overlay/widgets'
import type { ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { forActiveGame, tradeSitePath } from '@/web/price-check/trade/poe2-trade'
import { TEMPLE_ROOMS } from '../loot-filter/league-classes'
import WPrice from '../ui/WPrice.vue'
import { vItemTip } from '../ui/tooltip/item-tip'
import { openRooms, pricedRooms } from './temple'
import type { TempleRoom } from './temple'

const props = defineProps<{ item: ParsedItem, filters: ItemFilters }>()
const ninja = usePoeninja()
const divine = computed(() => ninja.xchgRate.value ?? null)
const showBrowser = inject<((url: string) => void) | null>('builtin-browser', null)

// Tier 3 is the usual: the mock names those rooms without it.
const shortName = (name: string) => name.replace(/ \(Tier 3\)$/, '')

const roomPrice = (name: string) => ninja.findPriceByQuery({ ns: 'ITEM', name, variant: 'Temple' })?.chaos ?? null

// Prices load in the background: nothing reads as unpriced until they have.
const loaded = computed(() => ninja.updatedAt.value != null)
const rooms = computed(() => {
  if (!loaded.value) return pricedRooms(openRooms(props.item), () => null, [])
  const all = TEMPLE_ROOMS.map(roomPrice).filter((c): c is number => c != null)
  return pricedRooms(openRooms(props.item), roomPrice, all)
})

// This Chronicle's search (league, online, area level) by this one room.
function roomLink (r: TempleRoom): string {
  const room: StatFilter = {
    tradeId: r.tradeIds,
    statRef: r.ref,
    text: r.name,
    tag: ModifierType.Pseudo,
    sources: [],
    option: { value: IncursionRoom.Open },
    disabled: false
  }
  const query = forActiveGame(createTradeRequest(props.filters, [room]))
  return `https://${getTradeEndpoint()}${tradeSitePath('search', props.filters.trade.league)}?q=${JSON.stringify(query)}`
}

function openTrade (r: TempleRoom) {
  const link = roomLink(r)
  const builtin = Host.isElectron && (AppConfig('price-check') as PriceCheckWidget).builtinBrowser
  if (builtin && showBrowser) showBrowser(link)
  else window.open(link)
}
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
.room { display: flex; align-items: center; gap: 10px; padding: 1px 0; border-bottom: 1px solid var(--w-line); }
.room:last-child { border-bottom: 0; }
.name { flex: 1; min-width: 0; cursor: default; }
.search { flex: none; color: var(--w-gold); font-family: var(--w-caps-face); }
</style>
