// "megalo" in PoE 2's Ctrl+Space: a card that opens the Megalomaniac searcher
// (a Diamond in PoE 2), as PoE 1's lookups/megalo.ts does. A provider of
// registry.ts.
import { matchRank } from '../search'
import { MEGALO_TYPE } from '../../megalo/widget'
import type { Lookup } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

export const poe2MegaloLookup: Lookup = (query, ctx) => {
  const q = query.trim()
  if (q.length < 4 || !ctx.tools.has(MEGALO_TYPE)) return []
  if (matchRank('Megalomaniac searcher', q) < 0 && matchRank('Megalo search', q) < 0) return []
  return [{
    id: 'megalo-searcher',
    group: 'Megalomaniac',
    name: 'Megalomaniac searcher',
    sub: 'Trade search for the notables your build wants',
    icon: 'fas fa-circle-nodes',
    tip: { name: 'Megalomaniac' },
    sections: [
      { text: ['Pick your build\'s tags, and it scores every notable a Megalomaniac can allocate and searches trade for Diamonds with 2 or 3 of the ones you tick.'] },
      { rows: [{ label: 'Megalomaniac', chaos: ctx.price('Megalomaniac'), item: { name: 'Megalomaniac' } }] }
    ],
    actions: [{ label: 'Open the searcher', tool: MEGALO_TYPE }]
  }]
}

export const provider: Poe2SearchProvider = { id: 'megalo', order: 75, lookup: () => poe2MegaloLookup }
