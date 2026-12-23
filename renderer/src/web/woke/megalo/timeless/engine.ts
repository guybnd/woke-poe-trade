// What a Timeless jewel's seed does to each passive, worked out as the game
// does: a small random generator started from the passive's id and the seed
// picks what it becomes, and an Abyss jewel's (Eye jewel's) seed also picks
// which passives it reaches. PoE 1 only. Data: scripts/build-timeless-data.mjs.
// No app imports: the tests load it alone.

export type JewelId = 'vaal' | 'karui' | 'maraketh' | 'templar' | 'eternal' | 'kalguur' | 'tecrod' | 'ulaman' | 'kurgal' | 'amanamu'

// 1 a small attribute passive, 2 a small one, 3 a notable, 4 a keystone.
export type PassiveType = 1 | 2 | 3 | 4

export interface TimelessRow {
  id: string
  jewel: number
  types: number[]
  weight: number
  // A replacement's new name.
  name?: string
  // [stat, lowest roll, highest roll]
  stats: Array<[number, number, number]>
  // A replacement that is a handful of added stats (Might of the Vaal).
  add?: [number, number]
  lines: string[]
  // Its picture: a place in the file's `art`.
  icon?: number
}

export interface TimelessFile {
  patch: string
  stats: string[]
  // Pictures in public/images/timeless, by file name. A file from before them has none.
  art?: string[]
  // The conquerors' keystones, by name: which picture each has.
  keystones?: Record<string, number>
  skills: TimelessRow[]
  adds: TimelessRow[]
  // [id, type (0: a jewel leaves it alone), spread weight, linked ids]
  nodes: Array<[number, number, number, number[]]>
}

interface JewelRule {
  // The number the game's tables give it.
  n: number
  item: string
  base: string
  min: number
  max: number
  // The number on the jewel goes up in steps of this.
  step: number
  // Whether small attribute and small passives are replaced (else added to).
  small: [boolean, boolean]
  // The chance, in 101, that a notable is replaced.
  notable: number
  // Reaches passives by its seed, not by its ring.
  spreads?: true
}

const old = [true, true] as [boolean, boolean]
const added = [false, false] as [boolean, boolean]
export const JEWELS: Record<JewelId, JewelRule> = {
  vaal: { n: 1, item: 'Glorious Vanity', base: 'Timeless Jewel', min: 100, max: 8000, step: 1, small: old, notable: 100 },
  karui: { n: 2, item: 'Lethal Pride', base: 'Timeless Jewel', min: 10000, max: 18000, step: 1, small: added, notable: 0 },
  maraketh: { n: 3, item: 'Brutal Restraint', base: 'Timeless Jewel', min: 500, max: 8000, step: 1, small: added, notable: 0 },
  templar: { n: 4, item: 'Militant Faith', base: 'Timeless Jewel', min: 2000, max: 10000, step: 1, small: [true, false], notable: 20 },
  eternal: { n: 5, item: 'Elegant Hubris', base: 'Timeless Jewel', min: 2000, max: 160000, step: 20, small: old, notable: 100 },
  kalguur: { n: 6, item: 'Heroic Tragedy', base: 'Timeless Jewel', min: 100, max: 8000, step: 1, small: added, notable: 100 },
  tecrod: { n: 7, item: 'Festering Vengeance', base: 'Murderous Eye Jewel', min: 100, max: 8000, step: 1, small: old, notable: 0, spreads: true },
  ulaman: { n: 8, item: 'Extinguishing Grasp', base: 'Searching Eye Jewel', min: 100, max: 8000, step: 1, small: old, notable: 0, spreads: true },
  kurgal: { n: 9, item: 'Baleful Dominion', base: 'Hypnotic Eye Jewel', min: 100, max: 8000, step: 1, small: old, notable: 0, spreads: true },
  amanamu: { n: 10, item: 'Destructive Aspiration', base: 'Ghastly Eye Jewel', min: 100, max: 8000, step: 1, small: old, notable: 0, spreads: true }
}
export const JEWEL_IDS = Object.keys(JEWELS) as JewelId[]

// ---- the generator (TinyMT32, started from two numbers) ----

let s0 = 0
let s1 = 0
let s2 = 0
let s3 = 0

function step () {
  let a = s3
  let b = (s0 & 0x7FFFFFFF) ^ s1 ^ s2
  a ^= a << 1
  b ^= (b >>> 1) ^ a
  s0 = s1
  s1 = s2
  s2 = a ^ (b << 10)
  s3 = b
  if (b & 1) { s1 ^= 0x8F7011EE; s2 ^= 0xFC78FF1F }
}

const mix = new Int32Array(4)
function start (a: number, b: number) {
  mix[0] = 0x40336050; mix[1] = 0xCFA3723C; mix[2] = 0x3CAC5F6F; mix[3] = 0x3793FDFF
  let i = 1
  for (let r = 0; r < 7; r++) {
    let x = mix[i] ^ mix[(i + 1) & 3] ^ mix[(i + 3) & 3]
    x = Math.imul(x ^ (x >>> 27), 0x19660D)
    mix[(i + 1) & 3] += x
    x = (x + (r === 0 ? a : r === 1 ? b : 0) + i) | 0
    mix[(i + 2) & 3] += x
    mix[i] = x
    i = (i + 1) & 3
  }
  for (let r = 0; r < 4; r++) {
    let x = (mix[i] + mix[(i + 1) & 3] + mix[(i + 3) & 3]) | 0
    x = Math.imul(x ^ (x >>> 27), 0x5D588B65)
    mix[(i + 1) & 3] ^= x
    x = (x - i) | 0
    mix[(i + 2) & 3] ^= x
    mix[i] = x
    i = (i + 1) & 3
  }
  s0 = mix[0]; s1 = mix[1]; s2 = mix[2]; s3 = mix[3]
  for (let r = 0; r < 8; r++) step()
}

function next32 (): number {
  step()
  const b = (s0 + (s2 >>> 8)) | 0
  let a = s3 ^ b
  if (b & 1) a ^= 0x3793FDFF
  return a >>> 0
}

// 0 to n - 1. Draws past the last whole multiple of n are thrown away, so no
// number is likelier than another. It decides about 1 result in 50,000.
function below (n: number): number {
  const over = 0x100000000 - 0x100000000 % n
  let v = next32()
  while (v >= over) v = next32()
  return v % n
}

const roll = (lo: number, hi: number) => hi > lo ? lo + below(hi - lo + 1) : lo

// ---- one passive ----

export interface Change {
  row: TimelessRow
  rolls: number[]
}

export interface PassiveResult {
  // What it becomes, or null when the jewel only adds to it.
  skill: Change | null
  adds: Change[]
}

interface Pool { rows: TimelessRow[], total: number }

// How many passives a spread takes before it stops.
const SPREAD = 59

export class Timeless {
  private readonly pools = new Map<string, Pool>()
  private readonly links = new Map<number, number[]>()
  private readonly weight = new Map<number, number>()
  readonly types = new Map<number, PassiveType>()
  readonly file: TimelessFile

  constructor (file: TimelessFile) {
    this.file = file
    for (const [id, type, weight, to] of file.nodes) {
      this.links.set(id, to)
      this.weight.set(id, weight)
      if (type) this.types.set(id, type as PassiveType)
    }
  }

  // What a kind of passive can become ('skills') or be given ('adds').
  pool (which: 'skills' | 'adds', jewel: JewelId, type: PassiveType): Pool {
    const key = `${which}|${jewel}|${type}`
    let p = this.pools.get(key)
    if (!p) {
      const rows = this.file[which].filter(r => r.jewel === JEWELS[jewel].n && r.types.includes(type))
      p = { rows, total: rows.reduce((n, r) => n + r.weight, 0) }
      this.pools.set(key, p)
    }
    return p
  }

  // `seed`: the number on the jewel. Null for a keystone, or a passive no jewel changes.
  result (jewel: JewelId, node: number, seed: number): PassiveResult | null {
    const type = this.types.get(node)
    if (!type || type === 4) return null
    const rule = JEWELS[jewel]
    const n = seed / rule.step
    let replaced = type !== 3 ? rule.small[type - 1] : rule.notable >= 100
    if (type === 3 && rule.notable > 0 && rule.notable < 100) {
      start(node, n)
      replaced = below(101) < rule.notable
    }
    start(node, n)
    if (type === 3) below(101)
    if (!replaced) return { skill: null, adds: [this.addition(jewel, type)] }
    let sum = 0
    let row: TimelessRow | null = null
    for (const r of this.pool('skills', jewel, type).rows) {
      sum += r.weight
      if (below(sum) < r.weight) row = r
    }
    if (!row) return null
    const skill = { row, rolls: row.stats.map(([, lo, hi]) => roll(lo, hi)) }
    const count = row.add ? roll(row.add[0], row.add[1]) : 0
    return { skill, adds: Array.from({ length: count }, () => this.addition(jewel, type)) }
  }

  private addition (jewel: JewelId, type: PassiveType): Change {
    const pool = this.pool('adds', jewel, type)
    let r = below(pool.total)
    const row = pool.rows.find(a => { if (r < a.weight) return true; r -= a.weight; return false })!
    return { row, rolls: row.stats.map(([, lo, hi]) => roll(lo, hi)) }
  }

  // The passives an Abyss jewel changes from this socket: a walk that takes
  // one linked passive at a time, likelier ones first by weight. It also
  // takes sockets and ascendancy passives, which use up its steps.
  spread (socket: number, seed: number): number[] {
    const { links, weight } = this
    start(socket, seed)
    const seen = new Set<number>()
    const next: number[] = []
    const reached: number[] = []
    let total = 0
    const open = (id: number) => {
      for (const n of links.get(id) ?? []) {
        if (seen.has(n)) continue
        seen.add(n)
        next.push(n)
        total += weight.get(n)!
      }
    }
    open(socket)
    for (let taken = 0; taken < SPREAD && next.length; taken++) {
      let r = total > 1 ? below(total) : 0
      let i = 0
      while (r >= weight.get(next[i])!) r -= weight.get(next[i++])!
      const id = next[i]
      next.splice(i, 1)
      total -= weight.get(id)!
      if (this.types.has(id)) reached.push(id)
      open(id)
    }
    return reached
  }
}
