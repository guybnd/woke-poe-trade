// A Loot tab price lookup from poe.ninja's dense overviews file (the one the
// app downloads: poe.ninja/poe1/api/economy/current/dense/overviews), for
// reports run outside the app (neversink-diff).
import { parseDenseChunks } from '@/web/woke/market/parse'
import type { DenseChunk } from '@/web/woke/market/parse'
import { namespaceForType, slugForType } from '@/web/woke/market/types'
import { dropLookup } from '@/web/woke/loot-filter/economy'
import type { PriceLookup } from '@/web/woke/loot-filter/economy'
import { gemLinesOf } from '@/web/woke/loot-filter/gem-classes'
import type { GemLine } from '@/web/woke/loot-filter/gem-classes'
import { uniquesOnBase } from '@/web/woke/shared/uniques-on-base'

export function denseChunks (blob: string): DenseChunk[] {
  const START = '{"type":"'
  const out: DenseChunk[] = []
  const seen = new Set<string>()
  let at = blob.indexOf(START)
  while (at !== -1) {
    const next = blob.indexOf(START, at + 1)
    const type = blob.slice(at + START.length, blob.indexOf('"', at + START.length))
    // poe.ninja sends Currency and Fragment twice: the first copy is enough.
    if (type && !seen.has(type)) {
      seen.add(type)
      out.push({ ns: namespaceForType(type), url: slugForType(type), lines: blob.slice(at, next === -1 ? blob.length : next) })
    }
    at = next
  }
  return out
}

// The lookup and gem lines the filter store builds from the same prices.
export function ninjaPrices (blob: string): { lookup: PriceLookup, gems: GemLine[] } {
  const items = parseDenseChunks(denseChunks(blob))
  if (items.length < 1000) throw new Error(`poe.ninja's file has only ${items.length} prices`)
  return { lookup: dropLookup(items, uniquesOnBase, null), gems: gemLinesOf(items) }
}
