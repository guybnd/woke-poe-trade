// "mageblood lookup", "mage's legacy" or "legacy of topaz" in PoE 2's
// Ctrl+Space: a card that opens the price check on a Mageblood with nothing
// ticked, so you can shop by legacies and extra copies
// (price-check/filters/poe2/mageblood.ts). A provider of registry.ts.
import { matchRank } from '../search'
import { LEGACIES } from '@/web/price-check/filters/poe2/mageblood'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

const NAMES = ['Mageblood lookup', "Mage's Legacy", 'Legacy search', ...LEGACIES.map(l => `Legacy of ${l.name}`)]

export const magebloodLookup: Lookup = (query, ctx) => {
  const q = query.trim()
  // Only for a query about legacies or the lookup: "gold" or "ruby" alone is an item.
  if (q.length < 4 || !/legac|mage/i.test(q) || !NAMES.some(n => matchRank(n, q) >= 0)) return []
  return [{
    id: 'mageblood-lookup',
    group: 'Mageblood lookup',
    name: 'Mageblood lookup',
    sub: 'Trade search by Mage\'s Legacies and extra copies',
    icon: 'fas fa-gem',
    tip: { name: 'Mageblood' },
    sections: [
      { text: ['Tick the legacies you want and how many extra copies, like 3 and 1 extra. Copies are of your ticks, or of any legacy. Only one copy of a legacy gives its bonus, but every copy raises the effect of all of them.'] },
      { rows: [{ label: 'Mageblood', chaos: ctx.price('Mageblood'), item: { name: 'Mageblood' } }] }
    ],
    actions: [{ label: 'Open the lookup', checkItem: { name: 'Mageblood', namespace: 'UNIQUE' } }]
  }]
}

export const provider: Poe2SearchProvider = { id: 'mageblood', order: 76, lookup: () => magebloodLookup }
