// Map mods in PoE 2: waystone and precursor tablet mods. Pure logic, no Vue.
// Loaded only in PoE 2 (dynamic import), so PoE 1 never carries it.
//
// The mod list comes from public/data/poe2/waystone-mods.json (built from
// poe2db by scripts/build-poe2-waystone-mods.mjs). A mod is matched by its
// lines with every number as "#", the same way the data writes them, so the
// rating of a family covers all its tiers.
import type { ModRating, Verdict } from '../rules'

export type RewardKey = 'rarity' | 'pack' | 'waystones' | 'magicRare' | 'effect'
export type ModSource = 'waystone' | 'desecrated'

export interface WaystoneFamily {
  lines: string[]
  kind: 'P' | 'S'
  source: ModSource
  // What the mod adds to the waystone, in % ("15% more Waystones found").
  rewards: Partial<Record<RewardKey, number>>
  // Each tier's rolls, weakest first: [[min, max], ...] per number.
  tiers?: Array<Array<[number, number]>>
}

export interface TabletMod {
  lines: string[]
  kind: 'P' | 'S'
  name: string
  rolls: Array<[number, number]>
  // The tablet types it rolls on; null = every type.
  tablets: string[] | null
}

export interface WaystoneData {
  v: number
  built: string
  waystone: WaystoneFamily[]
  tablet: TabletMod[]
}

// A family's key: its first line, which is what ratings are stored under.
export const familyKey = (f: { lines: string[] }) => f.lines[0]

// "18(15-19)% of Damage" and "Shocked Ground — Unscalable Value" as the game
// copies them, down to the data's "#% of Damage".
export function modTemplate (line: string): string {
  return line
    .replace(/\s+—\s+Unscalable Value$/, '')
    .replace(/\s*\((?:augmented|desecrated|fractured|implicit|enchant|crafted)\)$/, '')
    .replace(/(\d)\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)/g, '$1')
    .replace(/\+?\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)|[+-]?\d+(?:\.\d+)?/g, '#')
    .trim()
}

export interface LineMatch<T> {
  line: string
  mod: T | null
}

function indexBy<T extends { lines: string[] }> (mods: T[]): Map<string, T> {
  const idx = new Map<string, T>()
  for (const m of mods) {
    for (const l of m.lines) if (!idx.has(l)) idx.set(l, m)
  }
  return idx
}

const indexCache = new WeakMap<object, Map<string, any>>()
function cachedIndex<T extends { lines: string[] }> (mods: T[]): Map<string, T> {
  let idx = indexCache.get(mods)
  if (!idx) { idx = indexBy(mods); indexCache.set(mods, idx) }
  return idx
}

// The modifier lines of a copied item: the section after "Item Level", with the
// advanced copy's "{ Prefix Modifier ... }" headers and flavour text left out.
export function modLines (text: string): string[] {
  const sections = text.replace(/\r/g, '').split(/\n-{8}\n/)
  const out: string[] = []
  for (const sec of sections) {
    const lines = sec.split('\n').map(l => l.trim()).filter(Boolean)
    if (!lines.length) continue
    if (/^(Item Class|Rarity):/.test(lines[0])) continue
    if (lines.some(l => /^[A-Z][A-Za-z ]+: [+-]?\d/.test(l) && !l.startsWith('{'))) continue
    if (lines.length === 1 && /^(Corrupted|Unidentified|Mirrored)$/.test(lines[0])) continue
    if (lines.some(l => l.startsWith('Can be used in') || l.startsWith('Can be used in a Map Device'))) continue
    for (const l of lines) {
      if (l.startsWith('{')) continue
      out.push(l)
    }
  }
  return out
}

// Each mod line matched to its family, one entry per family (a two-line mod
// shows once). Lines no family has stay as unknown entries.
export function matchMods<T extends { lines: string[] }> (lines: string[], mods: T[]): Array<LineMatch<T>> {
  const idx = cachedIndex(mods)
  const out: Array<LineMatch<T>> = []
  const seen = new Set<T>()
  for (const line of lines) {
    const mod = idx.get(modTemplate(line)) ?? null
    if (mod) {
      if (seen.has(mod)) continue
      seen.add(mod)
    }
    out.push({ line, mod })
  }
  return out
}

export interface RatedLine<T> extends LineMatch<T> {
  rating: ModRating
}

export function rateLines<T extends { lines: string[] }> (matches: Array<LineMatch<T>>, ratings: Record<string, ModRating>): Array<RatedLine<T>> {
  return matches.map(m => ({ ...m, rating: (m.mod && ratings[familyKey(m.mod)]) || 'ok' }))
}

// Any Bad mod skips the waystone; any Care mod is a careful run. The same
// words as PoE 1's card (VERDICT_LABEL: Dangerous, Risky, Safe).
export function verdictOf (rated: Array<{ rating: ModRating }>): Verdict {
  if (rated.some(r => r.rating === 'deadly')) return 'skip'
  if (rated.some(r => r.rating === 'warn')) return 'careful'
  return 'run'
}

// A fresh profile's ratings, like PoE 1's: the two mods most builds have to
// watch, nothing else.
export function defaultWaystoneRatings (): Record<string, ModRating> {
  return {
    '#% maximum Player Resistances': 'warn',
    'Players have #% less Recovery Rate of Life and Energy Shield': 'warn'
  }
}

// A reward's words, as the tooltip line says it ("15% more Waystones found").
export const REWARD_WORD: Record<RewardKey, string> = {
  rarity: 'Item Rarity',
  pack: 'Pack Size',
  waystones: 'Waystones found',
  magicRare: 'Magic and Rare Monsters',
  effect: 'Monster Effectiveness'
}

// "5–9" for one number, "80–120 / 11–15" for a two-number mod.
export function rollText (rolls: Array<[number, number]>): string {
  return rolls.map(([a, b]) => a === b ? String(a) : `${a}–${b}`).join(' / ')
}
