// poe.ninja's dense overviews split into categories for lookups (Prices.ts),
// kept apart from the price store so tests can read it without a window.
import { namespaceForType, overviewKind, slugForType } from '@/web/woke/market/types'

// `lookupOnly`: loaded so price checks can find its rows, kept out of the Market.
export type PriceDatabase = Array<{ ns: string, url: string, lines: string, lookupOnly?: boolean }>

function entryCount (lines: string): number {
  let count = 0
  for (let at = lines.indexOf('{"name":'); at !== -1; at = lines.indexOf('{"name":', at + 1)) count++
  return count
}

export function splitJsonBlob (jsonBlob: string): PriceDatabase {
  const NINJA_OVERVIEW = '{"type":"'

  const database: PriceDatabase = []
  const unlisted: PriceDatabase = []
  const lookupOnly: PriceDatabase = []
  const seenBlocks = new Set<string>()
  let startPos = jsonBlob.indexOf(NINJA_OVERVIEW)
  if (startPos === -1) return []

  while (true) {
    const endPos = jsonBlob.indexOf(NINJA_OVERVIEW, startPos + 1)

    const type = jsonBlob.slice(
      startPos + NINJA_OVERVIEW.length,
      jsonBlob.indexOf('"', startPos + NINJA_OVERVIEW.length)
    )
    const lines = jsonBlob.slice(startPos, (endPos === -1) ? jsonBlob.length : endPos)

    // woke: every category, including one poe.ninja adds for a new league.
    const isSupported = type ? { ns: namespaceForType(type), url: slugForType(type) } : undefined
    // woke: poe.ninja sends Currency and Fragment twice, in currencyOverviews
    // and in itemOverviews, so skip a copy of a block already kept. What follows
    // the block's last bracket differs, so it isn't part of the comparison.
    const block = lines.slice(0, lines.lastIndexOf(']}'))
    if (isSupported && !seenBlocks.has(block)) {
      seenBlocks.add(block)
      // A category we don't list yet is searched after the ones we do, so it
      // can't take over a name they share.
      // PoE 2's day-one stand-ins (poe2/ninja.ts estBlocks): lookups only, after
      // poe.ninja's own rows, and never in the Market's history.
      const kind = lines.startsWith(`${NINJA_OVERVIEW}${type}","est":1,`) ? 'lookup' : overviewKind(type, () => entryCount(lines))
      if (kind === 'listed') {
        database.push({ ns: isSupported.ns, url: isSupported.url, lines })
      } else if (kind === 'lookup') {
        lookupOnly.push({ ns: isSupported.ns, url: isSupported.url, lines, lookupOnly: true })
      } else if (kind === 'unlisted') {
        unlisted.push({ ns: isSupported.ns, url: isSupported.url, lines })
      }
    }

    if (endPos === -1) break
    startPos = endPos
  }
  return [...database, ...unlisted, ...lookupOnly]
}
