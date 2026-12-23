// Vendor recipes on the Loot tab, and the gem rules that go with them.
import { basePrice } from './economy'
import type { PriceLookup } from './economy'
import type { CStep, CurrencySettings, ItemEdit } from './currency-settings'
import { cond } from './filter-parts'
import { gateConds } from './levelling'
import { currencyLook } from './loot-looks'
import { block } from './loot-rules'
import { categoryOf, sectionMode } from './loot-sections'
import { offSteps, stepStarts } from './loot-steps'
import type { FilterBlock, FilterCondition } from './parse'

// Vendor recipes (Guy's pick, 2026-11-28: a Recipes fold on the Loot tab):
// each shows its items in maps at its step, or not at all (0). By default
// the step is the price of what the vendor gives (Guy 2026-11-28: "auto
// priced per the value of what it gives"), on the same steps as that
// currency's own section; a step picked by hand wins. Kept in catMode as
// `rc<id>`: a number, so the settings that load at startup don't grow.
// R-G-B at 0 also stops NeverSink's chromatic rules in maps. `dflt`: the
// step while there are no prices.
export const RECIPES = [
  { id: 'link6', name: '6-link', gives: '20 Orbs of Fusing', art: 'Orb of Fusing', count: 20, dflt: 4 },
  { id: 'six', name: '6 sockets', gives: '7 Jeweller\'s Orbs', art: 'Jeweller\'s Orb', count: 7, dflt: 2 },
  { id: 'gem20', name: '20% quality gems', gives: 'Gemcutter\'s Prism', art: 'Gemcutter\'s Prism', count: 1, dflt: 1 },
  { id: 'flask20', name: '20% quality flasks', gives: 'Glassblower\'s Bauble', art: 'Glassblower\'s Bauble', count: 1, dflt: 1 },
  { id: 'rgb', name: 'R-G-B linked', gives: 'Chromatic Orb', art: 'Chromatic Orb', count: 1, dflt: 0 }
] as const
export type RecipeId = (typeof RECIPES)[number]['id']
const recipeOf = (id: RecipeId) => RECIPES.find(r => r.id === id)!
// The step picked by hand, or null (the price decides).
export function recipePicked (c: Pick<CurrencySettings, 'catMode'>, id: RecipeId): CStep | null {
  const v = (c.catMode as Record<string, unknown>)[`rc${id}`]
  return Number.isInteger(v) && (v as number) >= 0 && (v as number) <= 5 ? v as CStep : null
}
// What the vendor gives for it today, in chaos (null: no price): your own
// price and Worth × on the reward (Currency's row) when you set them.
export function recipeWorth (lookup: PriceLookup | null, id: RecipeId, edits: Record<string, ItemEdit> = {}): number | null {
  const r = recipeOf(id)
  const e = edits[r.art]
  const p = e?.price ?? basePrice(lookup, 'currency', r.art)
  return p == null ? null : p * (e?.mult ?? 1) * r.count
}
type PriceSteps = Pick<CurrencySettings, 'line' | 'from' | 'bias'> & Partial<Pick<CurrencySettings, 'rulers' | 'items' | 'offBy' | 'catMode'>>
// The step that price reaches, Small to Big, on the steps of the reward's
// currency section (its strictness and bias too): Off under the line, and
// Off on a step turned off there, as the reward itself hides. `c`: the
// settings as they apply (scaled).
export function recipePriceStep (c: PriceSteps, id: RecipeId, worth: number): CStep {
  const art = recipeOf(id).art
  const cat = categoryOf(art, 'currency')
  const starts = stepStarts(c, cat)
  let s = 0
  for (let i = 0; i < 4; i++) if (worth >= starts[i]) s = i + 1
  return (s && offSteps({ name: art, cat }, { items: c.items ?? {}, offBy: c.offBy ?? {}, catMode: c.catMode }).includes(s) ? 0 : s) as CStep
}
// The step a recipe shows at: picked by hand, else its price's (with
// `lookup`; `c` scaled then), else its default.
export function recipeStep (c: CurrencySettings | Pick<CurrencySettings, 'catMode'>, id: RecipeId, lookup: PriceLookup | null = null): CStep {
  const picked = recipePicked(c, id)
  if (picked != null) return picked
  const worth = 'line' in c ? recipeWorth(lookup, id, c.items) : null
  if (worth != null && 'line' in c) return recipePriceStep(c, id, worth)
  return recipeOf(id).dflt as CStep
}
export function setRecipeStep (c: Pick<CurrencySettings, 'catMode'>, id: RecipeId, step: CStep | null) {
  const key = `rc${id}`
  const rest = Object.fromEntries(Object.entries(c.catMode).filter(([k]) => k !== key))
  c.catMode = (step == null ? rest : { ...rest, [key]: step }) as CurrencySettings['catMode']
}

export function recipeBlocks (cfg: CurrencySettings, lookup: PriceLookup | null): FilterBlock[] {
  const area = gateConds(cfg)
  const gear = cond('Rarity', '<=', ['Rare'])
  const conds: Partial<Record<RecipeId, FilterCondition[]>> = {
    link6: [cond('LinkedSockets', '>=', [6]), gear],
    six: [cond('Sockets', '>=', [6]), gear],
    flask20: [cond('Quality', '>=', [20]), cond('Rarity', '', ['Normal', 'Magic']), cond('Class', '==', ['Life Flasks', 'Mana Flasks', 'Hybrid Flasks', 'Utility Flasks'])],
    rgb: [cond('SocketGroup', '', ['RGB']), gear]
  }
  const out: FilterBlock[] = []
  for (const r of RECIPES) {
    const s = recipeStep(cfg, r.id, lookup)
    const cs = conds[r.id]
    if (s && cs) out.push(block(s, [...area, ...cs], `recipe: ${r.name}`, currencyLook(s, 'other', cfg)))
  }
  return out
}

// Gems that show at least Small whatever their band says: 20% quality (a
// Gemcutter's Prism at the vendor, Guy's G2), and the Always sections, which
// also catch gems poe.ninja doesn't list.
export function gemFloors (cfg: CurrencySettings, lookup: PriceLookup | null): FilterBlock[] {
  const area = gateConds(cfg)
  const cls = cond('Class', '==', ['Skill Gems', 'Support Gems'])
  const q20 = cond('Quality', '>=', [20])
  // Sections in gemCategoryOf's order, so a narrower one (Awakened Enlighten,
  // Awakened Multistrike) is settled before a broader one can catch it.
  const cats: Array<[string, FilterCondition]> = [
    ['gemexc', cond('BaseType', '', ['Enlighten Support', 'Empower Support', 'Enhance Support'])],
    ['gemawk', cond('BaseType', '', ['Awakened '])],
    ['gemtrans', cond('TransfiguredGem', '', ['True'])],
    ['gemvaal', cond('BaseType', '', ['Vaal '])],
    ['gemsup', cond('Class', '==', ['Support Gems'])],
    ['gemskill', cond('Class', '==', ['Skill Gems'])]
  ]
  // Always (Exceptional, Awakened, Transfigured) shows the section's gems
  // poe.ninja doesn't list too. Off hides its 20% gems, also unlisted ones
  // (Guy's pick); with an Always section below it, every gem of it, or that
  // section would catch them. The filter has no "not", so a section above an
  // Off or Always one settles its own 20% gems first.
  const ALWAYS = ['gemexc', 'gemawk', 'gemtrans']
  const mode = cats.map(([cat]) => sectionMode(cfg, cat) === 'off' ? 'off' : ALWAYS.includes(cat) && sectionMode(cfg, cat) === 'always' ? 'always' : '')
  const last = Math.max(mode.lastIndexOf('off'), mode.lastIndexOf('always'))
  // The 20% floor is the Gemcutter's recipe (Loot › Recipes): its step, or
  // none, and then nothing at 20% needs settling either.
  const g = recipeStep(cfg, 'gem20', lookup)
  const look = currencyLook(g, 'gemskill', cfg)
  const out: FilterBlock[] = []
  cats.slice(0, last + 1).forEach(([cat, cond], i) => {
    const all = mode.indexOf('always', i) > i
    if (mode[i] === 'always') out.push(block(1, [...area, cls, cond], `${cat}, always`, currencyLook(1, cat, cfg)))
    else if (mode[i] === 'off') { if (g || all) out.push(block(0, [...area, cls, cond, ...(all ? [] : [q20])], `${cat}, off`)) } else if (g) out.push(block(g, [...area, cls, cond, q20], `${cat}, 20% quality`, look))
  })
  if (g) out.push(block(g, [...area, cls, q20], 'gems at 20% quality', look))
  return out
}
