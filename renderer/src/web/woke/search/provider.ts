// One kind of Ctrl+Space result, in either game. PoE 1's card kinds are
// listed in poe1/registry.ts, PoE 2's in poe2/registry.ts, the ones both have
// in shared-providers.ts, and the palette's own rows (items and prices, tools,
// Do it now, settings) in rows/. The palette knows only this.
import type { Lookup } from './lookups/types'
import type { ActionEntry, Found } from './entries'

export interface SearchProvider {
  // Short and unique, for logs.
  id: string
  // 'items': its cards list every item, so the palette's plain "Other items"
  // list steps aside once it's in. Only PoE 2's item answers set it.
  lists?: 'items'
  // PoE 2's, found by file name: where its results come, lower first, then by
  // id. Left out: after the rest (100). PoE 1's come as their registry lists them.
  order?: number
  // Its cards for a query. Called inside the palette's computed results: read
  // the refs it depends on here, and the results follow them. It runs per key,
  // so keep it fast. `typed`: what's in the box now, for one that loads a file
  // only once a search asks for it (the query it's given can be an example's).
  lookup?: (typed: () => string) => Lookup
  // Rows that aren't cards. Per key too.
  rows?: (query: string) => ProviderRows
  // "Do it now" rows: what a tool does on a hotkey (`target`: the
  // widget-action its hotkey sends).
  commands?: () => SearchCommand[]
  // Files it reads as the palette opens, once each. `isOpen`: whether it still is.
  open?: (isOpen: () => boolean) => void
}

export interface ProviderRows {
  // Ahead of the cards: prices and items.
  items?: Found[]
  // The Tools group.
  tools?: ActionEntry[]
  // After the cards.
  rest?: Found[]
  // Moves rows once every group is in (a base's uniques, under the base).
  place?: (sections: Found[]) => Found[]
}

export interface SearchCommand {
  name: string
  // The hotkey shown on the row, if one is set.
  keys: string | null
  target: string
}

const none = () => []
// One that fails is skipped, so the others still answer.
function safely<T> (p: SearchProvider, read: () => T[]): T[] {
  try {
    return read()
  } catch (e) {
    console.warn(`[search] provider ${p.id}`, e)
    return []
  }
}

/** Every provider's lookup, in order. */
export function lookupsOf (providers: readonly SearchProvider[], typed: () => string): Lookup[] {
  return providers.flatMap(p => p.lookup ? safely(p, () => [p.lookup!(typed)]) : none())
}

export function commandsOf (providers: readonly SearchProvider[]): SearchCommand[] {
  return providers.flatMap(p => p.commands ? safely(p, p.commands) : none())
}

/** Several lookups as one, their cards in this order. */
export function joined (...lookups: Lookup[]): Lookup {
  return (query, ctx) => lookups.flatMap(l => l(query, ctx))
}

/** A provider whose lookup needs nothing read first. */
export const fixed = (id: string, lookup: Lookup): SearchProvider => ({ id, lookup: () => lookup })

/** `build(from)`, built again only when `from` is another object: lists made
 *  from the prices, read per key. */
export function madeOnce<F, T> (build: (from: F) => T): (from: F) => T {
  let last: { from: F, made: T } | null = null
  return (from) => {
    if (last?.from !== from) last = { from, made: build(from) }
    return last.made
  }
}
