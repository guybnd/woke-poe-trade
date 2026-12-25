// poe.ninja's dense overviews split into categories, and the lookups that
// search their text (Prices.ts), kept apart from the price store so tests can
// read them without a window.
import { namespaceForType, overviewKind, slugForType } from '@/web/woke/market/types'
import { isMapDropRow, isRunicBase } from '@/web/woke/shared/price-row'

// `lookupOnly`: loaded so price checks can find its rows, kept out of the Market.
export type PriceDatabase = Array<{ ns: string, url: string, lines: string, lookupOnly?: boolean }>

export interface NinjaDenseInfo {
  chaos: number
  graph: Array<number | null>
  // woke: PoE 2, whose line is the app's own daily record: the days to judge the price by (market/past.ts).
  judged?: number[]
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

/** `{ name: 'A' }` as a row's text starts: `{"name":"A",`. */
const openRow = (fields: { name: string, variant?: string }) => `${JSON.stringify(fields).slice(0, -1)},`

/** Every row of a namespace whose text starts with `start`, with its category's slug. A row holds no nested objects. */
function * rowsStarting (db: PriceDatabase, ns: string, start: string): Generator<{ info: NinjaDenseInfo, slug: string }> {
  for (const block of db) {
    if (block.ns !== ns) continue
    let from = block.lines.indexOf(start)
    while (from !== -1) {
      const end = block.lines.indexOf('}', from) + 1
      yield { info: JSON.parse(block.lines.slice(from, end)), slug: block.url }
      from = block.lines.indexOf(start, end)
    }
  }
}

/** The row of exactly this name and variant (`undefined`: the one without). poe.ninja writes the price right after them. */
export function findRow (db: PriceDatabase, { ns, name, variant }: DbQuery): { info: NinjaDenseInfo, slug: string } | null {
  return rowsStarting(db, ns, `${openRow({ name, variant })}"chaos":`).next().value ?? null
}

/** The rows of a name that has variants. A row without one isn't among them. */
export function findVariants (db: PriceDatabase, ns: string, name: string): NinjaDenseInfo[] {
  return Array.from(rowsStarting(db, ns, `${openRow({ name })}"variant":"`), found => found.info)
}

/** An item known only by name, as the loot filter's lists know it: its plain
 *  row (currency, cards, fragments, all of PoE 2's exchange), else a map
 *  drop's row for one listed by level, else its first variant, but not a PoE 2 unique's Runemastered or Runeforged copy while it
 *  has a row on its own base. */
export function findRowByName (db: PriceDatabase, ns: string, name: string): NinjaDenseInfo | null {
  // One search each for the many names that aren't priced.
  const start = openRow({ name })
  if (!db.some(block => block.ns === ns && block.lines.includes(start))) return null
  const plain = findRow(db, { ns, name, variant: undefined })
  if (plain) return plain.info
  const variants = findVariants(db, ns, name)
  return variants.find(isMapDropRow) ?? variants.find(row => !isRunicBase(row.variant)) ?? variants[0] ?? null
}
