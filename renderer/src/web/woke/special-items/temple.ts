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
