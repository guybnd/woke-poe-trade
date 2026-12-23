// Sales and Faustus listings you left out of their tab's total (the shared
// line item, ui/line-item.ts), one small doc per league: the ids of each.
import { computed, shallowRef } from 'vue'
import { hostRequest } from '../shared/host'
import { docStore } from '../shared/doc-store'
import type { DocStore } from '../shared/doc-store'
import { netWorthDocs } from '../shared/net-worth-docs'

export type OutKind = 'sale' | 'listed'
export interface LineOutDoc { league: string, sale: string[], listed: string[] }

// One per league: Net worth, Ctrl+Space and the dock can each show another one.
const stores = shallowRef<ReadonlyMap<string, DocStore<LineOutDoc>>>(new Map())

export const lineOutKey = (league: string) => `line-out:${league}`
const isDoc = (d: unknown): d is LineOutDoc => !!d && typeof d === 'object' &&
  Array.isArray((d as LineOutDoc).sale) && Array.isArray((d as LineOutDoc).listed)

function storeOf (league: string): DocStore<LineOutDoc> {
  const was = stores.value.get(league)
  if (was) return was
  const empty = (): LineOutDoc => ({ league, sale: [], listed: [] })
  const store = docStore<LineOutDoc>({
    collection: netWorthDocs,
    key: lineOutKey(league),
    parse: (d) => isDoc(d) && d.league === league ? d : empty(),
    empty,
    // PoE 2's picks were kept in PoE 1's folder until 1.330.26: brought over
    // once, on the next save. Sale ids are per game, so PoE 1 ids left in a
    // shared Standard doc never match a PoE 2 sale.
    old: async (key) => netWorthDocs() === 'net-worth' ? null : await hostRequest('doc-get', { collection: 'net-worth', key }).catch(() => null)
  })
  stores.value = new Map(stores.value).set(league, store)
  return store
}

// Resolves true once the league's saved doc is in (or there is none).
export const loadLineOut = (league: string): Promise<boolean> => storeOf(league).load()

// By league: only docs that were read are here.
export const lineOutDoc = computed<ReadonlyMap<string, LineOutDoc>>(() =>
  new Map([...stores.value].filter(([, s]) => s.ready.value).map(([league, s]) => [league, s.value.value])))
// The ids left out, for one league.
export function outIdsOf (d: ReadonlyMap<string, LineOutDoc>, league: string | null | undefined, kind: OutKind): ReadonlySet<string> {
  const doc = league ? d.get(league) : undefined
  return new Set(doc ? doc[kind] : [])
}

export async function setLineOut (league: string, kind: OutKind, id: string, out: boolean): Promise<void> {
  // Not read (the app didn't answer): the player is told, and nothing changes.
  if (!await loadLineOut(league)) throw new Error("Couldn't read what you left out")
  const saved = await storeOf(league).update((cur) => {
    const list = cur[kind].filter(x => x !== id)
    if (out) list.push(id)
    return { ...cur, [kind]: list }
  })
  if (!saved) throw new Error("Couldn't save what you left out")
}
