// Ctrl+Space in PoE 2: type an item and see which loot filter step takes it
// (shown or hidden, and where), with a button to open the filter. A provider
// for search/poe2/registry.ts; it answers once the Loot filter tool has built
// its filter (active-filter.ts), at the area you're in, as the price check's
// filter chip does. A unique goes by its base: that's all a filter sees.
import type { Lookup, LookupCard } from '../../search/lookups/types'
import type { Poe2SearchProvider } from '../../search/poe2/registry'
import { useActiveFilter } from '../active-filter'
import type { LootFilterStore } from '../store'
import type { FilterDoc } from '../parse'
import { ruleLabel } from '../parse'
import { CSTEP_NAMES, CURRENCY_TYPE } from '../currency-settings'
import { matchItem } from '../match'
import { lootPlaceOf } from '../loot-place'
import { poe2Samples } from './data2'
import type { Sample2 } from './shadow/sweep'
// The Loot filter widget type (../widget.ts LOOT_FILTER_TYPE), without loading that file.
const LOOT_FILTER_TYPE = 'woke-loot-filter'

export const LOOT2_GROUP = 'Loot filter'
const MAX_CARDS = 3

interface Taken { shown: boolean, where: string }

// Each item's answer, kept while the filter and the area stay the same: the
// palette asks again on every key.
const answers = new WeakMap<FilterDoc, Map<string, Taken>>()
function takenBy (store: LootFilterStore, doc: FilterDoc, s: Sample2): Taken {
  let seen = answers.get(doc)
  if (!seen) answers.set(doc, seen = new Map())
  const areaLevel = store.areaLevel.value ?? store.config.fallbackAreaLevel
  const key = `${s.key}|${areaLevel}`
  let out = seen.get(key)
  if (!out) {
    const facts = { ...s.facts, areaLevel }
    const m = matchItem(doc, facts, { brief: true })
    const b = m.final?.block
    // A price step's own name when the item has no row to name it by (a lineage gem).
    const step = b?.type === CURRENCY_TYPE ? /^s([0-5])$/.exec(b.tier ?? '') : null
    const where = (b && lootPlaceOf(store, facts, b)?.label) ?? (step ? `Loot › ${CSTEP_NAMES[Number(step[1])]}` : ruleLabel(b?.type ?? null, b?.tier ?? null))
    out = { shown: m.visibility !== 'Hide', where }
    // Before its prices are in, a step has no item to name it by yet.
    if (store.prices.lootLookup.value) seen.set(key, out)
  }
  return out
}

export const lookup: Lookup = (query) => {
  const store = useActiveFilter().value
  const doc = store?.doc.value
  const q = query.trim().toLowerCase()
  if (!store || !doc || q.length < 3) return []
  const hits = poe2Samples()
    .filter(s => s.key.startsWith('item|') || s.key.startsWith('unique|'))
    .map(s => ({ s, name: s.label.toLowerCase() }))
    .filter(({ name }) => name.startsWith(q) || (q.length >= 4 && name.includes(q)))
  return hits
    .sort((a, b) => Number(b.name === q) - Number(a.name === q) || a.s.label.localeCompare(b.s.label))
    .slice(0, MAX_CARDS)
    .map(({ s }): LookupCard => {
      const { shown, where } = takenBy(store, doc, s)
      const unique = s.key.startsWith('unique|')
      return {
        id: `loot2:${s.key}`,
        group: LOOT2_GROUP,
        name: s.label,
        sub: `${unique ? 'Unique: ' : ''}${shown ? 'Shown' : 'Hidden'} by ${where}`,
        icon: shown ? 'fas fa-filter' : 'fas fa-eye-slash',
        tip: { name: s.label },
        sections: [{
          rows: [
            { label: unique ? 'Loot filter, as a unique' : 'Loot filter', value: shown ? 'Shown' : 'Hidden' },
            { label: 'Rule', value: where }
          ]
        }],
        actions: [{ label: 'Open loot filter', tool: LOOT_FILTER_TYPE }]
      }
    })
}

export const provider: Poe2SearchProvider = { id: 'loot-filter', order: 90, lookup: () => lookup }
