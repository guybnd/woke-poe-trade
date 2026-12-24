// PoE 1 uniques poe.ninja prices only by one mod, with no row for the plain
// unique: Mageblood by its flask count ("5 Flasks, Heavy Belt"), Grand
// Spectrum by its mod ("Endurance, Crimson Jewel"), and an identified
// Forbidden Flame or Flesh by its notable, in the ForbiddenJewel list
// ("Unnatural Strength" / "Forbidden Flame, Unnatural Strength").
// The price check reads these from the parsed stats (getDetailsId.ts), Net
// worth from the stash's mod lines (net-worth/prices.ts): the same text either
// way, a stat's ref with "#" or a mod line with its number. Screams of the
// Desiccated by its shrine buffs, in the ShrineBelt list (below).

export const MAGEBLOOD = 'Mageblood'
export const GRAND_SPECTRUM = 'Grand Spectrum'
export const FORBIDDEN_JEWELS = ['Forbidden Flame', 'Forbidden Flesh']

// The uniques whose poe.ninja rows all carry the mod: with the mod unread
// there is no row to take, never the cheapest kind's.
export const MOD_KEYED_UNIQUES = new Set([MAGEBLOOD, GRAND_SPECTRUM])

// poe.ninja's word for each Grand Spectrum mod. Armour and Mana had no row in
// Covens: their words follow the others' pattern, unchecked.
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

// Screams of the Desiccated: poe.ninja's ShrineBelt list (PoE 1) is one row
// per shrine buff or pair of buffs it grants, A to Z ("Gloom, Impenetrable"),
// under the ITEM namespace with no base. The game words the mod "You have
// Gloom Shrine Buff while affected by no Flasks"; stashes still show the old
// "Players have ..." (a Covens sale, testing/fixtures/drops). The 13 buffs the
// mod can grant (stats.ndjson): a buff not on the list (a new one, a misread)
// leaves the belt on its plain row.
export const SCREAMS = 'Screams of the Desiccated'
export const SHRINE_BUFFS = new Set(['Acceleration', 'Brutal', 'Diamond', 'Echoing', 'Gloom', 'Greater Freezing', 'Greater Shocking',
  'Greater Skeletal', 'Impenetrable', 'Massive', 'Replenishing', 'Resistance', 'Resonating'])
const SHRINE_BUFF = /^(?:You|Players) have (.+) Shrine Buff while affected by no Flasks$/

// The belt's buffs as poe.ninja's variant ("Gloom, Impenetrable"), or null
// when none is read or one isn't a known buff.
export function shrineBuffsVariant (lines: readonly string[]): string | null {
  const buffs: string[] = []
  for (const line of lines) {
    const m = SHRINE_BUFF.exec(line)
    if (!m) continue
    if (!SHRINE_BUFFS.has(m[1])) return null
    if (!buffs.includes(m[1])) buffs.push(m[1])
  }
  return buffs.length ? buffs.sort().join(', ') : null
}

// The ShrineBelt row of a Screams of the Desiccated, or null (another unique,
// or its buffs unread).
export function shrineBeltQuery (unique: string, lines: readonly string[]): { ns: 'ITEM', name: string, variant: string } | null {
  if (unique !== SCREAMS) return null
  const variant = shrineBuffsVariant(lines)
  return variant ? { ns: 'ITEM', name: SCREAMS, variant } : null
}

const plainName = (name: string) => name.replace(/^Foulborn /, '')

// Which kind of a mod-priced unique this is ("5 Flasks", "Unnatural
// Strength", "Gloom, Impenetrable"); null: another unique, or its mod unread.
export function uniqueModKind (unique: string, lines: readonly string[]): string | null {
  const name = plainName(unique)
  return modKeyedVariant(name, lines) ?? forbiddenQuery(name, lines)?.name ?? shrineBeltQuery(name, lines)?.variant ?? null
}

const KINDED = `(?:Foulborn )?(?:${[...MOD_KEYED_UNIQUES, ...FORBIDDEN_JEWELS, SCREAMS].join('|')})`
// PoE 1's Wombgifts, kept apart by level the same way ("Ancient Wombgift|Level 40+").
const WOMBGIFT = '(?:Mysterious|Lavish|Provisioning|Ancient) Wombgift'
const KINDED_KEY = new RegExp(`^(${KINDED} [^|]+|${WOMBGIFT})(\\|.+)?$`)
const KINDED_LABEL = new RegExp(`^(${KINDED}|${WOMBGIFT}) \\(.+\\)$`)

const WOMBGIFT_KEY = new RegExp(`^${WOMBGIFT}$`)
export const isWombgiftKey = (key: string): boolean => WOMBGIFT_KEY.test(key)

// Net worth's key for one of these (valuation.ts itemKey) without its
// kind: how reads before 2026-12-23 kept every kind, and how one whose mod is
// unread (unidentified) is still kept. null: the key of anything else.
export function kindlessKey (key: string): string | null {
  return KINDED_KEY.exec(key)?.[1] ?? null
}

// "Mageblood (5 Flasks)", a Net worth label, back to the unique's name.
export function withoutKind (label: string): string {
  return label.replace(KINDED_LABEL, '$1')
}
