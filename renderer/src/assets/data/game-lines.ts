// A data file with one JSON record per line, kept as text: parsing it whole
// would cost several times its size in memory. Records are found by the start
// of their line, from a lookup table (build-indexes.ts), or by words in them.
import { fnv1a } from '../fnv1a.mjs'

export class GameLines<T> {
  constructor (
    private readonly text: string,
    private readonly read: (line: string) => T
  ) {}

  /** The records from this line on. */
  * from (start: number): Generator<T> {
    while (start < this.text.length) {
      const end = this.text.indexOf('\n', start)
      yield this.read(this.text.slice(start, end))
      start = end + 1
    }
  }

  at (start: number): T {
    return this.read(this.text.slice(start, this.text.indexOf('\n', start)))
  }

  /**
   * The records whose line has all these texts in it. The first is looked for
   * in the whole file, so give the rarest one first.
   */
  * containing (first: string, others: string[] = []): Generator<T> {
    let from = 0
    while (from < this.text.length) {
      const found = this.text.indexOf(first, from)
      if (found === -1) return
      const end = this.text.indexOf('\n', found)
      const line = this.text.slice(this.text.lastIndexOf('\n', found) + 1, end)
      if (others.every(text => line.includes(text))) yield this.read(line)
      from = end + 1
    }
  }
}

/** Where a name's line starts, from a table of [hash, start] rows sorted by hash. */
export function lineOf (table: Uint32Array, name: string): number | undefined {
  const hash = fnv1a(name)
  let low = 0
  let high = table.length / 2 - 1
  while (low <= high) {
    const row = (low + high) >> 1
    const at = table[row * 2]
    if (at === hash) return table[row * 2 + 1]
    if (at < hash) low = row + 1
    else high = row - 1
  }
  return undefined
}
