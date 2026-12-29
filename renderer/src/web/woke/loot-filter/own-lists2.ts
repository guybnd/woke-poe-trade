// The Loot tab's own item lists for PoE 2 (own-lists.ts has PoE 1's and the
// why): which currency, fragments and unique bases get a row comes from the
// app's PoE 2 item data, and an item with no live price is guessed from the
// last league's first days (data/poe2/day1-prices.json, in divines).
//
// PoE 2 prices on the Loot tab are in Exalted Orbs, the orb PoE 2 players
// count in (small-unit.ts): its rulers, steps and guesses all read exalts.
import type { ListRow, OwnTables } from './own-lists'
import type { Poe2DataItem } from './item-lists2'
import { POE2_LOOT } from './loot-numbers2'
import { HIGH_ROLL_UNIQUES_POE2 } from '../shared/high-roll-uniques'
import { VARIABLE_UNIQUE_NAMES_POE2 } from '../shared/variable-uniques-poe2'

// Each PoE 2 row's type: `p2->` and its Loot tab category (categoryOf).
export const P2_TYPE = 'p2->'
export const isP2Type = (type: string | null | undefined): boolean => type != null && type.startsWith(P2_TYPE)

// The game's item class for each craft category (the reference filter's own
// Class lines, testing/fixtures/filters/neversink2-regular-trimmed.filter).
const CLASS_OF: Record<string, string> = {
  Currency: 'Stackable Currency',
  Omen: 'Omen',
  SoulCore: 'Augment',
  MapFragment: 'Map Fragments',
  PinnacleKey: 'Pinnacle Keys',
  Breachstone: 'Breachstones',
  MiscMapItem: 'Misc Map Items',
  TowerAugment: 'Tablet',
  VaultKey: 'Vault Keys',
  // The game has both classes; today's logbook is of the first.
  ExpeditionLogbook: 'Expedition Logbook|Expedition Logbooks',
  BrequelFruit: 'Wombgifts',
  Incubator: 'Incubators',
  Jewel: 'Jewels',
  Relic: 'Relics'
}
// Uncut gems' class depends on the name. Charms and flasks get no rows:
// as rows the loot rules' catch-all would hide every one in the campaign;
// the filter's own rules show them by quality and area (own-base2.ts).
// The craft data files Baryas and the Inscribed Ultimatum under Misc Map
// Items, but each is a class of its own in the game's class list (and on a
// real copy's Item Class line: "Trial Coins", "Inscribed Ultimatums", which
// item-facts.ts reads as the list's "Inscribed Ultimatum").
function classOf2 (cat: string, name: string): string | undefined {
  if (cat === 'UncutSkillGem') return /Support/.test(name) ? 'Uncut Support Gems' : /Spirit/.test(name) ? 'Uncut Spirit Gems' : 'Uncut Skill Gems'
  if (cat === 'MiscMapItem' && / Barya$/.test(name)) return 'Trial Coins'
  if (cat === 'MiscMapItem' && /Inscribed Ultimatum$/.test(name)) return 'Inscribed Ultimatum'
  return CLASS_OF[cat]
}

// The Loot tab's PoE 2 category for an item, by its craft category and name.
export function category2 (cat: string, name: string): string | null {
  switch (cat) {
    case 'Currency':
      // poe.ninja's PoE 2 pages: Verisium, Forgemarks, Expedition.
      if (/Verisium|Starlit Ore$/.test(name)) return 'verisium2'
      if (/Alloy$|Flux( \(Level \d+\))?$|Infuser$/.test(name)) return 'alloys2'
      if (/^(Crimson|Scarlet|Vermilion|Sanguine|Sovereign|Eternal|Auric|Incurable|Undying) |^Sanguar (Resin|Thread|Oil)$|^Bloodvial |^Raw Bloodstone$/.test(name)) return 'forge2'
      if (/Artifact$|^Exotic Coinage$/.test(name)) return 'exped2'
      if (/Essence of |^Bloodbound Essence$/.test(name)) return 'essences2'
      if (/Catalyst$/.test(name)) return 'catalysts2'
      if (/ Liquid |^Liquid |^Distilled /.test(name)) return 'emotions2'
      if (/Splinter$/.test(name)) return 'splinters2'
      if (/(Collarbone|Jawbone|Rib|Cranium|Vertebrae|Finger)$/.test(name)) return 'abyss2'
      if (/(Orb|Shard)$|Orb of |^Mirror of Kalandra$|^Scroll of Wisdom$|Scrap$|Whetstone$|Bauble$|Prism$|Etcher$/.test(name)) return 'orbs2'
      return 'currother2'
    // Vaal Siphoner, the one PoE 2 has.
    case 'Incubator': return 'currother2'
    case 'Omen': return /^Omen of /.test(name) ? 'omens2' : 'keys2'
    case 'SoulCore':
      if (/^Legacy of /.test(name)) return 'legacy2'
      if (/Soul Core/.test(name)) return 'cores2'
      if (/\bRune\b/.test(name)) return 'runes2'
      if (/ Idol$|^Idol of /.test(name)) return 'idols2'
      return 'augments2'
    case 'UncutSkillGem': return /Support/.test(name) ? 'gemsup2' : /Spirit/.test(name) ? 'gemspirit2' : 'gemskill2'
    case 'Jewel': return 'jewels2'
    case 'Relic': return 'relics2'
    case 'BrequelFruit': return 'wombgifts2'
    // Precursor tablets: their own section, Always show (fragment-classes.ts).
    case 'TowerAugment': return 'tablets2'
    case 'MapFragment': case 'PinnacleKey': case 'Breachstone': case 'MiscMapItem':
      // The data files one copy of the logbook as a fragment.
      return name === 'Expedition Logbook' ? 'logbook2' : 'frag2'
    case 'VaultKey': return 'keys2'
    // Its own League section, orange, as PoE 1's.
    case 'ExpeditionLogbook': return 'logbook2'
  }
  return null
}

// What the game data (item-text.json) says of a gem.
export interface GemText2 { tags?: string[], tier?: number | null }

// Lineage supports (Seraph's Heart, Uul-Netol's Embrace...) drop from bosses
// and league content, and some sell for many divines. They had no row, so one
// fell to the filter's plain gem rule and looked like trash (a 4 div one).
// The game data tags most "Lineage"; a few it doesn't tag (Lundara's Gale,
// Zarokh's Revolt) are supports no uncut gem cuts (no tier) whose art sits in
// Lineage/ or whose name is a person's ("Silas' Hunger"). Supports with such
// names that an uncut gem cuts (Master's Will) aren't. Without the game data,
// the art alone.
const LINEAGE_NAME = /^\p{Lu}[\p{L}-]*'s? /u
function lineageArt (icon: string | undefined): boolean {
  const m = /\/image\/([^/]+)\//.exec(icon ?? '')
  if (!m) return false
  try {
    return /\/Lineage\//.test(atob(m[1].replace(/-/g, '+').replace(/_/g, '/')))
  } catch { return false }
}
export function isLineage2 (it: Poe2DataItem, gem?: (name: string) => GemText2 | undefined): boolean {
  if (it.namespace !== 'GEM' || it.craftable?.category !== 'Support Skill Gem') return false
  const g = gem?.(it.name)
  if (g?.tags?.includes('Lineage')) return true
  if (g) return g.tier == null && (lineageArt(it.icon) || LINEAGE_NAME.test(it.name))
  return lineageArt(it.icon)
}

// Every PoE 2 item the Loot tab lists, as [name, class, type] rows.
// `gem`: the game data's gem lines, to tell lineage supports.
export function listRows2 (items: Iterable<Poe2DataItem>, gem?: (name: string) => GemText2 | undefined): ListRow[] {
  const out: ListRow[] = []
  const seen = new Set<string>()
  for (const it of items) {
    if (!it.name || seen.has(it.name)) continue
    if (isLineage2(it, gem)) {
      seen.add(it.name)
      out.push([it.name, 'Support Gems', P2_TYPE + 'gemlineage2'])
      continue
    }
    if (it.namespace !== 'ITEM') continue
    const cat = it.craftable?.category ?? ''
    const id = category2(cat, it.name)
    const cls = classOf2(cat, it.name)
    // Jewels: rows by rarity and corruption instead (JEWEL_ROWS2).
    if (!id || !cls || id === 'jewels2') continue
    seen.add(it.name)
    out.push([it.name, cls, P2_TYPE + id])
  }
  return out
}

// The unique bases (unique name → its base) as base → uniques.
export function uniqueBases2 (items: Iterable<Poe2DataItem>): Map<string, string[]> {
  const out = new Map<string, string[]>()
  for (const it of items) {
    if (it.namespace !== 'UNIQUE' || !it.unique?.base) continue
    const on = out.get(it.unique.base) ?? []
    if (!on.includes(it.name)) on.push(it.name)
    out.set(it.unique.base, on)
  }
  return out
}

type Day1Row = [type: string, name: string, variant: string, div: number, ...rest: unknown[]]

// The first days' prices in chaos (the table's are in divines), by name
// (plain lines; uniques apart).
export function guesses2 (rows: readonly Day1Row[], divineChaos: number | null | undefined = null): { guesses: Map<string, number>, day1: Map<string, number> } {
  const k = divineChaos != null && divineChaos > 0 ? divineChaos : POE2_LOOT.divineFallback
  const guesses = new Map<string, number>()
  const day1 = new Map<string, number>()
  for (const [type, name, variant, div] of rows) {
    if (variant || !(div > 0)) continue
    const ex = div * k
    if (!guesses.has(name)) guesses.set(name, ex)
    if (/^Unique/.test(type) && !day1.has(name)) day1.set(name, ex)
  }
  return { guesses, day1 }
}

// The type a PoE 2 row carries (its third field).
export const typeOf2 = (_name: string, _cls: string, art: string): string | null => isP2Type(art) ? art : null

// PoE 2's tables, from the item data and the day-one table.
export function ownTables2 (items: readonly Poe2DataItem[], day1Rows: readonly Day1Row[], rules: OwnTables['rules'], divineChaos: number | null = null, gem?: (name: string) => GemText2 | undefined): OwnTables | null {
  const lists = listRows2(items, gem)
  if (!lists.length) return null
  const bases = uniqueBases2(items)
  const { guesses, day1 } = guesses2(day1Rows, divineChaos)
  return { lists, guesses, day1, bases: () => bases, variable: new Set([...VARIABLE_UNIQUE_NAMES_POE2, ...HIGH_ROLL_UNIQUES_POE2]), picked: new Set(HIGH_ROLL_UNIQUES_POE2), rules, typeOf: typeOf2 }
}
