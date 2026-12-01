// A copied waystone or precursor tablet -> its verdict, rated mods and numbers,
// for the Alt+M card and the Ctrl+D strip. Reads the copied text only.
import type { ModRating, Verdict } from '../rules'
import type { Poe2MapModsState, Poe2ModKind } from './state'
import { familyKey, matchMods, modLines, rateLines, verdictOf } from './waystone-rules'
import type { RatedLine, TabletMod, WaystoneData, WaystoneFamily } from './waystone-rules'
import type { WaystoneMin } from './waystone-regex'
import { WAYSTONE_MINS } from './waystone-regex'

export interface Poe2CheckMin { key: WaystoneMin, need: number, value: number, met: boolean }

export interface Poe2CheckResult {
  tab: Poe2ModKind
  name: string
  // "Waystone (Tier 15)", "Breach Tablet".
  base: string
  unidentified: boolean
  corrupted: boolean
  verdict: Verdict
  mods: Array<RatedLine<WaystoneFamily | TabletMod>>
  // The waystone's own numbers ("Item Rarity: +56%"), 0 when the line is missing.
  numbers: Record<WaystoneMin, number> | null
  mins: Poe2CheckMin[]
  // Uses left on a tablet ("10 uses remaining").
  uses: number | null
}

export function poe2ItemKind (text: string): Poe2ModKind | null {
  const m = /^Item Class: (.+)$/m.exec(text)
  if (!m) return null
  const cls = m[1].trim()
  if (cls === 'Waystones') return 'waystone'
  if (/^(Tablet|Tablets|Precursor Tablets?|Tower Augmentations?)$/.test(cls)) return 'tablet'
  return null
}

const NUMBER_LINE: Record<WaystoneMin, RegExp> = {
  rarity: /^Item Rarity: \+?(-?\d+)%/m,
  pack: /^Pack Size: \+?(-?\d+)%/m,
  waystones: /^Waystone Drop Chance: \+?(-?\d+)%/m,
  revives: /^Revives Available: (\d+)/m
}

function header (text: string): { name: string, base: string } {
  const lines = text.replace(/\r/g, '').split(/\n-{8}\n/)[0]?.split('\n').map(l => l.trim()).filter(Boolean) ?? []
  const rest = lines.filter(l => !/^(Item Class|Rarity):/.test(l))
  if (rest.length >= 2) return { name: rest[0], base: rest[1] }
  return { name: rest[0] ?? '', base: rest[0] ?? '' }
}

export function checkPoe2Item (text: string, data: WaystoneData, state: Poe2MapModsState): Poe2CheckResult | null {
  const tab = poe2ItemKind(text)
  if (!tab) return null
  const clean = text.replace(/\r/g, '')
  const mods: Array<WaystoneFamily | TabletMod> = tab === 'waystone' ? data.waystone : data.tablet
  const ratings: Record<string, ModRating> = tab === 'waystone' ? state.waystone.ratings : state.tablet.ratings
  const rated = rateLines(matchMods(modLines(clean), mods), ratings)
  const { name, base } = header(clean)
  let numbers: Record<WaystoneMin, number> | null = null
  const mins: Poe2CheckMin[] = []
  if (tab === 'waystone') {
    numbers = { rarity: 0, pack: 0, waystones: 0, revives: 0 }
    for (const k of WAYSTONE_MINS) {
      const m = NUMBER_LINE[k].exec(clean)
      if (m) numbers[k] = Number(m[1])
    }
    // Minimums apply to Waystones to run only, as the stash search's.
    for (const k of state.waystone.highlight === 'bad' ? [] : WAYSTONE_MINS) {
      const need = state.waystone.mins[k]
      if (need && need > 0) mins.push({ key: k, need, value: numbers[k], met: numbers[k] >= need })
    }
  }
  const uses = /^(\d+) uses? remaining/m.exec(clean)
  return {
    tab,
    name,
    base,
    unidentified: /^Unidentified$/m.test(clean),
    corrupted: /^Corrupted$/m.test(clean),
    // No mods to read yet: never a green Safe.
    verdict: /^Unidentified$/m.test(clean) ? 'careful' : verdictOf(rated),
    mods: rated,
    numbers,
    mins,
    uses: uses ? Number(uses[1]) : null
  }
}

// "1 mod to be careful with", as PoE 1's card says it.
export function poe2Headline (r: Poe2CheckResult): string {
  if (r.unidentified) return "Not identified, so its mods aren't shown yet"
  const bad = r.mods.filter(m => m.rating === 'deadly').length
  const warn = r.mods.filter(m => m.rating === 'warn').length
  if (bad) return `${bad} ${bad === 1 ? "mod your build can't run" : "mods your build can't run"}`
  if (warn) return `${warn} ${warn === 1 ? 'mod' : 'mods'} to be careful with`
  const unread = r.mods.filter(m => !m.mod).length
  if (unread) return `${unread} ${unread === 1 ? "mod I couldn't read" : "mods I couldn't read"}, so check before you run it`
  return r.tab === 'tablet' ? 'Nothing you marked Bad' : "Nothing your build can't run"
}

export function ratingKey (m: { mod: WaystoneFamily | TabletMod | null }): string | null {
  return m.mod ? familyKey(m.mod) : null
}
