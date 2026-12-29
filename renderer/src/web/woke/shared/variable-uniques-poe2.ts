// PoE 2's uniques whose price depends on a roll hidden until identified: a
// <random ...> line or a seed/leader choice in data/poe2/uniques.json, plus
// Voices (its socket count), From Nothing (its keystone), Controlled
// Metamorphosis (its ring) and Heart of the Well (its four desecrated mods). variable-uniques.ts is PoE 1's list (Path of
// Building) and must not be read in PoE 2: Spinehail or The Devouring Diadem
// share a name there but roll nothing hidden in PoE 2.
// test/woke/poe2-tip-leaks.test.ts checks every <random> unique is here.
export const VARIABLE_UNIQUE_NAMES_POE2: readonly string[] = [
  'Against the Darkness',
  "Atziri's Splendour",
  'Controlled Metamorphosis',
  'Cursecarver',
  'Darkness Enthroned',
  'Flesh Crucible',
  'From Nothing',
  'Heart of the Well',
  'Heroic Tragedy',
  'Loreweave',
  'Mageblood',
  'Mastered Domain',
  'Megalomaniac',
  'Morior Invictus',
  "Pale Sovereign's Demand",
  'Prism of Belief',
  'Split Personality',
  'Undying Hate',
  'Voices'
]
