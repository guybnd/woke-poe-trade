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

const ROW = '{"name":"'

/** Where each row of a namespace starts, by its name: the prices are megabytes
 *  of text, and a window that shows a price per row looks through them hundreds
 *  of times. Rows of one name are in the text's own order. */
interface Names { block: Uint16Array, at: Uint32Array, /** The next row with this hash, + 1. */ next: Uint32Array, /** The first, + 1. */ first: Uint32Array }

/** Of the name whose JSON text starts at `at`, up to its closing quote. */
function hashAt (text: string, at: number): number {
  let hash = 0x811c9dc5
  for (; at < text.length; at++) {
    const c = text.charCodeAt(at)
    if (c === 34) break
    hash = Math.imul(hash ^ c, 0x01000193)
    // An escaped quote doesn't end it.
    if (c === 92) hash = Math.imul(hash ^ text.charCodeAt(++at), 0x01000193)
  }
  return hash >>> 0
}

function readNames (db: PriceDatabase, ns: string): Names {
  const block: number[] = []
  const at: number[] = []
  db.forEach((b, i) => {
    if (b.ns !== ns) return
    for (let from = b.lines.indexOf(ROW); from !== -1; from = b.lines.indexOf(ROW, from + 1)) { block.push(i); at.push(from) }
  })
  const size = 2 ** Math.ceil(Math.log2(at.length + 1))
  const names = { block: Uint16Array.from(block), at: Uint32Array.from(at), next: new Uint32Array(at.length), first: new Uint32Array(size) }
  // From the end, so that the first one of a name is found first.
  for (let row = at.length - 1; row >= 0; row--) {
    const slot = hashAt(db[block[row]].lines, at[row] + ROW.length) & (size - 1)
    names.next[row] = names.first[slot]
    names.first[slot] = row + 1
  }
  return names
}

const namesOf = new WeakMap<PriceDatabase, Map<string, Names>>()

/** Every row of a namespace whose text starts with `start`, which has the row's whole name in it, with its category's slug. A row holds no nested objects. */
function * rowsStarting (db: PriceDatabase, ns: string, start: string): Generator<{ info: NinjaDenseInfo, slug: string }> {
  let all = namesOf.get(db)
  if (!all) namesOf.set(db, all = new Map())
  let names = all.get(ns)
  if (!names) all.set(ns, names = readNames(db, ns))
  for (let row = names.first[hashAt(start, ROW.length) & (names.first.length - 1)]; row; row = names.next[row - 1]) {
    const { lines, url } = db[names.block[row - 1]]
    const from = names.at[row - 1]
    if (lines.startsWith(start, from)) yield { info: JSON.parse(lines.slice(from, lines.indexOf('}', from) + 1)), slug: url }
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
  const plain = findRow(db, { ns, name, variant: undefined })
  if (plain) return plain.info
  const variants = findVariants(db, ns, name)
  return variants.find(isMapDropRow) ?? variants.find(row => !isRunicBase(row.variant)) ?? variants[0] ?? null
}
