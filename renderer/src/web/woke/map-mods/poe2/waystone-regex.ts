// The PoE 2 stash search for waystones and tablets: Bad mods are left out (or
// lit up), Want mods looked for, and a waystone's four numbers held to a
// minimum. Builds on PoE 1's token finder (regex.ts), which is pure.
import { MAX_SEARCH_LENGTH, atLeast, buildMapRegex, buildTrimmedMapRegex } from '../regex'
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
// "Waystone Drop Chance: +125%", "Revives Available: 2". `.` is the `+`.
const MIN_PREFIX: Record<WaystoneMin, string> = {
  rarity: 'em rarity: .',
  pack: 'ck size: .',
  waystones: 'op chance: .',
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
  'can be used in a map device, allowing you to enter a map. waystones can only be used once.',
  '10 uses remaining',
  'breach tablet', 'delirium tablet', 'ritual tablet', 'expedition tablet', 'abyss tablet', 'irradiated tablet', 'overseer tablet',
  'precursor tablet'
]

export interface WaystoneSearchInput {
  ratings: Record<string, ModRating>
  // Every mod line of the tab, so tokens stay unique.
  universe: string[]
  highlight: 'good' | 'bad'
  mins?: Partial<Record<WaystoneMin, number>>
  autoTrim?: boolean
}

// Rare waystone names can't be listed, so tokens are a little longer than PoE
// 1's map ones.
const MIN_TOKEN = 4

export function waystoneSearch (input: WaystoneSearchInput): MapRegexResult {
  const avoid: string[] = []
  const want: string[] = []
  for (const [m, r] of Object.entries(input.ratings)) {
    if (r === 'deadly') avoid.push(m)
    else if (r === 'good') want.push(m)
  }
  const base = { avoid, want, mins: {}, highlight: input.highlight }
  const res = input.autoTrim
    ? buildTrimmedMapRegex(base, input.universe, POE2_TOOLTIP_LINES, () => 0, MIN_TOKEN)
    : buildMapRegex(base, input.universe, POE2_TOOLTIP_LINES, MIN_TOKEN)
  if (input.highlight === 'bad') return res
  const mins: string[] = []
  for (const key of WAYSTONE_MINS) {
    const v = input.mins?.[key]
    if (v && v > 0) mins.push(`"${MIN_PREFIX[key]}${atLeast(v)}${key === 'revives' ? '' : '%'}"`)
  }
  if (!mins.length) return res
  const text = [res.text, ...mins].filter(Boolean).join(' ')
  return { ...res, text, length: text.length, tooLong: text.length > MAX_SEARCH_LENGTH }
}
