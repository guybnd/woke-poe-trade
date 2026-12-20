// A Chronicle of Atzoatl's open rooms with each room's usual price
// (WOKEPOET-908). poe.ninja prices Chronicles by room (its IncursionTemple
// page, variant "Temple"), so no trade search runs for them: a room's button
// opens its trade search only when clicked.
import { IncursionRoom } from '@/parser/ParsedItem'
import type { ParsedItem } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import type { StatFilter } from '@/web/price-check/filters/interfaces'

export interface TempleRoom {
  /** As the copy shows it (3.30's new names: "Cradle of Creation (Tier 3)"). */
  name: string
  /** The stat it searches by ("Has Room: Throne of Atziri (Tier 3)"). */
  ref: string
  tier: number | null
  tradeIds: string[]
}

export interface PricedRoom extends TempleRoom {
  chaos: number | null
}

const ROOM = 'Has Room: '
// The boss room has no tier, but it's what a Temple is run for.
const APEX = 'Apex of Atzoatl'

/** The rooms you can walk into: "Open Rooms:" in the copy. */
export function openRooms (item: Pick<ParsedItem, 'newMods'>): TempleRoom[] {
  const out: TempleRoom[] = []
  for (const mod of item.newMods) {
    for (const s of mod.stats) {
      if (!s.stat.ref.startsWith(ROOM) || s.roll?.value !== IncursionRoom.Open) continue
      const name = s.translation.string
      const tier = /\(Tier (\d)\)$/.exec(name)
      out.push({
        name,
        ref: s.stat.ref,
        tier: tier ? Number(tier[1]) : null,
        tradeIds: s.stat.trade.ids.pseudo ?? []
      })
    }
  }
  return out
}

function median (values: number[]): number | null {
  if (!values.length) return null
  const v = [...values].sort((a, b) => a - b)
  const mid = Math.floor(v.length / 2)
  return v.length % 2 ? v[mid] : (v[mid - 1] + v[mid]) / 2
}

/**
 * The rooms worth listing, priciest first: every Tier 3 room and the Apex,
 * and a lower room only when poe.ninja prices it at twice the usual
 * Chronicle or more (`allPrices`: every room on poe.ninja's page, whose
 * median is what any Chronicle sells for).
 */
export function pricedRooms (rooms: TempleRoom[], price: (name: string) => number | null, allPrices: number[]): PricedRoom[] {
  const floor = median(allPrices)
  return rooms
    .map(r => ({ ...r, chaos: price(r.name) }))
    .filter(r => r.tier === 3 || r.name === APEX || (floor != null && r.chaos != null && r.chaos >= floor * 2))
    .sort((a, b) => (b.chaos ?? -1) - (a.chaos ?? -1))
}

/** A room's search filter as the price check made it (pseudo/atzoatl-rules.ts keeps the rooms worth a search). */
export interface RoomFilter { statRef: string, tradeId: string[], disabled: boolean, hidden?: string, option?: { value: unknown } }

export interface StripRoom<F extends RoomFilter = RoomFilter> extends PricedRoom {
  /** Its search filter: ticked, the price check's search asks for it. None for a room the
   * search leaves out (atzoatl-rules.ts removes it: Temple Nexus, Shrine of Unmaking). */
  filter: F | null
  /** Worth listing on its own (pricedRooms' rule: Tier 3, the Apex, a pricey lower room): My temple ticks these. */
  important: boolean
}

/**
 * The strip's rows (Guy, 2026-12-03: pick several rooms and price that exact temple):
 * the rooms worth listing (pricedRooms) and every other open room the search ticks by
 * default or shows as a row, priciest first. Each carries the price check's own filter
 * for it (`filters`: every room filter, folded ones too), so a tick there is the main
 * search's tick. A folded room (`hidden`) shows only when it's worth listing.
 */
export function stripRooms<F extends RoomFilter> (rooms: TempleRoom[], price: (name: string) => number | null, allPrices: number[], filters: F[]): Array<StripRoom<F>> {
  const byRef = new Map(filters.filter(f => f.statRef.startsWith(ROOM) && f.option?.value === IncursionRoom.Open).map(f => [f.statRef, f]))
  const listed = new Set(pricedRooms(rooms, price, allPrices).map(r => r.ref))
  return rooms
    .filter(r => listed.has(r.ref) || (byRef.has(r.ref) && !byRef.get(r.ref)!.hidden))
    .map(r => ({ ...r, chaos: price(r.name), filter: byRef.get(r.ref) ?? null, important: listed.has(r.ref) }))
    .sort((a, b) => (b.chaos ?? -1) - (a.chaos ?? -1))
}

/**
 * Marks the rows' filters as ticked on the strip (`roomStrip`), so CheckedItem.vue's rowStats
 * leaves them out; `on` false (the strip going away) puts them back. Until the strip is up
 * nothing is marked, so no room is ever shown nowhere; a folded low room the strip doesn't
 * list stays a row.
 */
export function markStripRooms (rows: Array<StripRoom<RoomFilter & { roomStrip?: true }>>, on = true): void {
  for (const r of rows) {
    if (!r.filter) continue
    if (on && !r.filter.roomStrip) r.filter.roomStrip = true
    else if (!on && r.filter.roomStrip) delete r.filter.roomStrip
  }
}

/** My temple's box: on when every important room with a tick is ticked, off when none is, mixed between.
 * An important room the search leaves out (no filter) isn't counted: it can't be ticked. */
export function myTempleState (rows: Array<StripRoom>): 'on' | 'off' | 'mixed' | null {
  const mine = rows.filter(r => r.important && r.filter)
  if (!mine.length) return null
  const on = mine.filter(r => !r.filter!.disabled).length
  return on === mine.length ? 'on' : on === 0 ? 'off' : 'mixed'
}

/** Ticks every important room. True when one was unticked (a search is due). */
export function tickMyTemple (rows: Array<StripRoom>): boolean {
  let changed = false
  for (const r of rows) {
    if (r.important && r.filter && r.filter.disabled) { r.filter.disabled = false; changed = true }
  }
  return changed
}

/** A click on My temple: all important rooms ticked unless they all were, then all cleared.
 * Returns the box's new state: 'on' means My temple stays on as the set grows (prices load). */
export function toggleMyTemple (rows: Array<StripRoom>): 'on' | 'off' | 'mixed' | null {
  if (myTempleState(rows) !== 'on') tickMyTemple(rows)
  else for (const r of rows) if (r.important && r.filter) r.filter.disabled = true
  return myTempleState(rows)
}

/** One call `ms` after the last: ticking four rooms in a row costs one trade search. */
export function debounce (fn: () => void, ms: number): { (): void, cancel: () => void } {
  let timer: ReturnType<typeof setTimeout> | undefined
  const call = () => {
    clearTimeout(timer)
    timer = setTimeout(() => { timer = undefined; fn() }, ms)
  }
  call.cancel = () => { clearTimeout(timer); timer = undefined }
  return call
}

/** How long the strip waits after a tick before it searches. */
export const TICK_SEARCH_MS = 600

/** A room as its own search filter: the room open. */
export function roomStat (r: TempleRoom): StatFilter {
  return { tradeId: r.tradeIds, statRef: r.ref, text: r.name, tag: ModifierType.Pseudo, sources: [], option: { value: IncursionRoom.Open }, disabled: false }
}

/** "Search all ticked" under the strip (Guy's pick A, 2026-12-19): every ticked room, the
 * exact temple, as one trade search. A Chronicle has no bulk exchange, so this replaced the
 * per-row bulk icon; its count is the badge beside the button. */
export function tickedRooms<R extends StripRoom> (rows: R[]): R[] {
  return rows.filter(r => r.filter && !r.filter.disabled && r.tradeIds.length)
}

/** My temple's badge: the rooms it ticks (important rooms the search can tick). */
export function myTempleCount (rows: Array<StripRoom>): number {
  return rows.filter(r => r.important && r.filter).length
}
