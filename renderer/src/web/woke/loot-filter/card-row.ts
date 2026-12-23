// The Alt+F item on the Loot tab: the row it is, or what the tab's rule does
// when it has no row of its own.
import { isPoe2Loot } from './loot-game'
import type { CurrencySettings } from './currency-settings'
import { linkRows, rowForBase } from './loot-item'
import type { CurrencyItem } from './loot-item'
import { gemItemFor, itemFor, notItsRarity } from './loot-focus'
import { LEAGUE_SECTIONS } from './league-classes'
import { normalMapFrom } from './loot-steps'
import { evalCondition } from './match'
import type { FilterBlock } from './parse'
import type { ItemFacts } from './item-facts'

export const isGem = (f: ItemFacts) => / Gems$/.test(f.itemClass ?? '')

// The item as the filter lists it, with poe.ninja's price (none of yours, but
// a 6-link follows its base's). `rule`: the one that caught it, which says
// which band a gem is.
export function rowOfItem (rows: CurrencyItem[], cfg: CurrencySettings, f: ItemFacts, rule: FilterBlock | null): CurrencyItem | null {
  const all = linkRows(rows, cfg.items)
  const name = f.baseType ?? f.name
  const conds = rule?.conditions ?? null
  if (isGem(f)) return gemItemFor(all, name, { level: f.gemLevel ?? 1, quality: f.quality ?? 0, corrupted: !!f.corrupted }, conds)
  const wrongRarity = (i: CurrencyItem) => notItsRarity(i, f.rarity)
  const hit = itemFor(all, name, conds)
  const row = hit && !wrongRarity(hit) ? hit : all
    // A row for a whole class (Sanctum research, charts) has no BaseTypes.
    .filter(i => !wrongRarity(i) && (i.bts?.length === 0 ? i.cls === f.itemClass : (i.bts ?? [i.bt ?? i.name]).includes(name)) && (i.conds ?? []).every(x => evalCondition(x, f) !== false))
    // The priciest first, as the rules go loudest first.
    .sort((a, b) => b.chaos - a.chaos)[0]
  if (!row) return null
  return f.baseType ? rowForBase(row, f.baseType, cfg) : row
}

const GEM_SECTIONS: Record<string, string> = { gemexc: 'Exceptional gems', gemawk: 'Awakened gems', gemtrans: 'Transfigured gems', gemvaal: 'Vaal gems', gemsup: 'Supports', gemskill: 'Skill gems' }
// A gem section's own Always show / hide rule: its section, by its comment.
export function gemSectionRule (note: string): { cat: string, name: string, shows: boolean } | null {
  const m = /: (gem[a-z]+), (always|off)\b/.exec(note)
  return m && { cat: m[1], name: GEM_SECTIONS[m[1]] ?? m[1], shows: m[2] === 'always' }
}
export const isRecipeRule = (note: string) => /: recipe: /.test(note)
export const isLevellingRule = (note: string) => /: levelling: /.test(note)

// Why an item with no row shows or hides: which of the tab's own rules it is.
export function placeLine (tier: string, note: string, f: ItemFacts, cfg: CurrencySettings): string {
  if (tier === 'mapfloor') {
    // As the filter writes it: the slider, unless normal maps are set to Always show or hide.
    const from = normalMapFrom(cfg)
    const p2 = isPoe2Loot()
    const mt = p2 ? f.waystoneTier : f.mapTier
    const [head, plain, one] = p2 ? ['Waystones', 'waystones', 'waystone'] : ['Maps', 'normal maps', 'map']
    if (cfg.mapNormal === 'auto') return `${head}: ${plain} show by price.`
    if (from > 16) return `${head}: every ${p2 ? 'plain waystone' : 'normal map'} hides. Special ${p2 ? 'waystones' : 'maps'} still show.`
    if (from <= 1) return `${head}: ${plain} of every tier show.`
    if (mt != null) return `${head}: ${plain} show from tier ${from}, so this tier ${mt} ${one} ${mt >= from ? 'shows' : 'hides'}.`
    return `${head}: ${plain} show from tier ${from}. Lower ones hide.`
  }
  const league = LEAGUE_SECTIONS.find(x => x.id === tier)
  if (league) return `League: ${league.name} is set to Always hide.`
  const recipe = /: recipe: (.+)$/.exec(note)
  if (recipe) return `Recipes: ${recipe[1]} shows at this step in maps (Loot › Recipes).`
  if (tier.startsWith('u-')) return `Uniques: the ${tier.slice(2)} rule, kept above the priced uniques.`
  const sec = gemSectionRule(note)
  if (sec) return sec.shows ? `Shown: ${sec.name} is set to Always show, which also shows gems poe.ninja doesn't list.` : `Hidden: ${sec.name} is set to Always hide.`
  if (/20% quality$/.test(note)) return 'Shown at Small by the 20% quality floor: a Gemcutter\'s Prism at the vendor.'
  return 'The Loot tab writes this rule; open it to see its items.'
}
