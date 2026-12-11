// The PoE 2 Loot tab's shape, read from NeverSink's PoE 2 filter: its
// FilterBlade tags (`Show # $type->currency $tier->a`) name the rule group and
// the step inside it. Each group is a section with a ruler of its steps; the
// rail lists loot classes (Currency, Waystones, Uniques, ...), each holding
// the sections that belong to it. A group this table doesn't know still shows,
// under Other, so a new NeverSink version never loses a rule.
import type { FilterAction, FilterBlock, FilterDoc } from '../parse'
import { tierLabel } from '../names'

export interface LootClass2 {
  id: string
  name: string
  // Item art for the rail (PoE 2 names), or a Font Awesome class.
  art?: string
  fa: string
}

// Rail order, as PoE 1's Loot tab: what's worth most first.
export const CLASSES2: LootClass2[] = [
  { id: 'currency', name: 'Currency', art: 'Divine Orb', fa: 'fas fa-coins' },
  { id: 'socketables', name: 'Runes and cores', art: 'Greater Rune of Leadership', fa: 'fas fa-gem' },
  { id: 'waystones', name: 'Waystones', art: 'Waystone (Tier 15)', fa: 'fas fa-map' },
  { id: 'fragments', name: 'Fragments and keys', art: 'Simulacrum Splinter', fa: 'fas fa-key' },
  { id: 'uniques', name: 'Uniques', fa: 'fas fa-star' },
  { id: 'gems', name: 'Gems', art: 'Uncut Skill Gem', fa: 'fas fa-gem' },
  { id: 'jewels', name: 'Jewels and relics', art: 'Sapphire', fa: 'fas fa-circle' },
  { id: 'flasks', name: 'Flasks and charms', art: 'Ultimate Life Flask', fa: 'fas fa-flask' },
  { id: 'gold', name: 'Gold', fa: 'fas fa-coins' },
  { id: 'rares', name: 'Rare gear', fa: 'fas fa-shield-alt' },
  { id: 'gear', name: 'Normal and magic gear', fa: 'fas fa-tshirt' },
  { id: 'levelling', name: 'Levelling', fa: 'fas fa-seedling' },
  { id: 'other', name: 'Other', fa: 'fas fa-ellipsis-h' }
]

// NeverSink's group ($type) → loot class and section name. Longest prefix wins.
const GROUPS: Array<[prefix: string, cls: string, name: string]> = [
  ['currency->leveling', 'levelling', 'Levelling currency'],
  ['currency->splinter', 'fragments', 'Splinters'],
  ['currency->catalysts', 'currency', 'Catalysts'],
  ['currency->emotions', 'currency', 'Distilled emotions'],
  ['currency->essence', 'currency', 'Essences'],
  ['currency->omen', 'currency', 'Omens'],
  ['currency', 'currency', 'Currency'],
  ['xenotiering', 'currency', 'New league currency'],
  ['specialcurrency->wombgifts', 'currency', 'Wombgifts'],
  ['verisium', 'currency', 'Verisium'],
  ['sockets', 'socketables', 'Runes and soul cores'],
  ['waystone->hiders', 'waystones', 'Waystone hiding'],
  ['waystones', 'waystones', 'Waystones'],
  ['maplike', 'fragments', 'Vault keys and logbooks'],
  ['fragments', 'fragments', 'Fragments and tablets'],
  ['miscmapitemsextra', 'fragments', 'Trial keys'],
  ['uniques', 'uniques', 'Uniques'],
  ['gems->uncut', 'gems', 'Uncut gems'],
  ['gems->lineage', 'gems', 'Lineage gems'],
  ['gems', 'gems', 'Gems'],
  ['jewels', 'jewels', 'Jewels'],
  ['relics', 'jewels', 'Relics'],
  ['endgame->charms', 'flasks', 'Charms'],
  ['endgame->flasks', 'flasks', 'Flasks'],
  ['gold', 'gold', 'Gold'],
  ['ut->rare', 'rares', 'Unidentified rares by mod tier'],
  ['ut->magic', 'gear', 'Unidentified magic by mod tier'],
  ['rr->jewelleryeg', 'rares', 'Rare jewellery (early game)'],
  ['rr->jewellery', 'rares', 'Rare jewellery'],
  ['rr', 'rares', 'Rare gear by base'],
  ['endgame->jewellery', 'rares', 'Endgame jewellery'],
  ['rare->salvagable', 'rares', 'Rares to salvage'],
  ['decorators->rareeg', 'rares', 'Rare highlights'],
  ['endgame->conditionalhiders->rare', 'rares', 'Rare hiding'],
  ['endgame->salvagable', 'gear', 'Gear to salvage'],
  ['endgame->normalcraft', 'gear', 'Crafting bases'],
  ['endgame->conditionalhiders', 'gear', 'Crafting base hiding'],
  ['exoticbases', 'gear', 'Exotic bases'],
  ['exoticmods', 'gear', 'Exotic mods'],
  ['exotic', 'gear', 'Exceptional items'],
  ['chancing', 'gear', 'Chancing bases'],
  ['leveling', 'levelling', 'Levelling'],
  ['decorators->leveling', 'levelling', 'Levelling highlights']
]

function groupOf (type: string): { cls: string, name: string } {
  let best: [string, string, string] | null = null
  for (const g of GROUPS) {
    if ((type === g[0] || type.startsWith(g[0] + '->')) && (!best || g[0].length > best[0].length)) best = g
  }
  if (best) {
    // A levelling group's own words are clearer than one name for all of them.
    if (best[0] === 'leveling' && type !== 'leveling') return { cls: best[1], name: `Levelling: ${words(type.slice('leveling->'.length))}` }
    return { cls: best[1], name: best[2] }
  }
  return { cls: 'other', name: capital(words(type)) }
}

const words = (type: string) => type.split('->').join(' ').replace(/_/g, ' ')
const capital = (s: string) => s ? s[0].toUpperCase() + s.slice(1) : s

// Step names: NeverSink's letter tiers keep their letter (S is the best);
// the rest read from their tag.
const STEP_WORDS: Record<string, string> = {
  s: 'S',
  a: 'A',
  b: 'B',
  c: 'C',
  d: 'D',
  e: 'E',
  exhide: 'Hidden',
  restex: 'Unknown',
  supplymagic: 'Supplies',
  supplieslow: 'Low supplies',
  supplylow: 'Supplies',
  any: 'Any',
  hideable: 'Hideable',
  earlyleague: 'Early league',
  final: 'Rest'
}

export function stepName (tier: string): string {
  if (STEP_WORDS[tier]) return STEP_WORDS[tier]
  let m = /^waystone_t(\d+)$/.exec(tier)
  if (m) return `Tier ${m[1]}`
  m = /^deco_wsup_t(\d+)$/.exec(tier)
  if (m) return `Tier ${m[1]} upgrade`
  m = /^stack(\d)(lvl)?$/.exec(tier)
  if (m) return `Pile ${m[1]}${m[2] ? ', levelling' : ''}`
  return tierLabel(tier)
}

export interface Step2 {
  // `${type}|${tier}`: the key edits are kept under.
  key: string
  type: string
  tier: string
  name: string
  // NeverSink's blocks for this step, in file order (often one).
  blocks: FilterBlock[]
  // The first shown block's look (or the first block's), for the tag.
  actions: FilterAction[]
  visibility: 'Show' | 'Hide' | 'Minimal'
  // Commented out in NeverSink's file at this strictness.
  disabled: boolean
  // Exact BaseType names this step lists.
  bases: string[]
  // Its other conditions, in words (the tag's hover).
  when: string
}

export interface Section2 {
  // NeverSink's group ($type).
  type: string
  cls: string
  name: string
  // Best first, as NeverSink orders them.
  steps: Step2[]
}

export const stepKey = (type: string, tier: string) => `${type}|${tier}`

// Conditions shown on a step's hover: everything but the list of bases.
function whenOf (blocks: FilterBlock[]): string {
  const b = blocks[0]
  if (!b) return ''
  return b.conditions.filter(c => c.key !== 'BaseType').map(c => [c.key, c.op, c.count ?? '', ...c.values.map(v => /\s/.test(v) ? `"${v}"` : v)].filter(Boolean).join(' ')).join(' · ')
}

// Groups the doc's tagged blocks into sections and steps, in file order.
export function readSections (doc: FilterDoc): Section2[] {
  const byType = new Map<string, Section2>()
  for (const b of doc.blocks) {
    if (!b.type || !b.tier || b.added) continue
    let sec = byType.get(b.type)
    if (!sec) {
      const g = groupOf(b.type)
      byType.set(b.type, sec = { type: b.type, cls: g.cls, name: g.name, steps: [] })
    }
    const key = stepKey(b.type, b.tier)
    let step = sec.steps.find(s => s.key === key)
    if (!step) {
      step = { key, type: b.type, tier: b.tier, name: stepName(b.tier), blocks: [], actions: [], visibility: b.visibility, disabled: true, bases: [], when: '' }
      sec.steps.push(step)
    }
    step.blocks.push(b)
  }
  for (const sec of byType.values()) {
    for (const s of sec.steps) {
      const live = s.blocks.find(b => !b.disabled)
      const lead = live ?? s.blocks[0]
      s.disabled = !live
      s.visibility = lead.visibility
      s.actions = lead.actions
      s.bases = [...new Set(s.blocks.flatMap(b => b.conditions.filter(c => c.key === 'BaseType' && c.op === '==').flatMap(c => c.values)))]
      s.when = whenOf(s.blocks)
    }
  }
  // Two names the same in one class: add NeverSink's group words to tell them apart.
  const all = [...byType.values()]
  const clash = all.filter(s => all.some(o => o !== s && o.cls === s.cls && o.name === s.name))
  for (const s of clash) s.name = `${s.name} (${words(s.type)})`
  return all
}

export function sectionsOf (sections: Section2[], cls: string): Section2[] {
  return sections.filter(s => s.cls === cls)
}

// Each base's home step in a section, built once per section (sections are
// rebuilt whenever the doc changes, so the cache never goes stale).
const homes = new WeakMap<Section2, Map<string, Step2>>()
function homeMap (sec: Section2): Map<string, Step2> {
  let map = homes.get(sec)
  if (map) return map
  map = new Map()
  const at = new Map<string, number>()
  for (const st of sec.steps) {
    for (const b of st.blocks) {
      if (b.disabled) continue
      for (const c of b.conditions) {
        if (c.key !== 'BaseType' || c.op !== '==') continue
        for (const v of c.values) {
          const was = at.get(v)
          if (was == null || b.index < was) {
            at.set(v, b.index)
            map.set(v, st)
          }
        }
      }
    }
  }
  homes.set(sec, map)
  return map
}

export function homeStepIn (sec: Section2, base: string): Step2 | null {
  return homeMap(sec).get(base) ?? null
}

// Steps that can take a moved item: a live rule with a list of bases.
export function canTakeItems (step: Step2): boolean {
  return step.blocks.some(b => !b.disabled && b.conditions.some(c => c.key === 'BaseType' && c.op === '=='))
}
