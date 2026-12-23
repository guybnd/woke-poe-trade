// poe.ninja's dense overviews split into categories, and the lookups that
// search their text (Prices.ts), kept apart from the price store so tests can
// read them without a window.
import { namespaceForType, overviewKind, slugForType } from '@/web/woke/market/types'
import { isRunicBase } from '@/web/woke/shared/price-row'

// `lookupOnly`: loaded so price checks can find its rows, kept out of the Market.
export type PriceDatabase = Array<{ ns: string, url: string, lines: string, lookupOnly?: boolean }>

export interface NinjaDenseInfo {
  chaos: number
  graph: Array<number | null>
  name: string
  variant?: string
  // woke: PoE 2 exchange rows only, divines traded (poe2/ninja.ts).
  vol?: number
  // woke: PoE 2, a new league's first week: a stand-in poe.ninja has no row
  // for yet, the last league's day-one price or a filter tier's (poe2/day1.ts).
  est?: 'day1' | 'tier'
}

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

export interface DbQuery {
  ns: string
  name: string
  variant: string | undefined
}

// Where a row ends: it holds no nested objects.
const rowEnd = (lines: string, at: number) => lines.indexOf('}', at) + 1

// The row with this name and variant (`undefined`: the row with no variant).
export function findRow (db: PriceDatabase, query: DbQuery): { info: NinjaDenseInfo, slug: string } | null {
  // NOTE: order of keys is important
  const searchString = JSON.stringify({
    name: query.name,
    variant: query.variant,
    chaos: 0
  }).replace(':0}', ':')

  for (const { ns, url, lines } of db) {
    if (ns !== query.ns) continue
    const at = lines.indexOf(searchString)
    if (at !== -1) return { info: JSON.parse(lines.slice(at, rowEnd(lines, at))), slug: url }
  }
  return null
}

// woke: every variant of an item, for when only its name is known. Its row
// with no variant isn't among them.
export function findVariants (db: PriceDatabase, ns: string, name: string): NinjaDenseInfo[] {
  const searchString = JSON.stringify({ name, variant: '' }).replace('""}', '"')
  const out: NinjaDenseInfo[] = []
  for (const { ns: rowNs, lines } of db) {
    if (rowNs !== ns) continue
    let at = lines.indexOf(searchString)
    while (at !== -1) {
      const end = rowEnd(lines, at)
      out.push(JSON.parse(lines.slice(at, end)))
      at = lines.indexOf(searchString, end)
    }
  }
  return out
}

// woke: an item known only by name, as the loot filter's lists know it:
// its plain row (currency, cards, fragments, all of PoE 2's exchange), else
// its first variant, never a PoE 2 unique's Runemastered or Runeforged copy
// while it has a row on its own base.
export function findRowByName (db: PriceDatabase, ns: string, name: string): NinjaDenseInfo | null {
  // Most names asked are in no block of `ns`: one search each says so.
  const any = `${JSON.stringify({ name }).slice(0, -1)},`
  if (!db.some(({ ns: rowNs, lines }) => rowNs === ns && lines.includes(any))) return null
  const plain = findRow(db, { ns, name, variant: undefined })
  if (plain) return plain.info
  const rows = findVariants(db, ns, name)
  return rows.find(r => !isRunicBase(r.variant)) ?? rows[0] ?? null
}
