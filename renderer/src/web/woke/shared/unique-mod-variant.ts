// PoE 1 uniques poe.ninja prices only by one mod, with no row for the plain
// unique: Mageblood by its flask count ("5 Flasks, Heavy Belt"), Grand
// Spectrum by its mod ("Endurance, Crimson Jewel"), and an identified
// Forbidden Flame or Flesh by its notable, in the ForbiddenJewel list
// ("Unnatural Strength" / "Forbidden Flame, Unnatural Strength").
// The price check reads these from the parsed stats (getDetailsId.ts), Net
// worth from the stash's mod lines (net-worth/prices.ts): the same text either
// way, a stat's ref with "#" or a mod line with its number.

export const MAGEBLOOD = 'Mageblood'
export const GRAND_SPECTRUM = 'Grand Spectrum'
export const FORBIDDEN_JEWELS = ['Forbidden Flame', 'Forbidden Flesh']

// The uniques whose poe.ninja rows all carry the mod: with the mod unread
// there is no row to take, never the cheapest kind's.
export const MOD_KEYED_UNIQUES = new Set([MAGEBLOOD, GRAND_SPECTRUM])

// poe.ninja's word for each Grand Spectrum mod. Armour and Mana had no row in
// Covens (2026-12-20): their words follow the others' pattern, unchecked.
const GRAND_SPECTRUM_KINDS: Array<[RegExp, string]> = [
  [/Minimum Endurance Charges per Grand Spectrum/, 'Endurance'],
  [/Minimum Frenzy Charges per Grand Spectrum/, 'Frenzy'],
  [/Minimum Power Charges per Grand Spectrum/, 'Power'],
  [/increased Maximum Life per Grand Spectrum/, 'Life'],
  [/to all Elemental Resistances per Grand Spectrum/, 'Elemental Resistances'],
  [/increased Elemental Damage per Grand Spectrum/, 'Elemental Damage'],
  [/^Minions have .*Critical Strike Multiplier per Grand Spectrum/, 'Minion Critical Strike Multiplier'],
  [/increased Critical Strike Chance per Grand Spectrum/, 'Critical Strike Chance'],
  [/chance to Avoid Elemental Ailments per Grand Spectrum/, 'Avoid Elemental Ailments'],
  [/Armour per Grand Spectrum/, 'Armour'],
  [/Mana per Grand Spectrum/, 'Mana']
]

export function grandSpectrumKind (lines: readonly string[]): string | null {
  for (const line of lines) {
    for (const [re, kind] of GRAND_SPECTRUM_KINDS) if (re.test(line)) return kind
  }
  return null
}

// "Leftmost 4 Magic Utility Flasks constantly apply their Flask Effects to you"
const MAGEBLOOD_FLASKS = /^Leftmost (\d+) Magic Utility Flasks? constantly appl/

export function magebloodFlasks (lines: readonly string[]): number | null {
  for (const line of lines) {
    const m = MAGEBLOOD_FLASKS.exec(line)
    if (m) return Number(m[1])
  }
  return null
}

export function flasksVariant (count: number): string {
  return `${count} Flask${count === 1 ? '' : 's'}`
}

// "Allocates Unnatural Strength if you have the matching modifier on Forbidden Flesh"
const FORBIDDEN_NOTABLE = /^Allocates (.+) if you have the matching modifier on Forbidden (?:Flame|Flesh)$/

export function forbiddenNotable (lines: readonly string[]): string | null {
  for (const line of lines) {
    const m = FORBIDDEN_NOTABLE.exec(line)
    if (m) return m[1]
  }
  return null
}

// The ForbiddenJewel row of an identified Forbidden Flame or Flesh: the
// notable's name, and the jewel's own name (not the one its mod names) with it.
export function forbiddenQuery (jewel: string, lines: readonly string[]): { ns: 'ITEM', name: string, variant: string } | null {
  if (!FORBIDDEN_JEWELS.includes(jewel)) return null
  const notable = forbiddenNotable(lines)
  return notable ? { ns: 'ITEM', name: notable, variant: `${jewel}, ${notable}` } : null
}

// The mod part of a mod-keyed unique's variant ("5 Flasks", "Endurance"), or
// null when unread.
export function modKeyedVariant (unique: string, lines: readonly string[]): string | null {
  if (unique === MAGEBLOOD) {
    const n = magebloodFlasks(lines)
    return n == null ? null : flasksVariant(n)
  }
  if (unique === GRAND_SPECTRUM) return grandSpectrumKind(lines)
  return null
}
