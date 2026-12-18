// Gilded runes in the Runeshape Combinations panel (PoE 2, Runes of Aldur).
// A gilded rune carries over to the next Remnant; this names each one and
// says which to take: the row's reward name plus the rune's place in the row
// names it from the game's Combinations table, and the glyph's hash names it
// when the reward can't be read. Ported from Guy's RuneTracker.
import runeData from './data/runes.json'
import seedData from './data/seed.json'
import { compact, editDistance, normalizeWords } from './text'
import { dataFileUrl, onSharedDataChange } from '../app/live-data'

export interface RuneDef {
  id: string
  name: string
  effect: string
  // RuneTracker's shipped priority: higher is more worth carrying.
  weight: number
  tier?: 'blue' | 'purple' | 'gold'
  icon?: boolean
}

export const RUNES = runeData.runes as RuneDef[]
const BY_ID = new Map(RUNES.map(r => [r.id, r]))

export function runeById (id: string | null | undefined): RuneDef | null {
  return id ? BY_ID.get(id) ?? null : null
}

export function runeIconUrl (id: string): string | null {
  return BY_ID.get(id)?.icon ? `/images/runeshape/${id}.png` : null
}

// Above this weight a rune is marked "more valuable" (gold glow).
export const HIGH_VALUE_WEIGHT = 2
// A glyph nobody has named, by its colour (RuneTracker's defaults).
const UNKNOWN_WEIGHT = 1
const BLUE_WEIGHT = 0.5
const PURPLE_WEIGHT = 1
// dHash bits a glyph may differ from a shipped sprite and still be that rune.
const HASH_MATCH_BITS = 8

interface Combination { name: string, level: number, quantity: number, runes: string[] }
export interface CombinationTable { combinations: Array<[string, number, number, string[]]> }
// The game's Combinations table (public/data/runeshape-combinations.json):
// fetched when Expedition Solver starts, out of the app's JS. Until it
// arrives no rune is named from its reward.
const COMBOS_BY_KEY = new Map<string, Combination[]>()

export function setCombinations (table: CombinationTable | null): void {
  COMBOS_BY_KEY.clear()
  for (const [name, level, quantity, runes] of table?.combinations ?? []) {
    const key = compact(name)
    if (!key) continue
    const c = { name, level, quantity, runes }
    const list = COMBOS_BY_KEY.get(key)
    if (list) list.push(c)
    else COMBOS_BY_KEY.set(key, [c])
  }
}

let loading: Promise<void> | undefined
onSharedDataChange(() => { if (loading) { loading = undefined; loadCombinations().catch(() => {}) } })
export function loadCombinations (): Promise<void> {
  loading ??= fetch(dataFileUrl('runeshape-combinations.json'))
    .then(async r => {
      if (!r.ok) throw new Error(`runeshape-combinations.json: HTTP ${r.status}`)
      setCombinations(await r.json() as CombinationTable)
    })
    .catch(() => { loading = undefined })
  return loading
}

// "10x Divine Orb", "Uncut Skill Gem (Level 19)", "Divine Orb x10".
export function parseRewardText (text: string): { key: string, name: string, level: number, quantity: number } {
  let t = text.trim()
  let level = 0
  const lv = /\blevel\s*(\d{1,2})\b/i.exec(t)
  if (lv) level = Number(lv[1])
  const colon = t.lastIndexOf(':')
  if (colon >= 0 && colon < t.length - 1) t = t.slice(colon + 1)
  t = t.replace(/\(?\blevel\s*\d{1,2}\b\)?/ig, ' ').trim()
  let quantity = 0
  // OCR reads 0 as O and 1 as I or l in the stack size now and then.
  // At 1440p a "1" also reads as "i", or drops out, leaving "x Chaos Orb".
  const digits = (d: string) => Number(d.replace(/[Oo]/g, '0').replace(/[Iil|]/g, '1'))
  const lead = /^\s*(\d[\dOoIl|]{0,2}|[Iil|]\d{0,2})?\s*[xX×]\s+/.exec(t)
  const trail = /\s+[xX×]\s*(\d[\dOoIl|]{0,2})\s*$/.exec(t)
  if (lead) {
    quantity = lead[1] ? digits(lead[1]) : 1
    t = t.slice(lead[0].length)
  } else if (trail) {
    quantity = digits(trail[1])
    t = t.slice(0, trail.index)
  }
  return { key: compact(t), name: t.trim(), level, quantity }
}

function combosFor (key: string): Combination[] {
  const exact = COMBOS_BY_KEY.get(key)
  if (exact) return exact
  const max = key.length >= 8 ? 2 : 1
  const out: Combination[] = []
  for (const [k, list] of COMBOS_BY_KEY) {
    if (Math.abs(k.length - key.length) <= max && editDistance(key, k, max) >= 0) out.push(...list)
  }
  return out
}

// The table names a leveled gem with its level ("Uncut Skill Gem (Level 19)",
// key "uncutskillgemlevel19"), while the read's key drops it: look that up first.
function combosForRead (key: string, level: number): Combination[] {
  if (level > 0) {
    const leveled = combosFor(`${key}level${level}`)
    if (leveled.length) return leveled
  }
  return combosFor(key)
}

// The reward's own name and stack, as the Combinations table spells it, for
// pricing it ("10x Divlne 0rb" gives Divine Orb x10). Null when unknown.
export function rewardOf (rowText: string | null | undefined): { name: string, quantity: number } | null {
  if (!rowText?.trim()) return null
  const { key, level, quantity } = parseRewardText(rowText)
  if (!key) return null
  const list = combosForRead(key, level)
  if (list.some(c => c.name !== list[0].name)) return null
  if (list.length) return { name: list[0].name, quantity: Math.max(1, quantity) }
  // A leveled gem off the table isn't priced as the plain gem.
  if (level > 0) return null
  // A clipped read ("ater Regal O"): the one table name that holds it.
  if (key.length >= 6) {
    const names = new Set<string>()
    for (const [k, l] of COMBOS_BY_KEY) if (k.includes(key)) names.add(l[0].name)
    if (names.size === 1) return { name: [...names][0], quantity: Math.max(1, quantity) }
  }
  // Not in the table (runes added since): priced by the name as read, in the
  // game's casing ("Ancient Rune of Blades").
  const name = gameCase(parseRewardText(rowText).name)
  return name.length > 3 ? { name, quantity: Math.max(1, quantity) } : null
}

function gameCase (name: string): string {
  return name.split(/\s+/).filter(Boolean)
    .map((w, i) => i > 0 && /^(of|the|and)$/i.test(w) ? w.toLowerCase() : w[0].toUpperCase() + w.slice(1))
    .join(' ')
}

// The rune at `cellIndex` of a row whose reward reads `rowText` and that has
// `cellCount` cells, or null when the table can't say for sure.
export function lookupCombination (rowText: string | null | undefined, cellCount: number, cellIndex: number): string | null {
  if (!rowText?.trim() || cellIndex < 0) return null
  const { key, level, quantity } = parseRewardText(rowText)
  if (!key) return null
  let list = combosForRead(key, level)
  if (cellCount > 0) list = list.filter(c => c.runes.length === cellCount)
  // "1x Divine Orb" is the single-orb recipe, listed with no stack at all.
  if (quantity > 0) list = list.filter(c => c.quantity === quantity || (quantity === 1 && c.quantity === 0))
  if (level > 0) {
    const byLevel = list.filter(c => c.level === level)
    if (byLevel.length) list = byLevel
  }
  if (!list.length) return null
  let rune: string | null = null
  for (const c of list) {
    if (cellIndex >= c.runes.length) return null
    const id = c.runes[cellIndex]
    if (rune == null) rune = id
    else if (rune !== id) return null
  }
  return rune
}

const SEED = (seedData.bindings as Array<[string, number, string]>).map(([hash, hue, rune]) => ({ hash: BigInt('0x' + hash), hue, rune }))

function popcount (x: bigint): number {
  let n = 0
  while (x) { x &= x - 1n; n++ }
  return n
}

// A glyph you named yourself: [hash, hue, rune id].
export type NamedGlyph = [string, number, string]

// The shipped sprite (or one you named) closest to this glyph's hash, same
// colour bucket, if it's close enough. Yours win a tie.
export function matchGlyph (hash: string, hue: number, named: NamedGlyph[] = []): string | null {
  let h: bigint
  try { h = BigInt('0x' + hash) } catch { return null }
  let best: string | null = null
  let bestBits = HASH_MATCH_BITS + 1
  for (const [nh, hueN, rune] of named) {
    if (hueN !== hue) continue
    let n: bigint
    try { n = BigInt('0x' + nh) } catch { continue }
    const bits = popcount(h ^ n)
    if (bits < bestBits) { best = rune; bestBits = bits }
  }
  for (const s of SEED) {
    if (s.hue !== hue) continue
    const bits = popcount(h ^ s.hash)
    if (bits < bestBits) { best = s.rune; bestBits = bits }
  }
  return best
}

function unknownWeight (hue: number): number {
  if (hue === 6 || hue === 7) return BLUE_WEIGHT
  if (hue === 8 || hue === 9) return PURPLE_WEIGHT
  return UNKNOWN_WEIGHT
}

// What the vision worker found in one Combinations row (window fractions).
export interface ScannedKey {
  cellIndex: number
  cellCount: number
  rect: { x: number, y: number, width: number, height: number }
  hash: string
  hue: number
}

export interface ScannedRow {
  text: string
  textRect: { x: number, y: number, width: number, height: number }
  cellCount: number
  keys: ScannedKey[]
}

export type RuneMark = 'carried' | 'new' | 'valuable'

export interface ScoredKey extends ScannedKey {
  runeId: string | null
  // What carrying it is tracked by: the rune, or its glyph when unnamed.
  carryId: string
  weight: number
  mark: RuneMark
  topPick: boolean
}

export interface ScoredRow extends ScannedRow {
  keys: ScoredKey[]
  score: number
  best: boolean
}

export interface RuneSettings {
  // Rune id to weight, for the ones changed from the shipped list.
  weights: Record<string, number>
  // Rune ids (or "glyph:<hash>") carried this run.
  carried: string[]
  // Glyphs you named.
  glyphs?: NamedGlyph[]
}

export function runeWeight (id: string, settings: Pick<RuneSettings, 'weights'>): number {
  const own = settings.weights[id]
  if (typeof own === 'number' && Number.isFinite(own)) return own
  return BY_ID.get(id)?.weight ?? UNKNOWN_WEIGHT
}

// Names and marks every gilded rune, and stars the best one to take: from the
// row whose new runes add up to the most, its heaviest new rune.
export function scoreRows (rows: ScannedRow[], settings: RuneSettings): ScoredRow[] {
  const carried = new Set(settings.carried)
  const scored: ScoredRow[] = rows.map(row => {
    const counted = new Set<string>()
    let score = 0
    const keys = row.keys.map((k): ScoredKey => {
      const runeId = lookupCombination(row.text, k.cellCount, k.cellIndex) ?? matchGlyph(k.hash, k.hue, settings.glyphs)
      const carryId = runeId ?? `glyph:${k.hash}`
      const weight = runeId ? runeWeight(runeId, settings) : unknownWeight(k.hue)
      const isCarried = carried.has(carryId)
      if (!isCarried && !counted.has(carryId)) {
        counted.add(carryId)
        score += weight
      }
      return { ...k, runeId, carryId, weight, mark: isCarried ? 'carried' : weight > HIGH_VALUE_WEIGHT ? 'valuable' : 'new', topPick: false }
    })
    return { ...row, keys, score, best: false }
  })
  // Only star a pick when the weights on screen differ: with everything equal
  // (nothing named yet), any star would be made up.
  const weights = new Set(scored.flatMap(r => r.keys.filter(k => k.mark !== 'carried').map(k => Math.round(k.weight * 1e6))))
  if (weights.size < 2) return scored
  let pick = -1
  for (let i = 0; i < scored.length; i++) {
    if (scored[i].score > 0 && (pick < 0 || beats(scored[i], scored[pick]))) pick = i
  }
  if (pick < 0) return scored
  const row = scored[pick]
  let badge = -1
  row.keys.forEach((k, i) => {
    if (k.mark === 'carried') return
    if (badge < 0 || k.weight > row.keys[badge].weight || (k.weight === row.keys[badge].weight && k.rect.x < row.keys[badge].rect.x)) badge = i
  })
  if (badge >= 0) {
    row.keys[badge].topPick = true
    row.best = true
  }
  return scored
}

function bestNew (row: ScoredRow): number {
  return Math.max(0, ...row.keys.filter(k => k.mark !== 'carried').map(k => k.weight))
}

function beats (a: ScoredRow, b: ScoredRow): boolean {
  if (Math.abs(a.score - b.score) > 1e-9) return a.score > b.score
  const ab = bestNew(a)
  const bb = bestNew(b)
  if (Math.abs(ab - bb) > 1e-9) return ab > bb
  return a.textRect.y < b.textRect.y
}

// A socketed rune's tooltip, read on the carry key: which rune it names.
// After RuneTracker's RuneTooltipReader: the line above "Runes gain …", then
// lines ending in "Rune", trying each with its first words dropped too (OCR
// junk in front). Tighter than RuneTracker's 3 edits: PoE 2's own socketable
// runes are named alike ("Iron Rune" is 2 from Moon Rune, "Storm Rune" 2 from
// Stone Rune), so 1 edit for a short name, 2 for a long one.
const RUNE_NAMES = RUNES.map(r => [normalizeWords(r.name), r] as const)
const tipMaxDistance = (name: string) => name.length >= 12 ? 2 : 1

function bestRuneIn (line: string): RuneDef | null {
  const words = normalizeWords(line).split(' ').filter(Boolean)
  let best: RuneDef | null = null
  let bestD = Infinity
  for (let skip = 0; skip < words.length; skip++) {
    const cand = words.slice(skip).join(' ')
    for (const [name, rune] of RUNE_NAMES) {
      const d = editDistance(cand, name, tipMaxDistance(name))
      if (d < 0 || d >= bestD) continue
      best = rune
      bestD = d
      if (d === 0) return best
    }
  }
  return best
}

export function runeFromTooltip (lines: string[]): RuneDef | null {
  const tried = new Set<number>()
  const order: number[] = []
  const norm = lines.map(normalizeWords)
  for (let i = 1; i < lines.length; i++) {
    if (editDistance(norm[i].slice(0, 10), 'runes gain', 2) >= 0 || norm[i].endsWith(' gain')) order.push(i - 1)
  }
  for (let i = 0; i < lines.length; i++) {
    const last = norm[i].split(' ').pop() ?? ''
    if (editDistance(last, 'rune', 1) >= 0) order.push(i)
  }
  for (const i of order) {
    if (tried.has(i)) continue
    tried.add(i)
    const hit = bestRuneIn(lines[i])
    if (hit) return hit
  }
  return null
}

// The price to mark as the best pick among the rewards on screen: the highest,
// when two or more are priced and they aren't all the same (then none stands
// out). Within half a percent counts as the same.
export function bestPriceOf (prices: Array<number | null>): number | null {
  const known = prices.filter((p): p is number => p != null && p > 0)
  if (known.length < 2) return null
  const max = Math.max(...known)
  return known.some(p => p < max * 0.995) ? max : null
}
