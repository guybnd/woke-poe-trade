// Uniques by their mods in PoE 1's Ctrl+Space: "item rarity" lists every
// unique with a line that has it, Foulborn mods and Vestigial implicits too
// (mod-index.ts). The index is its own chunk, built once, the first time a
// query is long enough, from the tooltip files the unique details read.
import { shallowRef } from 'vue'
import { ITEM_BY_REF, isPoe2Data } from '@/assets/data'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { loadTipUniques, loadTipVestigial } from '../ui/tooltip/item-tip'
import type { CorruptedFilter, PriceItem } from '../market/types'
import { priceEntry } from './entries'
import type { Entry, Found, ModMark } from './entries'
import { uniqueByRef } from './game-items'
import { MOD_GROUP } from './groups'
import type { ModLine } from './mod-index'
import { PRICE_GROUP_LIMIT, groupKey, namedUniquePrices } from './search'

const loaded = shallowRef<{ mod: typeof import('./mod-index'), index: ModLine[] } | null>(null)
let loading = false
let generation = 0
onSharedDataChange(() => {
  loaded.value = null
  loading = false
  generation++
})

/** Every line of the index, or null while it isn't in. */
export const modIndex = () => loaded.value?.index ?? null

export function loadModIndex () {
  // woke: the mod index reads PoE 1's uniques.
  if (loaded.value || loading || isPoe2Data()) return
  loading = true
  // A read started before a data update is dropped.
  const mine = generation
  Promise.all([import('./mod-index'), loadTipUniques(), loadTipVestigial().catch(() => null)])
    .then(([mod, uniques, vestigial]) => {
      if (mine !== generation || !uniques) return
      loaded.value = { mod, index: mod.buildModIndex(uniques, vestigial, base => ITEM_BY_REF('ITEM', base)?.[0]?.craftable?.category) }
    })
    .catch(() => {})
    .finally(() => { if (mine === generation) loading = false })
}

// The group: priced uniques first (the closest match, then priciest), then the
// ones poe.ninja has no price for. Ones already listed above (`shown`) stay out.
export function modSection (q: string, items: readonly PriceItem[], pricedUniques: () => ReadonlySet<string>, shown: ReadonlySet<string>, corrupted: CorruptedFilter): Found {
  const ms = loaded.value
  const read = ms ? ms.mod.readMods(ms.index, q) : { hits: [], notes: [], words: [] }
  const hits = read.hits
  if (!ms || !hits.length) return { label: MOD_GROUP, entries: [] }
  const byName = new Map(hits.map(h => [h.unique, h]))
  const mark = (name: string): ModMark | undefined => {
    const h = byName.get(name)
    return h && { line: h.line, parts: ms.mod.litParts(h.line, read.words), kind: h.kind, pool: h.pool }
  }
  // Closest match first, a jewel that only can roll it after, then priciest.
  const rankOf = (name: string) => { const h = byName.get(name); return h ? h.rank + (h.pool ? 2 : 0) : 9 }
  const groups = namedUniquePrices(items, new Set(byName.keys()), { corrupted, limit: Infinity })
    .sort((a, b) => rankOf(a.name) - rankOf(b.name) || b.high - a.high)
  const priced = pricedUniques()
  const entries: Entry[] = groups.filter(g => !shown.has(groupKey(g))).map(g => {
    const m = mark(g.name)!
    return { ...priceEntry(g), sub: m.line, mod: m }
  })
  for (const h of hits.sort((a, b) => a.rank - b.rank || a.unique.localeCompare(b.unique))) {
    if (priced.has(h.unique)) continue
    const info = uniqueByRef(h.unique)
    if (!info) continue
    if (shown.has(`i:${info.namespace}:${info.name}`)) continue
    entries.push({ kind: 'item', id: `m:${info.namespace}:${info.name}`, name: info.name, sub: h.line, info, mod: mark(h.unique) })
  }
  // The heading says how the query was read: "Vestigial · Boots".
  return { label: MOD_GROUP, entries: entries.slice(0, PRICE_GROUP_LIMIT), capped: entries.length > PRICE_GROUP_LIMIT, note: read.notes.join(' · ') || undefined }
}
