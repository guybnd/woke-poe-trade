<template>
  <!-- Guy's mock pick A (2026-12-03): a row per room worth naming, poe.ninja's price for a
       Chronicle with it, and a Search button that opens that room's trade search (WOKEPOET-908).
       Each row's tick box is the price check's own filter for the room (Guy, 2026-12-03: pick
       several rooms and price that exact temple): the ticked rooms are searched together. -->
  <div v-if="rooms.length" :class="$style.strip" data-woke-temple data-goto-spot="temple-rooms"
    title="Open rooms: poe.ninja's price for a Chronicle with the room. Tick the rooms to search a Chronicle with all of them.">
    <!-- Pick A (2026-12-19): the rule in the hover, the rooms it ticks in the round badge. -->
    <label v-if="myState" :class="[$style.room, $style.mine]" data-temple-mine
      :title="`My temple ticks Tier 3 rooms, the Apex and any room poe.ninja prices at twice a usual Chronicle or more (${importantCount} here). Untick to clear them.`">
      <input type="checkbox" :class="$style.tick" :checked="myState === 'on'" :indeterminate="myState === 'mixed'" data-temple-mine-tick @change="tickMine">
      <span :class="$style.name"><b>My temple</b></span>
      <span class="w-count" data-temple-mine-count>{{ importantCount }}</span>
    </label>
    <div v-for="r in rooms" :key="r.ref" :class="[$style.room, r.filter && r.filter.disabled && $style.off]" :data-temple-room="r.name">
      <input v-if="r.filter" type="checkbox" :class="$style.tick" :checked="!r.filter.disabled" data-temple-tick
        :aria-label="`Search for a Chronicle with ${r.name}`" @change="tick(r)">
      <span v-else :class="[$style.tick, $style.none]" data-temple-no-tick
        title="Left out of the price check's search: it hardly changes a Chronicle's price. The search icon looks for it alone.">–</span>
      <span v-item-tip="{ name: r.name, type: 'IncursionTemple', variant: 'Temple' }" :class="$style.name">{{ shortName(r.name) }}</span>
      <WPrice v-if="loaded" :chaos="r.chaos" :divine="divine" none="No poe.ninja price for this room" />
      <span v-else :class="$style.sk" title="Loading poe.ninja prices" aria-label="Loading" data-temple-loading />
      <!-- One magnifier: this room alone. The ticked rooms together are the button below. -->
      <button v-if="r.tradeIds.length" type="button" :class="$style.ico" data-temple-trade
        :title="`Trade search: a Chronicle with ${shortName(r.name)} open`" :aria-label="`Trade search for ${r.name}`"
        @click="openTrade([r])"><i class="fas fa-search" aria-hidden="true" /></button>
    </div>
    <div v-if="tickable" :class="$style.foot" data-temple-sum>
      <WButton size="sm" icon="fas fa-layer-group" data-temple-search-ticked :disabled="!ticked.length" :title="tickedTitle"
        @click="openTrade(ticked)">Search all ticked</WButton>
      <span class="w-count" :title="summary" data-temple-ticked-count>{{ ticked.length }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, inject, onBeforeUnmount, ref, watch, watchEffect } from 'vue'
import type { ParsedItem } from '@/parser'
import { usePoeninja } from '@/web/background/Prices'
import { Host } from '@/web/background/IPC'
import { AppConfig } from '@/web/Config'
import type { PriceCheckWidget } from '@/web/overlay/widgets'
import type { FilterOrGroup, ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { forActiveGame } from '@/web/price-check/trade/poe2-trade'
import { TEMPLE_ROOMS } from '../loot-filter/league-classes'
import { tradeSearchUrl } from '../shared/trade-url'
import WPrice from '../ui/WPrice.vue'
import WButton from '../ui/WButton.vue'
import { vItemTip } from '../ui/tooltip/item-tip'
import { TICK_SEARCH_MS, debounce, myTempleCount, myTempleState, openRooms, roomStat, markStripRooms, stripRooms, tickMyTemple, tickedRooms, toggleMyTemple } from './temple'
import type { StripRoom, TempleRoom } from './temple'

const props = defineProps<{ item: ParsedItem, filters: ItemFilters, stats: FilterOrGroup[] }>()
// The price check's own search, after a stat change (CheckedItem.vue).
const search = inject<() => void>('price-check-search', () => {})
const ninja = usePoeninja()
const divine = computed(() => ninja.xchgRate.value ?? null)
const showBrowser = inject<((url: string) => void) | null>('builtin-browser', null)

// Tier 3 is the usual: the mock names those rooms without it.
const shortName = (name: string) => name.replace(/ \(Tier 3\)$/, '')

const roomPrice = (name: string) => ninja.findPriceByQuery({ ns: 'ITEM', name, variant: 'Temple' })?.chaos ?? null

// Prices load in the background: nothing reads as unpriced until they have.
const loaded = computed(() => ninja.updatedAt.value != null)
const roomFilters = computed(() => props.stats.filter((f): f is StatFilter => !f.group && f.statRef.startsWith('Has Room: ')))
const rooms = computed(() => {
  if (!loaded.value) return stripRooms(openRooms(props.item), () => null, [], roomFilters.value)
  const all = TEMPLE_ROOMS.map(roomPrice).filter((c): c is number => c != null)
  return stripRooms(openRooms(props.item), roomPrice, all, roomFilters.value)
})

// The rooms ticked here leave the stat rows (CheckedItem.vue's rowStats), only while the strip is up.
watchEffect(() => { markStripRooms(rooms.value) })

// A tick is the price check's own filter: its search then asks for every ticked room.
// Ticks in a row are one search (TICK_SEARCH_MS after the last).
const searchSoon = debounce(() => search(), TICK_SEARCH_MS)
onBeforeUnmount(() => {
  searchSoon.cancel()
  markStripRooms(rooms.value, false)
})
const tickable = computed(() => rooms.value.some(r => r.filter))
const ticked = computed(() => tickedRooms(rooms.value))
// The count badge's hover: what the price check's own search asks for.
const summary = computed(() => ticked.value.length === 0
  ? 'No room ticked: the search asks for any Chronicle at this area level.'
  : ticked.value.length === 1
    ? 'Ticked: the search asks for a Chronicle with this room.'
    : `Ticked rooms are searched together: the search asks for a Chronicle with all ${ticked.value.length}.`)
const tickedTitle = computed(() => ticked.value.length === 0
  ? 'Tick rooms to search a Chronicle with all of them'
  : ticked.value.length === 1
    ? `Trade search: a Chronicle with ${shortName(ticked.value[0].name)} open`
    : `Trade search: a Chronicle with all ${ticked.value.length} ticked rooms open`)
const myState = computed(() => myTempleState(rooms.value))
const importantCount = computed(() => myTempleCount(rooms.value))
// On, My temple keeps every important room ticked as the set grows (poe.ninja's prices
// load and list a pricey lower room); a room unticked by hand turns it off.
const mineOn = ref(false)
function tickMine () {
  mineOn.value = toggleMyTemple(rooms.value) === 'on'
  searchSoon()
}
function tick (r: StripRoom) {
  const f = r.filter!
  f.disabled = !f.disabled
  if (r.important && f.disabled) mineOn.value = false
  searchSoon()
}
// The strip stays up from one Chronicle to the next (the price check keeps its item view):
// My temple and a tick's pending search belong to the item they were made on.
watch(() => props.item, () => {
  mineOn.value = false
  searchSoon.cancel()
})
watch(() => rooms.value.filter(r => r.important && r.filter).map(r => r.ref).join('|'), () => {
  if (mineOn.value && tickMyTemple(rooms.value)) searchSoon()
})

// This Chronicle's search (league, online, area level) by these rooms.
function roomsLink (rs: TempleRoom[]): string {
  const query = forActiveGame(createTradeRequest(props.filters, rs.map(roomStat)))
  return tradeSearchUrl(props.filters.trade.league, query, { host: getTradeEndpoint() })
}

function openTrade (rs: TempleRoom[]) {
  const link = roomsLink(rs)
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
.room { display: flex; align-items: center; gap: 10px; padding: 1px 0; }
.room + .room { border-top: 1px solid var(--w-line); }
.mine { cursor: pointer; }
.mine + .room { border-top-color: var(--w-line-strong); }
.mine b { font-weight: 600; }
.none { text-align: center; color: var(--w-dim); cursor: help; }
.tick { flex: none; width: 13px; height: 13px; margin: 0; accent-color: var(--w-gold); cursor: pointer; }
.off .name { color: var(--w-dim); }
/* Under the list: Search all ticked, the ticked count beside it. */
.foot { display: flex; align-items: center; gap: 2px; margin-top: 3px; padding-top: 5px; border-top: 1px solid var(--w-line-strong); }
/* A loading price: a short shimmer bar where the price lands (WSkeleton's look). */
.sk {
  flex: none; width: 30px; height: 10px; border-radius: var(--w-r-sm);
  position: relative; overflow: hidden; background: var(--w-panel-2);
}
/* The sweep moves on its own layer (transform), so the bar isn't repainted
   every frame: a 4x-wide strip of 2x-wide gradient tiles slides one tile. */
.sk::after {
  content: ''; position: absolute; top: 0; bottom: 0; left: 0; width: 400%;
  background: linear-gradient(90deg, var(--w-panel-2), var(--w-panel-3), var(--w-panel-2)) 0 0 / 50% 100% repeat-x;
  animation: shimmer 1.4s linear infinite;
}
@keyframes shimmer { from { transform: translateX(-50%); } to { transform: none; } }
@media (prefers-reduced-motion: reduce) { .sk::after { animation: none; transform: translateX(-50%); } }
.name { flex: 1; min-width: 0; cursor: default; }
.ico { flex: none; width: 22px; height: 20px; display: inline-grid; place-items: center; border-radius: var(--w-r-sm); color: var(--w-gold); font-size: var(--w-fs-xs); }
.ico:hover { background: var(--w-hover, rgba(255, 255, 255, .08)); }
</style>
