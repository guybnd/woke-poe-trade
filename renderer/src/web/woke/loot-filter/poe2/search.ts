// Ctrl+Space in PoE 2: type an item and see which loot filter step takes it
// (shown or hidden, and where), with a button to open the filter. A provider
// for search/poe2/registry.ts; it answers once the Loot filter tool has loaded
// NeverSink's PoE 2 filter.
import type { Lookup, LookupCard } from '../../search/lookups/types'
import type { Poe2SearchProvider } from '../../search/poe2/registry'
import { activeLoot2 } from './active'
import { stepItems } from './store'
// The Loot filter widget type (../widget.ts LOOT_FILTER_TYPE), without loading that file.
const LOOT_FILTER_TYPE = 'woke-loot-filter'

export const LOOT2_GROUP = 'Loot filter'
const MAX_CARDS = 3

export const lookup: Lookup = (query) => {
  const store = activeLoot2.value
  const q = query.trim().toLowerCase()
  if (!store || q.length < 3) return []
  const hits: Array<{ base: string, exact: boolean, card: LookupCard }> = []
  for (const sec of store.sections.value) {
    for (const step of sec.steps) {
      if (step.disabled) continue
      for (const base of stepItems(sec, step)) {
        const name = base.toLowerCase()
        if (!name.startsWith(q) && !(q.length >= 4 && name.includes(q))) continue
        const shown = step.visibility !== 'Hide'
        hits.push({
          base,
          exact: name === q,
          card: {
            id: `loot2:${sec.type}:${step.tier}:${base}`,
            group: LOOT2_GROUP,
            name: base,
            sub: `${shown ? 'Shown' : 'Hidden'} by ${sec.name} › ${step.name}`,
            icon: shown ? 'fas fa-filter' : 'fas fa-eye-slash',
            tip: { name: base },
            sections: [{
              rows: [
                { label: 'Loot filter', value: shown ? 'Shown' : 'Hidden' },
                { label: 'Rule', value: `${sec.name} › ${step.name}` }
              ]
            }],
            actions: [{ label: 'Open loot filter', tool: LOOT_FILTER_TYPE }]
          }
        })
      }
    }
  }
  // An item can sit in two groups (a currency and its own list): each is a card.
  return hits.sort((a, b) => Number(b.exact) - Number(a.exact) || a.base.localeCompare(b.base)).slice(0, MAX_CARDS).map(h => h.card)
}

export const provider: Poe2SearchProvider = { id: 'loot-filter', order: 90, lookup: () => lookup }
