// Finding a poe.ninja row in the price text (price-blob.ts). The text is
// searched as it is: parsed, a league's prices would take many times the memory.
import type { PriceDatabase } from './price-blob'

export interface PriceRow {
  name: string
  variant?: string
  chaos: number
  graph: Array<number | null>
  // PoE 2 exchange rows only, divines traded (poe2/ninja.ts).
  vol?: number
  // PoE 2, a new league's first week: a stand-in poe.ninja has no row for yet,
  // the last league's day-one price or a price tier's (poe2/day1.ts).
  est?: 'day1' | 'tier'
}

export interface PriceQuery {
  ns: string
  name: string
  variant: string | undefined
}

/** `{ name: 'A' }` as a row's text starts: `{"name":"A",`. */
const openRow = (fields: { name: string, variant?: string }) => `${JSON.stringify(fields).slice(0, -1)},`

/** Every row of a namespace whose text starts with `start`, with its category's slug. */
function * rowsStarting (db: PriceDatabase, ns: string, start: string): Generator<{ row: PriceRow, slug: string }> {
  for (const block of db) {
    if (block.ns !== ns) continue
    let from = block.lines.indexOf(start)
    while (from !== -1) {
      const end = block.lines.indexOf('}', from) + 1
      yield { row: JSON.parse(block.lines.slice(from, end)), slug: block.url }
      from = block.lines.indexOf(start, end)
    }
  }
}

const first = <T>(rows: Generator<T>): T | null => rows.next().value ?? null

/** The row of exactly this name and variant. poe.ninja writes the price right after them. */
export function rowOf (db: PriceDatabase, { ns, name, variant }: PriceQuery) {
  return first(rowsStarting(db, ns, `${openRow({ name, variant })}"chaos":`))
}

/** The rows of a name that has variants. A row without one isn't among them. */
export function variantRows (db: PriceDatabase, ns: string, name: string): PriceRow[] {
  return Array.from(rowsStarting(db, ns, `${openRow({ name })}"variant":"`), found => found.row)
}

export function firstVariantRow (db: PriceDatabase, ns: string, name: string): PriceRow | null {
  return first(rowsStarting(db, ns, `${openRow({ name })}"variant":"`))?.row ?? null
}

/** Whether a name is priced at all: one search for the many that aren't. */
export function hasRow (db: PriceDatabase, ns: string, name: string): boolean {
  const start = openRow({ name })
  return db.some(block => block.ns === ns && block.lines.includes(start))
}
