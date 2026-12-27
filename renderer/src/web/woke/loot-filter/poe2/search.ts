// Ctrl+Space in PoE 2: type an item and see which loot filter step takes it
// (shown or hidden, and where), with a button to open the filter. A provider
// for search/poe2/registry.ts; it answers once the Loot filter tool has built
// its filter (active-filter.ts), at the area you're in, as the price check's
// filter chip does. A unique goes by its base: that's all a filter sees.
import { shallowRef } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { askFilterTakes, drawnNatively } from '../../shared/native'
import type { Lookup, LookupCard } from '../../search/lookups/types'
import type { Poe2SearchProvider } from '../../search/poe2/registry'
import { useActiveFilter } from '../active-filter'
import type { LootFilterStore } from '../store'
import type { FilterDoc } from '../parse'
import { ruleLabel } from '../parse'
import { CSTEP_NAMES, CURRENCY_TYPE } from '../currency-settings'
import { matchItem } from '../match'
import { lootPlaceOf } from '../loot-place'
import { itemSamples, readLists } from '../item-lists2'
import type { Sample2 } from '../item-lists2'
// The Loot filter widget type (../widget.ts LOOT_FILTER_TYPE), without loading that file.
const LOOT_FILTER_TYPE = 'woke-loot-filter'

export const LOOT2_GROUP = 'Loot filter'
const MAX_CARDS = 3

export interface Taken { shown: boolean, where: string }

// Each item's answer, kept while the filter and the area stay the same: the
// palette asks again on every key.
const answers = new WeakMap<FilterDoc, Map<string, Taken>>()
export function takenBy (store: LootFilterStore, doc: FilterDoc, s: Sample2): Taken {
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

// The native app draws the loot filter and keeps it: it's asked about the items
// found, and its answers fill the cards as they come.
const told = shallowRef<Record<string, Taken>>({})
let asked = { keys: '', at: 0 }
let heard = false
const AGAIN_MS = 2000
function takenNatively (found: Sample2[]): (s: Sample2) => Taken | undefined {
  if (!heard) {
    heard = true
    MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => { if (topic === 'loot-filter-takes') told.value = data as Record<string, Taken> })
  }
  const keys = found.map(s => s.key).join('\n')
  // Asked again now and then: the Strictness, prices or the area may have changed.
  if (keys && (keys !== asked.keys || Date.now() - asked.at > AGAIN_MS)) {
    asked = { keys, at: Date.now() }
    askFilterTakes(Object.fromEntries(found.map(s => [s.key, s.facts])))
  }
  const now = told.value
  return s => now[s.key]
}

export const lookup: Lookup = (query) => {
  const native = drawnNatively('woke-loot-filter')
  const store = useActiveFilter().value
  const doc = store?.doc.value
  const q = query.trim().toLowerCase()
  const lists = q.length < 3 ? null : readLists()
  if (!lists || (!native && !(store && doc))) return []
  const hits = itemSamples(lists)
    .map(s => ({ s, name: s.label.toLowerCase() }))
    .filter(({ name }) => name.startsWith(q) || (q.length >= 4 && name.includes(q)))
  const found = hits
    .sort((a, b) => Number(b.name === q) - Number(a.name === q) || a.s.label.localeCompare(b.s.label))
    .slice(0, MAX_CARDS)
    .map(({ s }) => s)
  const taken = native ? takenNatively(found) : (s: Sample2) => takenBy(store!, doc!, s)
  return found
    .flatMap((s): LookupCard[] => {
      const t = taken(s)
      if (!t) return []
      const { shown, where } = t
      const unique = s.key.startsWith('unique|')
      return [{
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
      }]
    })
}

export const provider: Poe2SearchProvider = { id: 'loot-filter', order: 90, lookup: () => lookup }
