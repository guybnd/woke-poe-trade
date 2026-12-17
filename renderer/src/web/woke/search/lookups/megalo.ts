// "megalo", "jewel searcher" or "pale sovereign" in the search palette: a card
// that opens the Jewel searcher, on the Pale Sovereign tab when that's asked for.
import { matchRank } from '../search'
import { MEGALO_TYPE } from '../../megalo/widget'
import type { Lookup } from './types'

const PALE = "Pale Sovereign's Demand"

export function megaloLookupFor (poe2: boolean): Lookup {
  return (query, ctx) => {
    const q = query.trim()
    if (q.length < 4 || !ctx.tools.has(MEGALO_TYPE)) return []
    const pale = poe2 && (matchRank(PALE, q) >= 0 || matchRank('Pale Sovereign finder', q) >= 0 || matchRank('Affinity search', q) >= 0)
    if (!pale && matchRank('Jewel searcher', q) < 0 && matchRank('Megalomaniac searcher', q) < 0 && matchRank('Megalo search', q) < 0) return []
    const jewels = poe2 ? ['Megalomaniac', PALE] : ['Megalomaniac', 'Forbidden Flame', 'Forbidden Flesh']
    return [{
      id: pale ? 'jewel-searcher-pale' : 'megalo-searcher',
      group: 'Jewel searcher',
      name: pale ? 'Jewel searcher: Pale Sovereign' : 'Jewel searcher',
      sub: pale ? 'Trade search for the Affinities your build wants' : 'Trade search for the notables your build wants',
      icon: 'fas fa-circle-nodes',
      tip: { name: pale ? PALE : 'Megalomaniac' },
      sections: [
        {
          text: [pale
            ? `Pick your build's tags and tick the Affinities you want at each tier: it searches trade for a ${PALE} with them.`
            : poe2
              ? `A tab per jewel. Megalomaniac: scores every notable it can roll and searches for jewels with the ones you tick. Pale Sovereign: the Affinities ${PALE} can roll, by tag.`
              : 'A tab per jewel. Megalomaniac: reads your build, scores every notable it can roll and searches for 2 or 3 you tick. Forbidden Flame and Flesh: the notables a pair can give your class, with what each pair costs.']
        },
        { rows: jewels.map(name => ({ label: name, chaos: ctx.price(name), item: { name } })) }
      ],
      actions: [{ label: 'Open the searcher', open: { tool: MEGALO_TYPE, id: pale ? 'pale' : 'megalo' } }]
    }]
  }
}

export const megaloLookup = megaloLookupFor(false)
