// A Chronicle of Atzoatl's open rooms with each room's usual price
// (WOKEPOET-908). poe.ninja prices Chronicles by room (its IncursionTemple
// page, variant "Temple"), so no trade search runs for them: a room's button
// opens its trade search only when clicked.
import { IncursionRoom } from '@/parser/ParsedItem'
import type { ParsedItem } from '@/parser'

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
 * The rooms worth listing, dearest first: every Tier 3 room and the Apex,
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
export interface RoomFilter { statRef: string, disabled: boolean, hidden?: string, option?: { value: unknown } }

/**
 * An open room's filter: these are ticked on the rooms strip, so the stat rows leave them out.
 * Rooms the rules fold away as low value (`hidden`, atzoatl-rules.ts) stay with the rows.
 * CheckedItem.vue's rowStats repeats this test inline, to keep this module out of startup.
 */
export function isStripRoomFilter (f: { group?: unknown, statRef?: string, hidden?: string, option?: { value: unknown } }): boolean {
  return !f.group && !f.hidden && typeof f.statRef === 'string' && f.statRef.startsWith(ROOM) && f.option?.value === IncursionRoom.Open
}

export interface StripRoom<F extends RoomFilter = RoomFilter> extends PricedRoom {
  /** Its search filter: ticked, the price check's search asks for it. None for rooms not worth a filter. */
  filter: F | null
  /** Worth listing on its own (pricedRooms' rule: Tier 3, the Apex, a dear lower room): My temple ticks these. */
  important: boolean
}

/**
 * The strip's rows (Guy, 2026-12-03: pick several rooms and price that exact temple):
 * the rooms worth listing (pricedRooms) and every other open room the search ticks by
 * default or shows as a row, dearest first. Each carries the price check's own filter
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

/** My temple's box: on when every important room is ticked, off when none is, mixed between. */
export function myTempleState (rows: Array<StripRoom>): 'on' | 'off' | 'mixed' | null {
  const mine = rows.filter(r => r.important && r.filter)
  if (!mine.length) return null
  const on = mine.filter(r => !r.filter!.disabled).length
  return on === mine.length ? 'on' : on === 0 ? 'off' : 'mixed'
}

/** A click on My temple: all important rooms ticked unless they all were, then all cleared. */
export function toggleMyTemple (rows: Array<StripRoom>): void {
  const tickAll = myTempleState(rows) !== 'on'
  for (const r of rows) if (r.important && r.filter) r.filter.disabled = !tickAll
}
