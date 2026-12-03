// Map mods in PoE 2: waystone and precursor tablet mods. Pure logic, no Vue.
// Loaded only in PoE 2 (dynamic import), so PoE 1 never carries it.
//
// The mod list comes from public/data/poe2/waystone-mods.json (built from the
// game's tables by scripts/build-poe2-waystone-mods.mjs). A mod is matched by
// its lines with every number as "#", the same way the data writes them, so
// the rating of a family covers all its tiers.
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

const indexCache = new WeakMap<object, Map<string, unknown>>()
function cachedIndex<T extends { lines: string[] }> (mods: T[]): Map<string, T> {
  let idx = indexCache.get(mods) as Map<string, T> | undefined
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
    if (lines.some(l => l.startsWith('Can be used in'))) continue
    // A tablet's implicit ("Adds a Mirror of Delirium to a Map") is its type,
    // not a mod to rate; the advanced copy heads it, the plain one tags it.
    let implicit = false
    for (const l of lines) {
      if (l.startsWith('{')) { implicit = /^\{ Implicit Modifier/.test(l); continue }
      if (implicit || /\((?:implicit|enchant|rune)\)$/.test(l)) continue
      if (/^\d+ uses? remaining$/.test(l) || /^Note:/.test(l)) continue
      out.push(l)
    }
  }
  return out
}

// Each mod line matched to its family. A mod over several lines comes as one
// entry. Lines no family has stay as unknown entries.
export function matchMods<T extends { lines: string[] }> (lines: string[], mods: T[]): Array<LineMatch<T>> {
  const idx = cachedIndex(mods)
  const out: Array<LineMatch<T>> = []
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    const t = modTemplate(line)
    // The family whose lines all follow here in order takes them, so a line it
    // shares with a one-line mod isn't counted twice.
    const multi = mods.find(m => m.lines.length > 1 && m.lines[0] === t &&
      m.lines.every((l, k) => i + k < lines.length && modTemplate(lines[i + k]) === l))
    if (multi) {
      out.push({ line: lines.slice(i, i + multi.lines.length).join('\n'), mod: multi })
      i += multi.lines.length - 1
      continue
    }
    out.push({ line, mod: idx.get(t) ?? null })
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

// The ratings with one mod's changed ('ok' takes it out).
export function withRating (ratings: Record<string, ModRating>, key: string, rating: ModRating): Record<string, ModRating> {
  const out = Object.fromEntries(Object.entries(ratings).filter(([k]) => k !== key))
  if (rating !== 'ok') out[key] = rating
  return out
}

// A fresh profile's ratings, like PoE 1's: the two mods most builds have to
// watch, nothing else.
// First lines the data used to have (poe2db's plurals), and the ones they are
// now: the game words a mod that only rolls 1 in the singular ("Rare Monsters
// have 1 additional Modifier", "Map contains an additional Shrine"), as a copy
// of the item shows it. A rating saved under an old line moves to the new
// ones; an old line still in the data (a plural that rolls 1-2 on Overseer
// tablets) keeps its rating too. build-poe2-waystone-mods.mjs lists lines
// that leave the data.
// Raise when RENAMED_KEYS gains entries, so saved configs are moved again.
export const RENAMED_VERSION = 1
export const RENAMED_KEYS: Record<'waystone' | 'tablet', Record<string, string[]>> = {
  waystone: {
    'Rare Monsters have # additional Modifiers': ['Rare Monsters have # additional Modifier'],
    'Area contains # additional Incubator Queens': ['Area contains an additional Incubator Queen'],
    'Natural Rare Monsters in Area have # extra Abyssal Modifiers': ['Natural Rare Monsters in Area have # extra Abyssal Modifier'],
    'Monsters inflict # Grasping Vines on Hit': ['Monsters inflict # Grasping Vine on Hit']
  },
  tablet: {
    'Map is inhabited by # additional Rogue Exiles': ['Map is inhabited by # additional Rogue Exile'],
    'Map contains # additional Summoning Circles': ['Map contains an additional Summoning Circle'],
    'Unique Monsters have # additional Rare Modifiers': ['Unique Monsters have # additional Rare Modifier'],
    'Map contains # additional Abysses': ['Map contains an additional Abyss'],
    '# extra packs of Monsters around Vaal Beacons in Map': ['# extra pack of Monsters around Vaal Beacons in Map'],
    'Map contains # additional Strongboxes': ['Map contains # additional Strongboxes', 'Map contains an additional Strongbox'],
    'Map contains # additional Shrines': ['Map contains # additional Shrines', 'Map contains an additional Shrine'],
    'Map contains # additional Essences': ['Map contains # additional Essences', 'Map contains an additional Essence'],
    'Map contains # additional Azmeri Spirits': ['Map contains # additional Azmeri Spirits', 'Map contains # additional Azmeri Spirit']
  }
}

// Moves ratings saved under old first lines (RENAMED_KEYS) to the new ones.
// A rating already saved under a new line wins. True when anything changed.
export function moveRenamedRatings (ratings: Record<string, ModRating>, renamed: Record<string, string[]>): boolean {
  let changed = false
  for (const [was, now] of Object.entries(renamed)) {
    if (!Object.prototype.hasOwnProperty.call(ratings, was)) continue
    const rating = ratings[was]
    for (const key of now) if (!Object.prototype.hasOwnProperty.call(ratings, key)) { ratings[key] = rating; changed = true }
    if (!now.includes(was)) { Reflect.deleteProperty(ratings, was); changed = true }
  }
  return changed
}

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
  // 0.5 waystones show one "Monster Rarity: +23%" line (older ones showed
  // "Magic Monsters" and "Rare Monsters"); the key stays for saved picks.
  magicRare: 'Monster Rarity',
  effect: 'Monster Effectiveness'
}

// "5–9" for one number, "80–120 / 11–15" for a two-number mod.
export function rollText (rolls: Array<[number, number]>): string {
  return rolls.map(([a, b]) => a === b ? String(a) : `${a}–${b}`).join(' / ')
}

// Build weaknesses, as PoE 1's Map mods presets (rules.ts PRESETS): waystone
// mods a kind of build can't or shouldn't run, rated together from one chip.
// Keys are the mods' first lines (familyKey); poe2-waystone-presets.test.ts
// checks each is in waystone-mods.json.
export interface WaystonePreset {
  id: string
  label: string
  // Who it hurts, for the chip's hover and Ctrl+Space.
  why: string
  keys: string[]
}
export const WAYSTONE_PRESETS: WaystonePreset[] = [
  { id: 'recovery', label: 'Less recovery', why: 'Life and Energy Shield recovery is cut: leech, regen and recoup builds', keys: ['Players have #% less Recovery Rate of Life and Energy Shield'] },
  { id: 'max-res', label: 'Max res down', why: 'Lower maximum resistances: every build takes more elemental damage', keys: ['#% maximum Player Resistances'] },
  { id: 'no-damage', label: 'No damage windows', why: 'You deal no damage for part of every few seconds: slow or channelled builds', keys: ['Players and their Minions deal no damage for # out of every # seconds'] },
  { id: 'skill-speed', label: 'Skill spam', why: 'Each skill used recently slows you: builds that cast or attack a lot', keys: ['Players have #% less Movement and Skill Speed for each time they\'ve used a Skill Recently'] },
  { id: 'curses', label: 'Cursed', why: 'Enfeeble, Temporal Chains or Elemental Weakness on you', keys: ['Players are periodically Cursed with Enfeeble', 'Players are periodically Cursed with Temporal Chains', 'Players are periodically Cursed with Elemental Weakness'] },
  { id: 'cooldown', label: 'Less cooldown', why: 'Slower cooldowns: builds on cooldown skills', keys: ['Players have #% less Cooldown Recovery Rate'] },
  { id: 'flasks', label: 'Fewer flask charges', why: 'Flask-reliant builds', keys: ['Players gain #% reduced Flask Charges'] },
  { id: 'crit', label: 'Crit builds', why: 'Monsters take less extra damage from critical hits', keys: ['Monsters take #% reduced Extra Damage from Critical Hits'] },
  { id: 'curse-builds', label: 'Curse builds', why: 'Your curses are weaker on monsters', keys: ['#% less effect of Curses on Monsters'] },
  { id: 'ele-pen', label: 'Elemental penetration', why: 'Monster hits ignore part of your elemental resistances', keys: ['Monster Damage Penetrates #% Elemental Resistances'] },
  { id: 'chaos', label: 'Extra chaos', why: 'Monsters add chaos damage: low chaos resistance or Chaos Inoculation', keys: ['Monsters deal #% of Damage as Extra Chaos'] },
  { id: 'armour-break', label: 'Armour break', why: 'Monsters break your armour: armour builds', keys: ['Monsters Break Armour equal to #% of Physical Damage dealt'] },
  { id: 'accuracy', label: 'Monster accuracy', why: 'Monsters hit more often: evasion builds', keys: ['Monsters have #% increased Accuracy Rating'] },
  { id: 'ground', label: 'Bad ground', why: 'Ignited, chilled, shocked or mana siphoning ground', keys: ['Area has patches of Ignited Ground', 'Area has patches of Chilled Ground', 'Area has patches of Shocked Ground', 'Area has patches of Mana Siphoning Ground'] },
  { id: 'marked', label: 'Marked for Death', why: 'Killing a rare or unique marks you for death', keys: ['Players are Marked for Death for # seconds'] }
]

// The rating a preset chip shows: shared by all its mods, else 'ok'.
export function waystonePresetRating (ratings: Record<string, ModRating>, preset: WaystonePreset): ModRating {
  const first = ratings[preset.keys[0]] ?? 'ok'
  return preset.keys.every(k => (ratings[k] ?? 'ok') === first) ? first : 'ok'
}

export function withPreset (ratings: Record<string, ModRating>, preset: WaystonePreset, rating: ModRating): Record<string, ModRating> {
  return preset.keys.reduce((r, k) => withRating(r, k, rating), ratings)
}
