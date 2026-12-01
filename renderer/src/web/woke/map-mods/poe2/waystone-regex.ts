// The PoE 2 stash search for waystones and tablets: Bad mods are left out (or
// lit up), Want mods looked for, and a waystone's four numbers held to a
// minimum. Builds on PoE 1's token finder (regex.ts), which is pure.
import { MAX_SEARCH_LENGTH, atLeast, buildMapRegex } from '../regex'
import type { MapRegexResult } from '../regex'
import type { ModRating } from '../rules'

export type WaystoneMin = 'rarity' | 'pack' | 'waystones' | 'revives'
export const WAYSTONE_MINS: WaystoneMin[] = ['rarity', 'pack', 'waystones', 'revives']
export const MIN_WORD: Record<WaystoneMin, string> = { rarity: 'Rarity', pack: 'Pack', waystones: 'Waystones', revives: 'Revives' }
export const MIN_TITLE: Record<WaystoneMin, string> = {
  rarity: 'Item Rarity at least this, in %',
  pack: 'Pack Size at least this, in %',
  waystones: 'Waystone Drop Chance at least this, in %',
  revives: 'Revives Available at least this many'
}

// The tail of each waystone number line, picked so it matches only that line:
// "Item Rarity: +56%" (not "Monster Rarity"), "Pack Size: +15%",
// "Waystone Drop Chance: +125%", "Revives Available: 2". The plus is a real
// "\+", so "Item Rarity: -60%" never meets a minimum.
const MIN_PREFIX: Record<WaystoneMin, string> = {
  rarity: 'em rarity: \\+',
  pack: 'ck size: \\+',
  waystones: 'op chance: \\+',
  revives: 'ives available: '
}

// Non-mod text on a waystone or tablet tooltip; mod tokens must not match it.
export const POE2_TOOLTIP_LINES = [
  'item class: waystones',
  'item class: tablet',
  'rarity: rare',
  'rarity: magic',
  'rarity: normal',
  'waystone (tier 16)',
  'waystone tier: 16',
  'revives available: 2',
  'item rarity: +100%',
  'pack size: +100%',
  'magic monsters: +100%',
  'rare monsters: +100%',
  'monster rarity: +100%',
  'monster effectiveness: +100%',
  'waystone drop chance: +100%',
  'item level: 80',
  'corrupted',
  'unidentified',
  'rarity: unique',
  'can be used in a map device, allowing you to enter a map. waystones can only be used once.',
  'can be used in a personal map device to add modifiers to a map.',
  '10 uses remaining',
  'note: ~price 1 exalted',
  'breach tablet', 'delirium tablet', 'ritual tablet', 'expedition tablet', 'abyss tablet', 'irradiated tablet', 'overseer tablet', 'temple tablet',
  'precursor tablet',
  // Tablet implicits (poe2db, 0.5): the tablet's type, on every one of that type.
  'adds abysses to a map',
  'adds an otherworldy breach to a map',
  'adds a mirror of delirium to a map',
  'adds a kalguuran expedition to a map',
  'adds irradiated to a map',
  'empowers the map boss of a map',
  'adds ritual altars to a map',
  'adds vaal beacons to a map'
]

export interface WaystoneSearchInput {
  ratings: Record<string, ModRating>
  // Every mod line of the tab, so tokens stay unique.
  universe: string[]
  // Affix names that show on the item ("of Madness", "Crystallised" on a
  // magic tablet): tokens must not match them either.
  names?: string[]
  highlight: 'good' | 'bad'
  mins?: Partial<Record<WaystoneMin, number>>
  autoTrim?: boolean
  // Shortest token. Tablets pass TABLET_MIN_TOKEN.
  minToken?: number
}

// Rare waystone names can't be listed, so tokens are longer than PoE 1's map
// ones: 4 letters could sit inside a name word ("cent" in a "... Ascent"), so
// 5 (pick A, WOKEPOET-869; costs about a letter per rated mod).
const MIN_TOKEN = 5
// Rare tablet names hid short tokens ("mens" in "Interdimensional Directive"
// read as the Omens mod): tablets take longer ones (pick A, WOKEPOET-869).
// A mod with no unique token that long still falls back to a shorter one.
export const TABLET_MIN_TOKEN = 6

// "at least n", with four-digit numbers too (Waystone Drop Chance can pass 999%).
export function atLeastAny (n: number): string {
  return atLeast(n, 4)
}

export function waystoneSearch (input: WaystoneSearchInput): MapRegexResult {
  const avoid: string[] = []
  const want: string[] = []
  for (const [m, r] of Object.entries(input.ratings)) {
    if (r === 'deadly') avoid.push(m)
    else if (r === 'good') want.push(m)
  }
  // The minimums first: Trim to fit leaves room for them.
  const mins: string[] = []
  if (input.highlight === 'good') {
    for (const key of WAYSTONE_MINS) {
      const v = input.mins?.[key]
      if (v && v > 0) mins.push(`"${MIN_PREFIX[key]}${key === 'waystones' ? atLeastAny(v) : atLeast(v)}${key === 'revives' ? '' : '%'}"`)
    }
  }
  const extra = [...POE2_TOOLTIP_LINES, ...(input.names ?? []).filter(Boolean).map(n => n.toLowerCase())]
  const minsLength = mins.reduce((n, m) => n + m.length + 1, 0)
  const budget = MAX_SEARCH_LENGTH - minsLength
  const build = (av: string[], wa: string[]) => {
    const res = buildMapRegex({ avoid: av, want: wa, mins: {}, highlight: input.highlight }, input.universe, extra, input.minToken ?? MIN_TOKEN)
    const text = [res.text, ...mins].filter(Boolean).join(' ')
    return { ...res, text, length: text.length, tooLong: text.length > MAX_SEARCH_LENGTH }
  }
  let cur = { avoid, want }
  let res = build(cur.avoid, cur.want)
  const dropped: string[] = []
  // As PoE 1's Trim to fit: wanted mods go first, then avoided ones, longest
  // token first, until the search (minimums included) fits.
  if (input.autoTrim && budget > 0) {
    while (res.length > MAX_SEARCH_LENGTH) {
      const pool = cur.want.length && input.highlight === 'good' ? cur.want : cur.avoid
      if (!pool.length) break
      const pick = [...pool].sort((x, y) => (res.tokens[y]?.length ?? 0) - (res.tokens[x]?.length ?? 0))[0]
      dropped.push(pick)
      cur = { avoid: cur.avoid.filter(m => m !== pick), want: cur.want.filter(m => m !== pick) }
      res = build(cur.avoid, cur.want)
    }
  }
  return { ...res, dropped }
}
