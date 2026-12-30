// Fragments on the Loot tab: priced like currency on the same ladder, folded
// by boss. The items come from NeverSink's fragment rules (league threads
// stay in Currency). Fragments don't stack, so a fragment's worth is its own
// price.

export interface LootCategory { id: string, name: string, art: string }

export const FRAGMENT_CATEGORIES: LootCategory[] = [
  { id: 'invites', name: 'Invitations and writs', art: "The Maven's Writ" },
  { id: 'uber', name: 'Uber boss fragments', art: 'Cosmic Fragment' },
  { id: 'shaper', name: 'Shaper and Elder', art: 'Fragment of Knowledge' },
  { id: 'crests', name: 'Conqueror crests', art: "Baran's Crest" },
  { id: 'emblems', name: 'Legion emblems', art: 'Timeless Karui Emblem' },
  { id: 'lab', name: 'Labyrinth offerings', art: 'Offering to the Goddess' },
  { id: 'fragother', name: 'Other fragments', art: 'Simulacrum' },
  // PoE 2's (own-lists2.ts).
  { id: 'frag2', name: 'Fragments', art: 'Breachstone' },
  // Precursor tablets, their own section, Always show ("tablets should be
  // always on on all tiers"; a 0.3 ex Irradiated Tablet hid).
  { id: 'tablets2', name: 'Precursor tablets', art: 'Irradiated Tablet' },
  { id: 'keys2', name: 'Reliquary keys and sagas', art: 'Twilight Reliquary Key' }
]
export const FRAGMENT_IDS = new Set(FRAGMENT_CATEGORIES.map(x => x.id))
// Shown whatever their price or the steps turned off, until you set them.
export const FRAGMENT_MODES: Record<string, 'always'> = { tablets2: 'always' }

// The purple family, a shade per fold.
export const FRAGMENT_LOOK: Record<string, { text: [number, number, number], color: string, shape: string }> = {
  invites: { text: [205, 140, 255], color: 'Purple', shape: 'Kite' },
  uber: { text: [235, 120, 235], color: 'Purple', shape: 'Kite' },
  shaper: { text: [160, 130, 255], color: 'Purple', shape: 'Kite' },
  crests: { text: [200, 170, 255], color: 'Purple', shape: 'Kite' },
  emblems: { text: [190, 110, 210], color: 'Purple', shape: 'Kite' },
  lab: { text: [215, 185, 235], color: 'Purple', shape: 'Kite' },
  fragother: { text: [180, 120, 240], color: 'Purple', shape: 'Kite' },
  frag2: { text: [205, 140, 255], color: 'Purple', shape: 'Kite' },
  // Sand, not purple: tablets are stone (loot-looks.ts TABLET_GROUND).
  tablets2: { text: [205, 175, 130], color: 'Brown', shape: 'Kite' },
  keys2: { text: [190, 110, 210], color: 'Purple', shape: 'Kite' }
}

// A fragment's fold, by its name.
export function fragmentCategoryOf (name: string): string {
  if (/Invitation$|^The Maven's Writ$/.test(name)) return 'invites'
  if (/^Fragment of (the )?(Chimera|Hydra|Minotaur|Phoenix|Constriction|Enslavement|Eradication|Purification|Emptiness|Shape|Knowledge|Terror)$/.test(name)) return 'shaper'
  if (/^[A-Z][a-z]+ Fragment$/.test(name)) return 'uber'
  if (/'s Crest$/.test(name)) return 'crests'
  if (/^Timeless .+ Emblem$/.test(name)) return 'emblems'
  if (/ to the Goddess$/.test(name)) return 'lab'
  return 'fragother'
}
