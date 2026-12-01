// Whether PoE 2 knows a base type or item class: the game refuses a whole
// filter over one it doesn't, so an own rule with a misspelt name is held back.
// Names NeverSink's PoE 2 file uses, and PoE 2's item data (the app loads
// PoE 2's data while PoE 2 is the game). Before the data has loaded, any base
// passes. Classes are only warned about (no list here holds every class).
import { ITEM_BY_REF } from '@/assets/data'
import type { FilterDoc } from '../parse'
import { knownValues } from '../rules'
import type { NameCheck } from '../rules'

export function poe2NameCheck (doc: FilterDoc | null): NameCheck {
  const listed = { BaseType: new Set(knownValues(doc, 'BaseType')), Class: new Set(knownValues(doc, 'Class')) }
  const dataLoaded = Boolean(ITEM_BY_REF('ITEM', 'Divine Orb')?.length)
  return (key, value) => {
    if (listed[key].has(value)) return true
    if (key === 'Class') return true
    if (value === 'Gold' || /^Waystone \(Tier \d+\)$/.test(value)) return true
    return !dataLoaded || (['ITEM', 'GEM'] as const).some(ns => ITEM_BY_REF(ns, value)?.length)
  }
}
