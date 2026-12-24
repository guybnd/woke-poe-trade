// Does a column hold what its layout says? Read a few bytes off, keys point
// past the end of their table, text offsets land mid-word and flags are 73:
// that is how a slipped layout shows even when the row width still adds up.
import { textAt } from './dat.mjs'

const NONE64 = 0xfefefefefefefefen
const MAX_LIST = 5000
// Any letter, mark, number, sign or space people write; not control codes, half characters or unassigned ones.
const TEXT = /^[\p{L}\p{M}\p{N}\p{P}\p{S}\p{Z}\p{Cf}\p{Co}\r\n\t]*$/u

const ELEMENT = { bool: 1, i16: 2, u16: 2, i32: 4, u32: 4, f32: 4, enum: 4, string: 8, row: 8, key: 16 }

// A patch adds a few values to a fixed list without moving any column.
const NEW_VALUES = 20

function enumOk (n, column, ctx) {
  const range = ctx.enums[column.to]
  return !range || (n >= Math.min(0, range[0]) && n <= range[1] + NEW_VALUES)
}

/** Whether the value of `column` at a byte of `buf` can be real. */
function elementOk (buf, at, rest, column, ctx) {
  switch (column.type) {
    case 'bool': return buf[at] <= 1
    case 'enum': return enumOk(buf.readInt32LE(at), column, ctx)
    case 'f32': {
      const n = Math.abs(buf.readFloatLE(at))
      return n === 0 || (n > 1e-9 && n < 1e12)
    }
    case 'row': {
      const n = buf.readBigUInt64LE(at)
      return n === NONE64 || n < BigInt(ctx.count)
    }
    case 'key': {
      const n = buf.readBigUInt64LE(at)
      const high = buf.readBigUInt64LE(at + 8)
      if (n === NONE64) return high === NONE64
      return high === 0n && n < BigInt(ctx.rowsIn(column.to) ?? 5_000_000)
    }
    case 'string': {
      const from = buf.readBigUInt64LE(at)
      if (from < 8n || from + 4n > BigInt(rest.length)) return false
      return TEXT.test(textAt(rest, Number(from)).slice(0, 400))
    }
    default: return true
  }
}

/**
 * Whether one value looks real.
 * @param {{ rows: Buffer, rest: Buffer, width: number }} table
 * @param {{ count: number, enums: Record<string, [number, number]>, rowsIn: (table: string) => number | undefined }} ctx
 */
export function looksReal (table, column, row, offset, ctx) {
  const at = row * table.width + offset
  const { rows, rest } = table
  if (!column.list) {
    return elementOk(rows, at, rest, column, ctx) && (!column.range || elementOk(rows, at + ELEMENT[column.type], rest, column, ctx))
  }
  const count = rows.readBigUInt64LE(at)
  const from = rows.readBigUInt64LE(at + 8)
  const size = ELEMENT[column.type] ?? 1
  if (count > MAX_LIST || from < 8n || from + count * BigInt(size) > BigInt(rest.length)) return false
  for (let i = 0; i < Math.min(Number(count), 8); i++) if (!elementOk(rest, Number(from) + i * size, rest, column, ctx)) return false
  return true
}

/** Up to `most` row numbers, spread evenly over a table. */
export function sampleRows (count, most) {
  if (count <= most) return Array.from({ length: count }, (_, i) => i)
  return Array.from({ length: most }, (_, i) => Math.floor(i * count / most))
}

/**
 * Columns of a table whose values don't fit their type: { column, share of rows, first bad row }.
 * Only call it for a table whose rows are as wide as the layout.
 */
export function suspectColumns (table, layout, ctx, most = 3000) {
  const rows = sampleRows(table.count, most)
  const found = []
  for (const column of layout.columns) {
    const bad = rows.filter(r => !looksReal(table, column, r, column.offset, ctx))
    // A slip breaks a column all over; one odd row in hundreds is the game's own.
    if (bad.length > rows.length * 0.005) found.push({ column, share: bad.length / rows.length, row: bad[0] })
  }
  return found
}
