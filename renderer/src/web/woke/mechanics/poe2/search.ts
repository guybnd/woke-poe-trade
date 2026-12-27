// PoE 2's League mechanics in Ctrl+Space (search/poe2/registry.ts finds this
// file): a mechanic's name ("breach", "delirium prices", "trials") shows what
// its panel prices, best first in each group, with the rules of thumb.
import { matchRank } from '../../search/search'
import type { Lookup, LookupCard, LookupContext, LookupSection } from '../../search/lookups/types'
import type { Poe2SearchProvider } from '../../search/poe2/registry'
import { priceGroup } from '../data'
import type { Mechanic } from '../data'
import type { PriceItem } from '../../market/types'
import { MECHANICS_TYPE } from '../widget'
import { POE2_MECHANICS } from './mechanics'
import { poe2PriceItems } from '../poe2-set'
import { usePoeninja } from '@/web/background/Prices'

const ROWS = 6
const EXTRA = /\s+(prices?|mechanics?|league|loot|drops)$/

function mechanicFor (query: string): Mechanic | undefined {
  const q = query.trim().toLowerCase().replace(/\s+/g, ' ').replace(EXTRA, '')
  if (q.length < 4) return undefined
  return POE2_MECHANICS.find(m => matchRank(m.label, q) === 0 && q.length >= Math.min(m.label.length, 5))
}

export function mechanicCard (m: Mechanic, ctx: LookupContext, items: readonly PriceItem[] = ctx.items): LookupCard {
  const sections: LookupSection[] = []
  for (const g of m.groups) {
    const rows = priceGroup(g, [...items]).slice(0, ROWS)
    if (!rows.length) continue
    // A day-one stand-in says so, as on the panel (MechanicPrices' est.).
    sections.push({ label: g.label, rows: rows.map(r => ({ label: r.rowName ?? r.item.name, chaos: r.chaos, item: { name: r.item.name }, bulk: true, ...(r.item.day1 ? { note: 'est.', dim: true } : {}) })) })
  }
  if (!sections.length) sections.push({ text: ['No poe.ninja prices for it yet.'] })
  else if (sections.every(s => s.rows?.every(r => r.note === 'est.'))) sections.unshift({ text: ["No poe.ninja prices for it yet: est. is what it sold for in the last league's first days."] })
  if (m.tips.length) sections.push({ text: m.tips })
  return {
    id: `poe2-mechanic:${m.id}`,
    group: 'Atlas',
    name: `${m.label} prices`,
    sub: 'League mechanics',
    icon: m.icon,
    sections,
    actions: ctx.tools.has(MECHANICS_TYPE) ? [{ label: 'Open League mechanics', tool: MECHANICS_TYPE }] : []
  }
}

// The palette's own price list is PoE 1's: read the loaded PoE 2 prices,
// here so the card follows each load.
function makeLookup (): Lookup {
  // Reads updatedAt so the card follows each price load.
  const loaded = usePoeninja().updatedAt.value
  const items = loaded === undefined ? [] : poe2PriceItems()
  return (query, ctx) => {
    const m = mechanicFor(query)
    return m ? [mechanicCard(m, ctx, items)] : []
  }
}

export const provider: Poe2SearchProvider = { id: 'mechanics', order: 65, lookup: makeLookup }
