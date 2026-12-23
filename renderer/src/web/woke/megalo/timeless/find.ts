// The seed finder: goes through every seed of a Timeless jewel in one socket
// and ranks them by the stats you want. No app imports: the tests load it alone.
import { JEWELS } from './engine'
import type { Change, JewelId, PassiveType, Timeless, TimelessRow } from './engine'

// A stat a seed can put on a passive, however it does it: Glorious Vanity
// gives fire damage both as a small passive and as an addition to a notable.
export interface StatOption {
  // Its stats' ids: what a want is saved under.
  key: string
  // The new passive's name, when it's always the same one.
  name: string
  lines: string[]
  // The passives it comes on.
  types: PassiveType[]
  icon?: number
}

export interface Want {
  key: string
  // What one passive with it is worth, at the top roll any passive can have.
  weight: number
  // Every seed listed has it.
  must?: boolean
}

export interface Hit {
  // Its place in the keys scanned for.
  want: number
  node: number
  // How good the roll is, 0 to 1, of the best any passive can have. Two of the stat on one passive add up.
  part: number
  // The stat with its rolls filled in.
  lines: string[]
}

// Each seed's hits, by its place in the jewel's range. Seeds with none are missing.
export type Scan = Map<number, Hit[]>

export interface Seed { seed: number, score: number, hits: Hit[] }
export interface Ranked {
  // Every seed that gives something and has every must, best first.
  seeds: Seed[]
  // One seed, whether or not it's among them. `rank` (1 is best) is null when it isn't.
  mine: { rank: number | null, seed: Seed } | null
}

export function keyOf (t: Timeless, row: TimelessRow): string {
  return row.stats.map(s => t.file.stats[s[0]]).join('+')
}

// Whether a passive of this kind turns out the same whatever the seed.
function always (t: Timeless, jewel: JewelId, type: PassiveType): boolean {
  if (type === 5) return !JEWELS[jewel].path
  const { small, notable } = JEWELS[jewel]
  const rows = type === 3 ? [...(notable ? t.pool('skills', jewel, 3).rows : []), ...(notable < 100 ? t.pool('adds', jewel, 3).rows : [])] : t.pool(small[type - 1] ? 'skills' : 'adds', jewel, type).rows
  return rows.length === 1 && rows[0].stats.every(([, lo, hi]) => lo === hi)
}

// The kinds of passive whose stats depend on the seed.
export function seededTypes (t: Timeless, jewel: JewelId): PassiveType[] {
  return ([1, 2, 3, 5] as const).filter(type => !always(t, jewel, type))
}

export function statOptions (t: Timeless, jewel: JewelId): StatOption[] {
  const out = new Map<string, StatOption>()
  for (const type of seededTypes(t, jewel)) {
    for (const row of [...t.pool('skills', jewel, type).rows, ...t.pool('adds', jewel, type).rows]) {
      // Might and Legacy of the Vaal have no stat of their own, only the additions.
      if (!row.stats.length || !row.lines.length) continue
      const key = keyOf(t, row)
      const had = out.get(key)
      if (had) had.lines = widest(had.lines, row.lines)
      if (!had) { out.set(key, { key, name: row.name ?? '', lines: row.lines, types: [type], icon: row.icon }); continue }
      if (!had.types.includes(type)) had.types.push(type)
      if (had.name !== (row.name ?? '')) had.name = ''
    }
  }
  return [...out.values()]
}

// One stat's text on two kinds of passive, "+(9-12) to maximum Life" on small
// ones and "+(21-30)" on notables, as the range over both.
const NUMBER = /\(([\d.]+)-([\d.]+)\)|[\d.]+/g
function widest (a: string[], b: string[]): string[] {
  const shape = (l: string[]) => l.join('\n').replace(NUMBER, '#')
  if (shape(a) !== shape(b)) return a
  const other = [...b.join('\n').matchAll(NUMBER)]
  const span = (m: RegExpMatchArray) => m[1] ? [Number(m[1]), Number(m[2])] : [Number(m[0]), Number(m[0])]
  let i = 0
  return a.join('\n').replace(NUMBER, (...m) => {
    const all = [...span(m as unknown as RegExpMatchArray), ...span(other[i++])]
    const [lo, hi] = [Math.min(...all), Math.max(...all)]
    return lo === hi ? m[0] : `(${lo}-${hi})`
  }).split('\n')
}

// The best roll of a stat is its biggest: "(15-20)% reduced" is held as -20 to -15.
const ends = ([, lo, hi]: [number, number, number]) => Math.abs(lo) <= Math.abs(hi) ? [Math.abs(lo), Math.abs(hi)] : [Math.abs(hi), Math.abs(lo)]

// The best roll of each of a stat's numbers on any passive that can have it.
// Null: it's always the same.
export function bestOf (rows: readonly TimelessRow[]): Array<number | null> {
  return rows[0].stats.map((_, i) => {
    const all = rows.flatMap(r => ends(r.stats[i]))
    return Math.min(...all) === Math.max(...all) ? null : Math.max(...all)
  })
}

// The rolls as a share of the best ones, over the stats that roll.
export function rollPart (c: Change, best = bestOf([c.row])): number {
  const parts = best.flatMap((top, i) => top == null ? [] : [Math.abs(c.rolls[i]) / top])
  return parts.length ? parts.reduce((n, p) => n + p, 0) / parts.length : 1
}

// "(7-12)% increased Fire Damage" with its roll in place of the range. A range
// goes to the stat whose ends fit it best, since the text can list them in
// another order and show one at a fraction of its size (per minute as per second).
export function rolledLines (c: Change): string[] {
  const left = c.row.stats.flatMap((s, i) => s[2] > s[1] ? [{ lo: ends(s)[0], hi: ends(s)[1], v: Math.abs(c.rolls[i]) }] : [])
  return c.row.lines.map(l => l.replace(/\((-?)([\d.]+)-(-?)([\d.]+)\)/g, (range, sign: string, a: string, sign2: string, b: string) => {
    if (!left.length) return range
    const [x, y] = [Number(a), Number(b)].sort((m, n) => m - n)
    const off = (r: { lo: number, hi: number }) => Math.abs(r.lo / r.hi - x / y) + (r.hi === y ? 0 : 0.001)
    const best = left.reduce((m, r, i) => off(r) < off(left[m]) ? i : m, 0)
    const [r] = left.splice(best, 1)
    return (sign || sign2) + String(Math.round(r.v * y / r.hi * 10) / 10)
  }))
}

export interface ScanAsk {
  jewel: JewelId
  socket: number
  // The passives that count. An Abyss jewel changes those of them its seed reaches.
  nodes: Iterable<number>
  // The wanted stats' keys.
  keys: readonly string[]
  // Zorath's jewel: your ascendancy. Each seed also changes one of its
  // notables, which counts when it's among `nodes`.
  ascendancy?: string | null
}

// Works in short stretches, so the overlay keeps drawing. Null when `alive`
// says the answer is no longer wanted.
const STRETCH_MS = 12
const rest = () => new Promise<void>(resolve => { setTimeout(resolve) })

export async function scan (t: Timeless, ask: ScanAsk, alive: () => boolean = () => true): Promise<Scan | null> {
  const rule = JEWELS[ask.jewel]
  const place = new Map(ask.keys.map((k, i) => [k, i]))
  const wanted = new Map<TimelessRow, number>()
  const rowsOf: TimelessRow[][] = ask.keys.map(() => [])
  // Only kinds of passive that can give a wanted stat are worked out.
  const types = new Set<PassiveType>()
  for (const type of seededTypes(t, ask.jewel)) {
    for (const row of [...t.pool('skills', ask.jewel, type).rows, ...t.pool('adds', ask.jewel, type).rows]) {
      const at = place.get(keyOf(t, row))
      if (at == null || !row.stats.length) continue
      wanted.set(row, at)
      rowsOf[at].push(row)
      types.add(type)
    }
  }
  const all = [...new Set(ask.nodes)].filter(id => types.has(t.typeFor(ask.jewel, id)!))
  const nodes = all.filter(id => t.typeFor(ask.jewel, id) !== 5)
  const mine = new Set(all.filter(id => !nodes.includes(id)))
  const best = rowsOf.map(rows => rows.length ? bestOf(rows) : [])
  const out: Scan = new Map()
  const look = (node: number, at: number) => {
    const r = t.result(ask.jewel, node, rule.min + at * rule.step)
    if (!r) return
    for (const c of r.skill ? [r.skill, ...r.adds] : r.adds) {
      const want = wanted.get(c.row)
      if (want == null) continue
      let hits = out.get(at)
      if (!hits) out.set(at, hits = [])
      const same = hits.find(h => h.node === node && h.want === want)
      const part = rollPart(c, best[want])
      if (same) { same.part += part; same.lines.push(...rolledLines(c)) } else hits.push({ want, node, part, lines: rolledLines(c) })
    }
  }
  const count = (rule.max - rule.min) / rule.step + 1
  const inScope = new Set(nodes)
  const asc = mine.size ? ask.ascendancy : null
  if (!nodes.length && !asc) return out
  let until = performance.now() + STRETCH_MS
  for (let at = 0; at < count; at++) {
    if (rule.spreads) {
      for (const node of t.spread(ask.socket, rule.min + at * rule.step)) if (inScope.has(node)) look(node, at)
    } else for (const node of nodes) look(node, at)
    const picked = asc ? t.ascendancyPick(asc, rule.min + at * rule.step) : null
    if (picked != null && mine.has(picked)) look(picked, at)
    if (performance.now() < until) continue
    await rest()
    if (!alive()) return null
    until = performance.now() + STRETCH_MS
  }
  return out
}

export function rank (jewel: JewelId, found: Scan, wants: ReadonlyArray<Pick<Want, 'weight' | 'must'>>, mine?: number | null, keep: (seed: number) => boolean = () => true): Ranked {
  const { min, step } = JEWELS[jewel]
  const seeds: Seed[] = []
  const seedAt = (at: number, hits: Hit[]): Seed => {
    const score = hits.reduce((n, h) => n + (wants[h.want]?.weight ?? 0) * h.part, 0)
    return { seed: min + at * step, score: Math.round(score * 10) / 10, hits }
  }
  for (const [at, hits] of found) {
    if (wants.some((w, i) => w.must && !hits.some(h => h.want === i))) continue
    if (!keep(min + at * step)) continue
    seeds.push(seedAt(at, hits))
  }
  // Ties: more passives first, then the lower seed, so the order never jumps.
  seeds.sort((a, b) => b.score - a.score || b.hits.length - a.hits.length || a.seed - b.seed)
  if (mine == null) return { seeds, mine: null }
  const at = (mine - min) / step
  const own = seeds.find(s => s.seed === mine) ?? seedAt(at, found.get(at) ?? [])
  // Seeds that score the same share a rank.
  return { seeds, mine: { rank: seeds.includes(own) ? seeds.findIndex(s => s.score === own.score) + 1 : null, seed: own } }
}
