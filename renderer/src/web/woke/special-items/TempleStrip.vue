<template>
  <!-- Guy's mock pick A (2026-12-03): a row per room worth naming, poe.ninja's price for a
       Chronicle with it, and a Search button that opens that room's trade search (WOKEPOET-908).
       Each row's tick box is the price check's own filter for the room (Guy, 2026-12-03: pick
       several rooms and price that exact temple): the ticked rooms are searched together. -->
  <div v-if="rooms.length" :class="$style.strip" data-woke-temple data-goto-spot="temple-rooms"
    title="Open rooms: poe.ninja's price for a Chronicle with the room. Tick the rooms to search a Chronicle with all of them.">
    <label v-if="myState" :class="[$style.room, $style.mine]" data-temple-mine
      title="Ticks every important room on this Chronicle: Tier 3 rooms, the Apex, and any lower room poe.ninja prices at twice a usual Chronicle or more. Untick to clear them.">
      <input type="checkbox" :class="$style.tick" :checked="myState === 'on'" :indeterminate="myState === 'mixed'" data-temple-mine-tick @change="tickMine">
      <span :class="$style.name"><b>My temple</b> <span class="w-faint">ticks Tier 3 rooms, the Apex and dear rooms ({{ importantCount }})</span></span>
    </label>
    <div v-for="r in rooms" :key="r.ref" :class="[$style.room, r.filter && r.filter.disabled && $style.off]" :data-temple-room="r.name">
      <input v-if="r.filter" type="checkbox" :class="$style.tick" :checked="!r.filter.disabled" data-temple-tick
        :aria-label="`Search for a Chronicle with ${r.name}`" @change="tick(r.filter)">
      <span v-else :class="$style.tick" />
      <span v-item-tip="{ name: r.name, type: 'IncursionTemple', variant: 'Temple' }" :class="$style.name">{{ shortName(r.name) }}</span>
      <WPrice v-if="loaded" :chaos="r.chaos" :divine="divine" none="No poe.ninja price for this room" />
      <span v-else class="w-faint" title="Loading poe.ninja prices" data-temple-loading>…</span>
      <button v-if="r.tradeIds.length" type="button" class="w-btn w-btn--sm" :class="$style.search"
        :title="`Open the trade search for a Chronicle with ${r.name} open`" data-temple-trade
        @click="openTrade(r)">Search</button>
    </div>
    <div v-if="tickable" :class="$style.sum" data-temple-sum>{{ summary }}</div>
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
import type { FilterOrGroup, ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { createTradeRequest } from '@/web/price-check/trade/pathofexile-trade'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { forActiveGame, tradeSitePath } from '@/web/price-check/trade/poe2-trade'
import { TEMPLE_ROOMS } from '../loot-filter/league-classes'
import WPrice from '../ui/WPrice.vue'
import { vItemTip } from '../ui/tooltip/item-tip'
import { myTempleState, openRooms, stripRooms, toggleMyTemple } from './temple'
import type { TempleRoom } from './temple'

const props = defineProps<{ item: ParsedItem, filters: ItemFilters, stats: FilterOrGroup[] }>()
const emit = defineEmits<{ (e: 'search'): void }>()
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

// A tick is the price check's own filter: its search then asks for every ticked room.
const tickable = computed(() => rooms.value.some(r => r.filter))
const ticked = computed(() => rooms.value.filter(r => r.filter && !r.filter.disabled).length)
const summary = computed(() => ticked.value === 0
  ? 'No room ticked: the price above is for any Chronicle at this area level.'
  : ticked.value === 1
    ? 'Ticked: the price above is for a Chronicle with this room.'
    : `Ticked rooms are searched together: the price above is for a Chronicle with all ${ticked.value}.`)
const myState = computed(() => myTempleState(rooms.value))
const importantCount = computed(() => rooms.value.filter(r => r.important && r.filter).length)
function tickMine () {
  toggleMyTemple(rooms.value)
  emit('search')
}
function tick (f: StatFilter) {
  f.disabled = !f.disabled
  emit('search')
}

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
.room { display: flex; align-items: center; gap: 10px; padding: 1px 0; }
.room + .room { border-top: 1px solid var(--w-line); }
.mine { cursor: pointer; }
.mine + .room { border-top-color: var(--w-line-strong); }
.mine b { font-weight: 600; }
.tick { flex: none; width: 13px; height: 13px; margin: 0; accent-color: var(--w-gold); cursor: pointer; }
.off .name { color: var(--w-dim); }
.sum { margin-top: 3px; padding-top: 4px; border-top: 1px solid var(--w-line-strong); color: var(--w-dim); }
.name { flex: 1; min-width: 0; cursor: default; }
.search { flex: none; color: var(--w-gold); font-family: var(--w-caps-face); }
</style>
