// A patch changed the width of a table's rows: where did the bytes go?
//
// The columns we know are still there, in the same order, some of them moved.
// So this lays them over the new rows like two versions of a text: each column
// may sit where it was or a few bytes further on or back, new bytes may come
// between two columns, a column may be gone. Every place a column could sit
// gets a score, and the best way through the whole row wins.
//
// The score: with the patch before at hand, how many rows still say what they
// said there (matched by id, keys by the id of the row they point at). Without
// it, only whether the values can be real at all (sanity.mjs).
//
// It proposes. A person reads the proposal before it goes in the layout.
import { layoutOf, parseColumn, readValue } from './dat.mjs'
import { looksReal, sampleRows } from './sanity.mjs'

const SAMPLE = 240
const NEW_BYTES = 0.6 // cost of one run of new bytes
const GONE = 1.2 // cost of dropping a column
const REACH = 24 // how far past the change in width a column may have moved

/** The text id of a row, when the table starts with one. */
function idOf (side, name, row) {
  const table = side.table(name)
  const first = side.layout(name)?.columns[0]
  if (!table || row >= table.count || first?.type !== 'string' || first.list) return undefined
  try { return readValue(table, first, row) } catch { return undefined }
}

/** A value that means the same in two patches: a key turns into its row's id. */
function meaning (side, column, value, self) {
  if (column.type !== 'key' && column.type !== 'row') return JSON.stringify(value)
  const to = column.type === 'row' ? self : column.to
  const one = (n) => n === null ? null : idOf(side, to, n) ?? 'some row'
  return JSON.stringify(Array.isArray(value) ? value.map(one) : one(value))
}

/** Pairs of [old row, new row] that are the same thing, found by the row's first columns. */
export function pairRows (name, layout, before, after) {
  const [was, now] = [before.table(name), after.table(name)]
  for (let n = 1; n <= Math.min(4, layout.columns.length); n++) {
    const label = (side, table, row) => layout.columns.slice(0, n).map(c => looksReal(table, c, row, c.offset, side.context(name)) ? meaning(side, c, readValue(table, c, row), name) : '?').join('|')
    const rows = new Map()
    for (let r = 0; r < was.count; r++) { const l = label(before, was, r); rows.set(l, rows.has(l) ? -1 : r) }
    if (rows.size < was.count * 0.95) continue
    const pairs = []
    for (let r = 0; r < now.count; r++) { const old = rows.get(label(after, now, r)); if (old >= 0) pairs.push([old, r]) }
    if (pairs.length >= Math.min(was.count, now.count) * 0.5) return pairs
  }
  return Array.from({ length: Math.min(was.count, now.count) }, (_, i) => [i, i])
}

const isEmpty = (v) => v === null || v === 0 || v === false || v === '' || (Array.isArray(v) && v.every(isEmpty))

/** Scores a column at an offset of the new rows: { score, same } (same: share of rows that kept their value). */
function scorer (name, after, before, pairs) {
  const now = after.table(name)
  const ctx = after.context(name)
  const rows = pairs ? sampleRows(pairs.length, SAMPLE).map(i => pairs[i]) : sampleRows(now.count, SAMPLE).map(r => [undefined, r])
  const memo = new Map()
  const known = new Map()
  // What the column said in the patch before, and how telling that is.
  const knownOf = (column) => {
    if (!known.has(column)) {
      const values = rows.map(([old]) => meaning(before, column, readValue(before.table(name), column, old), name))
      const kinds = new Set(values).size
      known.set(column, { values, weight: kinds === 1 ? 0.15 : Math.min(1, 0.4 + kinds / 20) })
    }
    return known.get(column)
  }
  return (column, offset) => {
    const key = `${column.offset}@${offset}`
    if (memo.has(key)) return memo.get(key)
    let real = 0
    let same = 0
    let telling = 0
    let odd = 0
    const was = before && !(column.type === 'any') ? knownOf(column) : undefined
    rows.forEach(([, r], i) => {
      if (!looksReal(now, column, r, offset, ctx)) return
      real++
      if (column.type === 'any') return
      const value = readValue(now, column, r, offset)
      if (was) { if (meaning(after, column, value, name) === was.values[i]) same++; return }
      if (/^[iu]/.test(column.type)) { if ([].concat(value).some(n => Math.abs(n) > 1e8)) odd++ } else if (!isEmpty(value) && column.type !== 'bool') telling++
    })
    const n = rows.length || 1
    const unreal = 1 - real / n
    const out = {
      same: was ? same / n : undefined,
      score: was
        ? was.weight * (2 * same / n - 1) - 2 * unreal
        : 0.1 + (column.list || column.type === 'key' || column.type === 'string' ? 0.4 + telling / n : 0) - 4 * unreal - odd / n
    }
    memo.set(key, out)
    return out
  }
}

/** Unnamed columns that could fill new bytes, widest sure thing first. A guess, there to make the width add up. */
function fill (table, ctx, from, size) {
  const rows = sampleRows(table.count, SAMPLE)
  const offers = [':any[]', ':key', ':string', ':row', ':i32', ':i16', ':bool'].map(line => ({ line, ...parseColumn(line, 0) }))
  const worth = (o, at) => {
    if (!rows.every(r => looksReal(table, o, r, at, ctx))) return -Infinity
    const word = (r) => table.rows.readUInt32LE(r * table.width + at)
    switch (o.type) {
      case 'any': return 3
      case 'string': return 2.5
      // Sixteen zeros would pass for a key to row 0: want an empty one or more than one value.
      case 'key': return rows.some(r => word(r) === 0xfefefefe) || new Set(rows.map(word)).size > 1 ? 2 : -Infinity
      case 'row': return rows.some(r => word(r) === 0xfefefefe) ? 1.2 : -Infinity
      case 'i32': return 0.5
      case 'i16': return 0.2
      default: return 0.09
    }
  }
  const best = [{ worth: 0, lines: [] }]
  for (let used = 1; used <= size; used++) {
    for (const o of offers) {
      const base = best[used - o.width]
      const w = base && base.worth + worth(o, from + used - o.width)
      if (base && w > (best[used]?.worth ?? -Infinity)) best[used] = { worth: w, lines: [...base.lines, o.line] }
    }
  }
  return best[size]?.lines ?? Array(size).fill(':bool')
}

/**
 * @param {string} name the table
 * @param {string[]} lines its layout before the patch
 * @param {object} after the new patch: { table(name), layout(name), context(name) }
 * @param {object} [before] the same for the patch the layout read
 * @returns {{ lines: string[], added: object[], gone: string[], doubt: string[], rows: number } | null}
 *   the proposed layout; added: { size, before, lines, or } (`or`: named columns the bytes could sit
 *   anywhere between just as well); doubt: named columns whose values changed in many rows
 */
export function proposeLayout (name, lines, after, before) {
  const { columns, width: oldWidth } = layoutOf(lines)
  const now = after.table(name)
  if (!now.count) return null
  const pairs = before && pairRows(name, layoutOf(lines), before, after)
  if (pairs && !pairs.length) return proposeLayout(name, lines, after)
  const score = scorer(name, after, before, pairs)
  const reach = Math.abs(now.width - oldWidth) + REACH

  // state[p]: the best way to have placed the columns so far within the first p bytes.
  let state = new Map([[0, { total: 0 }]])
  const better = (map, p, way) => { if (way.total > (map.get(p)?.total ?? -Infinity)) map.set(p, way) }
  const withNewBytes = (from, at) => {
    const to = new Map(from)
    for (const [p, way] of from) {
      for (let q = p + 1; q <= Math.min(now.width, at + reach); q++) better(to, q, { total: way.total - NEW_BYTES - 0.002 * (q - p), step: { add: q - p, at: p }, back: way })
    }
    return to
  }
  for (const [i, column] of columns.entries()) {
    const next = new Map()
    for (const [p, way] of withNewBytes(state, column.offset)) {
      better(next, p, { total: way.total - GONE, step: { gone: i }, back: way })
      if (p + column.width <= now.width && Math.abs(p - column.offset) <= reach) better(next, p + column.width, { total: way.total + score(column, p).score, step: { keep: i, at: p }, back: way })
    }
    state = next
  }
  const end = withNewBytes(state, oldWidth).get(now.width)
  if (!end) return null
  const steps = []
  for (let way = end; way.step; way = way.back) steps.unshift(way.step)

  const out = { lines: [], added: [], gone: [], doubt: [], rows: pairs?.length ?? 0 }
  const placed = steps.filter(s => s.keep !== undefined)
  for (const step of steps) {
    if (step.gone !== undefined) { out.gone.push(columns[step.gone].name); continue }
    if (step.keep !== undefined) {
      const column = columns[step.keep]
      out.lines.push(lines[step.keep])
      const { same } = score(column, step.at)
      if (column.named && same !== undefined && same < 0.8) out.doubt.push(`${column.name} (${Math.round(same * 100)}% of rows as before)`)
      continue
    }
    const guess = fill(now, after.context(name), step.at, step.add)
    // The bytes could as well come earlier or later wherever the columns between read the same either way.
    const after_ = placed.findIndex(s => s.at >= step.at + step.add)
    const until = after_ < 0 ? placed.length : after_
    const same = (s, by) => score(columns[s.keep], s.at + by).score >= score(columns[s.keep], s.at).score - 0.02
    let first = until
    while (first > 0 && placed[first - 1].at + columns[placed[first - 1].keep].width + step.add <= now.width && same(placed[first - 1], step.add)) first--
    let last = until
    while (last < placed.length && placed[last].at >= step.add && same(placed[last], -step.add)) last++
    const names = placed.slice(first, last).map(s => columns[s.keep]).filter(c => c.named).map(c => c.name)
    out.added.push({ size: step.add, before: until < placed.length ? columns[placed[until].keep].name : null, lines: guess, or: names })
    out.lines.push(...guess)
  }
  return out
}
