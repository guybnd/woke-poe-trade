// Life and mana flasks on the Loot tab (NeverSink retirement M4a,
// 2026-11-28). Utility flasks and tinctures score on Equipment; these are
// the ones worth picking up in maps for crafting: the top bases with
// quality over 20% (only a corrupted or Harvest flask gets there) or a high
// item level, where the top mods roll. poe.ninja's Flask page lists the
// bases by item level (82, 83, 84+), but its prices aren't what a white base
// sells for (2026-12-01: 7-10c for a Divine Life Flask that sells for 1c on
// trade, 160 listings), so the white rows keep a guess from trade instead.
// The quality rows count their cheapest base there as a floor, marked est.
// Rows never overlap. Below area level 68 the levelling rules decide.
import type { LootCategory } from './fragment-classes'
import type { FilterCondition } from './parse'
import type { SectionMode } from './currency-settings'

export const FLASK_CATEGORIES: LootCategory[] = [
  { id: 'flasklife', name: 'Life and mana flasks', art: 'Divine Life Flask' },
  // PoE 2's (own-lists2.ts). Off by default: the filter's own rules show
  // them by quality and area as before; By price puts them on the ladder.
  { id: 'charms2', name: 'Charms', art: 'Golden Charm' },
  { id: 'flasks2', name: 'Life and mana flasks', art: 'Ultimate Life Flask' }
]
export const FLASK_IDS = new Set(FLASK_CATEGORIES.map(x => x.id))

// The flask red; Moon on the minimap (gear is Hexagon, utility flasks and
// tinctures score with the gear).
export const FLASK_LOOK: Record<string, { text: [number, number, number], color: string, shape: string }> = {
  flasklife: { text: [235, 120, 120], color: 'Pink', shape: 'Moon' },
  charms2: { text: [235, 200, 120], color: 'Yellow', shape: 'Moon' },
  flasks2: { text: [235, 120, 120], color: 'Pink', shape: 'Moon' }
}
export const FLASK_MODES: Record<string, SectionMode> = { charms2: 'off', flasks2: 'off' }

// NeverSink's endgame flask and tincture rules; ours go above the first.
export const FLASK_RULE_TYPE = /^endgame(flasks|tinctures)$/

// The top life, mana and hybrid bases: the ones that drop from level 60
// (base-facts.ts; flask-classes.test checks the list against it).
export const TOP_LIFE_MANA = ['Divine Life Flask', 'Divine Mana Flask', 'Eternal Life Flask', 'Eternal Mana Flask', 'Hallowed Hybrid Flask']

// Every life, mana and hybrid flask base.
export const LIFE_MANA = [...['Small', 'Medium', 'Large', 'Greater', 'Grand', 'Giant', 'Colossal', 'Sacred', 'Hallowed', 'Sanctified', 'Divine', 'Eternal'].flatMap(s => [`${s} Life Flask`, `${s} Mana Flask`]), ...['Small', 'Medium', 'Large', 'Colossal', 'Sacred', 'Hallowed'].map(s => `${s} Hybrid Flask`)]

export interface FlaskRow {
  cat: string
  // Unique among every Loot tab item: your edits are kept by name.
  name: string
  cls: string
  bts: string[]
  // The base its tooltip shows.
  tip: string
  guess: number
  // Priced from poe.ninja's Flask page: the cheapest solid line of these
  // bases at item level 82+ (`max`: never below the guess).
  ninja?: { bases: string[], max?: boolean }
  // Shows at least this step whatever the line or steps turned off, until
  // you set a step or price (over-quality: Guy 2026-11-28).
  floor?: 1 | 2 | 3 | 4 | 5
  conds: FilterCondition[]
}

const cnd = (key: string, op: string, values: string[]): FilterCondition => ({ key, op, count: null, values } as FilterCondition)
const PLAIN = [cnd('Mirrored', '', ['False']), cnd('Corrupted', '', ['False']), cnd('Rarity', '', ['Normal', 'Magic'])]
// A magic one is left to its mods (Equipment's identified rules).
const WHITE = [cnd('Mirrored', '', ['False']), cnd('Corrupted', '', ['False']), cnd('Rarity', '', ['Normal'])]
const q = (op: string, n: number) => cnd('Quality', op, [String(n)])
const ilvl = (op: string, n: number) => cnd('ItemLevel', op, [String(n)])
const LIFE_CLS = 'Life Flasks|Mana Flasks|Hybrid Flasks'

// Guesses at the default steps: 20 Big, 5 Decent, 1.5 Normal, 0.4 Small;
// 0.1 hides. A quality row uses its guess when poe.ninja has no line.
// White rows: the cheap end of trade's asks for item level 83-84
// (2026-12-01), never poe.ninja (see the top).
const white = (name: string, bases: string[], guess: number): FlaskRow =>
  ({ cat: 'flasklife', name, cls: LIFE_CLS, bts: bases, tip: bases[0], guess, conds: [...WHITE, q('<=', 20), ilvl('>=', 82)] })
export const FLASK_ROWS: FlaskRow[] = [
  { cat: 'flasklife', name: 'Top life or mana flask, quality 30%', cls: LIFE_CLS, bts: TOP_LIFE_MANA, tip: 'Divine Life Flask', guess: 5, ninja: { bases: TOP_LIFE_MANA, max: true }, conds: [...PLAIN, q('>=', 30), ilvl('>=', 82)] },
  { cat: 'flasklife', name: 'Top life or mana flask, quality 21-29%', cls: LIFE_CLS, bts: TOP_LIFE_MANA, tip: 'Divine Life Flask', guess: 1.5, ninja: { bases: TOP_LIFE_MANA }, conds: [...PLAIN, q('>=', 21), q('<=', 29), ilvl('>=', 82)] },
  // Any other base or item level over 20% quality (3.30's over-quality
  // flasks, Guy 2026-11-28): always shows.
  { cat: 'flasklife', name: 'Life or mana flask, quality 21%+', cls: LIFE_CLS, bts: LIFE_MANA, tip: 'Divine Life Flask', guess: 1.5, floor: 3, conds: [...PLAIN, q('>=', 21)] },
  // White top bases, a row each (the mana ones sell alike).
  white('White Divine Life Flask, item level 82+', ['Divine Life Flask'], 1),
  white('White Eternal Life Flask, item level 82+', ['Eternal Life Flask'], 2),
  white('White Hallowed Hybrid Flask, item level 82+', ['Hallowed Hybrid Flask'], 1),
  white('White Divine or Eternal Mana Flask, item level 82+', ['Divine Mana Flask', 'Eternal Mana Flask'], 1)
]

// poe.ninja's Flask page: one line per base and item level ("82", "83",
// "84+"; it tracks nothing lower), white bases.
export const FLASK_PAGE = 'Flask'
