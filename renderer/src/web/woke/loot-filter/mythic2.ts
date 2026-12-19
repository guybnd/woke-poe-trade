// PoE 2's chase uniques: the ones in GGG's top drop tier, "Mythic" (Common,
// Uncommon, Rare, Mythic; devblog "Chase Uniques in 0.2.1"). Guy 2026-12-19:
// a chase is a unique that can be T0, never one picked by its price.
//
// GGG publishes no full list (the devblog names Headhunter, Mjölner and
// Astramentis), and no game table holds the tier. The game's UniqueGoldPrices,
// taken per item level, puts world-drop uniques in three groups; Guy picked
// these from the top one (58 uniques, which mixes Rare and Mythic), and added
// Rite of Passage, a drop from spirit-possessed monsters. PoE 1 marks its
// chases by the wiki's drop tier instead (economy.ts dropLookup, T0).
//
// A base with a unique listed here goes to Chase uniques, and the unique stays
// out of its base's average price.
export const POE2_MYTHIC: ReadonlySet<string> = new Set([
  'Headhunter',
  'Mageblood',
  'Astramentis',
  'Defiance of Destiny',
  "Berek's Grip",
  "Berek's Pass",
  "Berek's Respite",
  "Cadiro's Gambit",
  'Marohi Erqi',
  "Lioneye's Glare",
  'The Hammer of Faith',
  "Lavianga's Spirits",
  'The Fallen Formation',
  'Rite of Passage'
])
