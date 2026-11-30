// Ctrl+Space's item answers in PoE 2 (WOKEPOET-803): uniques, bases, gems,
// waystones, runes and soul cores, omens and the rest, from PoE 2's own item
// data (data/poe2), each a card with its facts, poe.ninja's price and links.
// A rune's or soul core's mods are searched too: "dexterity" lists the ones
// that give it. Plain functions, so they test without the palette; index.ts
// feeds them the live data. Loaded only in PoE 2, as its own chunk.
import { matchRank } from '../search'
import { formatChaos } from '../../ui/format'
import { POE2_GROUPS, POE2_MOD_GROUP } from './groups'
import type { Poe2Kind } from './groups'
import type { Lookup, LookupAction, LookupCard, LookupRow, LookupSection } from '../lookups/types'

// PoE 2's item rows carry a few fields PoE 1's BaseType doesn't name.
export interface Poe2Augment {
  categories: string[]
  string: string
  values: number[]
  socketBound?: boolean
}
export interface Poe2Item {
  name: string
  refName: string
  namespace: string
  icon?: string
  tags?: string[]
  craftable?: { category: string }
  unique?: { base: string }
  gem?: { awakened?: boolean, transfigured?: boolean }
  armour?: { ar?: number[], ev?: number[], es?: number[] }
  map?: { tier?: number }
  augment?: Poe2Augment[]
}

// Gear: a base with these classes is a base type, with its uniques.
const GEAR = new Set([
  'Amulet', 'Ring', 'Belt', 'Gloves', 'Boots', 'Body Armour', 'Helmet', 'Shield', 'Buckler', 'Focus', 'Quiver',
  'Bow', 'Crossbow', 'Claw', 'Dagger', 'Flail', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Two Hand Axe',
  'Two Hand Mace', 'Two Hand Sword', 'Spear', 'Staff', 'Warstaff', 'Wand', 'Sceptre', 'Talisman',
  'Flask', 'Charm', 'Jewel', 'Relic'
])
const CATEGORY_LABEL: Record<string, string> = {
  'SoulCore': 'Socketable',
  'MapFragment': 'Fragment',
  'PinnacleKey': 'Pinnacle key',
  'VaultKey': 'Reliquary key',
  'TowerAugment': 'Precursor tablet',
  'MiscMapItem': 'Map item',
  'UncutSkillGem': 'Uncut gem',
  'BrequelFruit': 'Brequel fruit',
  'ExpeditionLogbook': 'Logbook',
  'QuestItem': 'Quest item',
  'MetaSkillGem': 'Meta gem',
  'Active Skill Gem': 'Skill gem',
  'Support Skill Gem': 'Support gem'
}
export function categoryLabel (category: string | undefined): string {
  if (!category) return 'Item'
  return CATEGORY_LABEL[category] ?? category
}

export function kindOf (item: Poe2Item): Poe2Kind {
  if (item.namespace === 'UNIQUE') return 'unique'
  if (item.namespace === 'GEM') return 'gem'
  const cat = item.craftable?.category
  if (cat === 'Map' && item.map) return 'waystone'
  if (cat === 'SoulCore') return 'rune'
  if (cat === 'Omen') return 'omen'
  if (cat === 'Currency') return 'currency'
  if (cat && GEAR.has(cat)) return 'base'
  return 'other'
}

// ---- the index ----

export interface Poe2Entry {
  name: string
  kind: Poe2Kind
  item: Poe2Item
  // Every base a unique is on (Ab Aeterno: Grand Cuisses and its Runemastered one).
  bases: string[]
  // A rune's mods, one line per slot group, merged from every copy of its row.
  mods: Array<{ slots: string, line: string }>
}
export interface Poe2Index {
  entries: Poe2Entry[]
  byName: Map<string, Poe2Entry>
  // Base name -> its uniques' names.
  uniquesOn: Map<string, string[]>
}

// The data has some names twice (a gem's two rows, a rune's copies): one entry
// each, by namespace and name.
export function buildPoe2Index (items: Iterable<Poe2Item>): Poe2Index {
  const byKey = new Map<string, Poe2Entry>()
  const uniquesOn = new Map<string, string[]>()
  for (const item of items) {
    if (!item.name || (item.namespace !== 'UNIQUE' && item.namespace !== 'GEM' && item.namespace !== 'ITEM')) continue
    if (item.craftable?.category === 'QuestItem') continue
    const key = `${item.namespace}|${item.name}`
    let entry = byKey.get(key)
    if (!entry) {
      entry = { name: item.name, kind: kindOf(item), item, bases: [], mods: [] }
      byKey.set(key, entry)
    }
    const base = item.unique?.base
    if (base && !entry.bases.includes(base)) {
      entry.bases.push(base)
      const list = uniquesOn.get(base) ?? []
      if (!list.includes(item.name)) list.push(item.name)
      uniquesOn.set(base, list)
    }
    for (const a of item.augment ?? []) {
      const mod = { slots: slotLabel(a.categories), line: augmentLine(a) }
      if (!entry.mods.some(m => m.slots === mod.slots && m.line === mod.line)) entry.mods.push(mod)
    }
  }
  const entries = [...byKey.values()]
  // A name is a unique's first, then a gem's, then an item's.
  const byName = new Map<string, Poe2Entry>()
  for (const ns of ['UNIQUE', 'GEM', 'ITEM']) {
    for (const e of entries) if (e.item.namespace === ns && !byName.has(e.name)) byName.set(e.name, e)
  }
  return { entries, byName, uniquesOn }
}

// ---- a rune's mods ----

const MARTIAL = ['Bow', 'Claw', 'Crossbow', 'Dagger', 'Flail', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Spear', 'Talisman', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword', 'Warstaff']
const ARMOUR = ['Helmet', 'Body Armour', 'Boots', 'Gloves', 'Buckler', 'Focus', 'Shield']
const PLURAL: Record<string, string> = {
  'Body Armour': 'Body armours',
  'Staff': 'Staves',
  'Warstaff': 'Warstaves',
  'Focus': 'Foci',
  'Talisman': 'Talismans'
}
function plural (category: string): string {
  return PLURAL[category] ?? `${category}s`
}
function listWords (words: string[]): string {
  if (words.length < 2) return words[0] ?? ''
  return `${words.slice(0, -1).join(', ')} and ${words[words.length - 1]}`
}
const sameSet = (a: readonly string[], b: readonly string[]) => a.length === b.length && b.every(x => a.includes(x))

// Where a mod applies: "Martial weapons", "Armour", or the classes by name.
export function slotLabel (categories: readonly string[]): string {
  const rest = [...categories]
  const parts: string[] = []
  if (sameSet(rest, [...MARTIAL, 'Staff', 'Wand', ...ARMOUR, 'Sceptre'])) return 'Any gear'
  if (MARTIAL.every(c => rest.includes(c))) {
    parts.push('Martial weapons')
    for (const c of MARTIAL) rest.splice(rest.indexOf(c), 1)
  }
  if (ARMOUR.every(c => rest.includes(c))) {
    parts.push('Armour')
    for (const c of ARMOUR) rest.splice(rest.indexOf(c), 1)
  }
  for (const c of rest) parts.push(plural(c))
  const text = listWords(parts.map((p, i) => i ? p.toLowerCase() : p))
  return text || 'Gear'
}

// "# to Dexterity" [9] -> "+9 to Dexterity"; "# to # added..." [12, 18] fills
// both; one "#" with two values is a range, "(1-2)%".
export function augmentLine (a: Pick<Poe2Augment, 'string' | 'values'>): string {
  const holes = (a.string.match(/#/g) ?? []).length
  const v = a.values ?? []
  let line: string
  if (!holes) {
    line = a.string
  } else if (holes === 1 && v.length === 2 && v[0] !== v[1]) {
    line = a.string.replace('#', `(${v[0]}-${v[1]})`)
  } else {
    let i = 0
    line = a.string.replace(/#/g, () => String(v[Math.min(i++, v.length - 1)] ?? '#'))
  }
  // The game writes a flat "to" bonus with its sign: "+9 to Dexterity".
  if (/^#%? to /.test(a.string) && !line.startsWith('-') && !line.startsWith('(')) line = `+${line}`
  return line.replace(/\s*\n\s*/g, ' ')
}

// ---- links ----

export function poe2dbUrl (name: string): string {
  return `https://poe2db.tw/us/${encodeURIComponent(name.replaceAll("'", '').replaceAll(' ', '_'))}`
}
export function poe2WikiUrl (name: string): string {
  return `https://www.poe2wiki.net/wiki/${encodeURIComponent(name.replaceAll(' ', '_'))}`
}

// What the trade site searches for: a unique by name, anything else by base.
export function tradeQuery (entry: Pick<Poe2Entry, 'name' | 'kind'>): { name?: string, type?: string } {
  return entry.kind === 'unique' ? { name: entry.name } : { type: entry.name }
}

// ---- cards ----

export interface Poe2Deps {
  // poe.ninja's price in chaos, or null.
  price: (name: string, namespace: string) => number | null
  divine: number | null
  // Trade site search page for a query, or null without a league.
  tradeUrl: (query: { name?: string, type?: string }) => string | null
  // poe.ninja's prices are in, so "no price" means none.
  pricesLoaded: boolean
}

function priceRow (entry: Poe2Entry, deps: Poe2Deps): LookupRow {
  const chaos = deps.price(entry.name, entry.item.namespace)
  if (chaos != null) return { label: 'poe.ninja', chaos, bulk: entry.kind !== 'unique' && entry.kind !== 'base' }
  return { label: 'poe.ninja', value: deps.pricesLoaded ? 'No price' : 'Prices still loading', dim: true }
}

function kindLine (entry: Poe2Entry, index: Poe2Index): string {
  const cat = entry.item.craftable?.category
  switch (entry.kind) {
    case 'unique': {
      const base = entry.bases.map(b => index.byName.get(b)?.item.craftable?.category).find(Boolean)
      return base ? `Unique ${categoryLabel(base).toLowerCase()}` : 'Unique'
    }
    case 'base': return `${categoryLabel(cat)} base`
    case 'gem': return categoryLabel(cat)
    case 'waystone': return `Waystone, tier ${entry.item.map?.tier ?? '?'}`
    case 'rune': return runeKind(entry.name)
    case 'omen': return 'Omen'
    case 'currency': return 'Currency'
    default: return categoryLabel(cat)
  }
}
function runeKind (name: string): string {
  if (/Soul Core/.test(name)) return 'Soul core'
  if (/Rune/.test(name)) return 'Rune'
  if (/Idol$/.test(name)) return 'Idol'
  return 'Socketable'
}

function defenceRows (item: Poe2Item | undefined): LookupRow[] {
  const a = item?.armour
  if (!a) return []
  const rows: LookupRow[] = []
  const show = (label: string, v?: number[]) => {
    if (!v?.length) return
    rows.push({ label, value: v[0] === v[v.length - 1] ? String(v[0]) : `${v[0]}-${v[v.length - 1]}` })
  }
  show('Armour', a.ar)
  show('Evasion', a.ev)
  show('Energy Shield', a.es)
  return rows
}

function itemRow (name: string, namespace: string, deps: Poe2Deps): LookupRow {
  return { label: name, item: { name }, chaos: deps.price(name, namespace) }
}

export function poe2Card (entry: Poe2Entry, index: Poe2Index, deps: Poe2Deps): LookupCard {
  const sections: LookupSection[] = []
  const facts: LookupRow[] = [priceRow(entry, deps)]
  const kind = kindLine(entry, index)
  if (entry.kind === 'unique') {
    for (const base of entry.bases) facts.push({ label: entry.bases.length > 1 ? 'On base' : 'Base', value: base })
    facts.push(...defenceRows(index.byName.get(entry.bases[0])?.item).map(r => ({ ...r, label: `Base ${r.label.toLowerCase()}` })))
  } else if (entry.kind === 'base') {
    facts.push(...defenceRows(entry.item))
  } else if (entry.kind === 'waystone' && entry.item.map?.tier != null) {
    facts.push({ label: 'Tier', value: String(entry.item.map.tier) })
  }
  sections.push({ rows: facts })
  if (entry.mods.length) {
    // One section per slot group, its mod lines under it.
    const bySlot = new Map<string, string[]>()
    for (const m of entry.mods) bySlot.set(m.slots, [...bySlot.get(m.slots) ?? [], m.line])
    for (const [slots, lines] of bySlot) sections.push({ label: slots, text: lines })
  }
  const uniques = entry.kind === 'base' ? index.uniquesOn.get(entry.name) ?? [] : []
  if (uniques.length) {
    const rows = uniques.map(u => itemRow(u, 'UNIQUE', deps))
      .sort((a, b) => (b.chaos ?? -1) - (a.chaos ?? -1) || a.label.localeCompare(b.label))
    sections.push({ label: 'Uniques on this base', rows })
  }
  const actions: LookupAction[] = []
  const trade = deps.tradeUrl(tradeQuery(entry))
  if (trade) actions.push({ label: 'Trade site', url: trade })
  actions.push({ label: 'poe2db', url: poe2dbUrl(entry.name) })
  actions.push({ label: 'Wiki', url: poe2WikiUrl(entry.name) })
  actions.push({ label: 'Copy name', copy: entry.name })
  const chaos = facts[0].chaos
  return {
    id: `poe2:${entry.item.namespace}:${entry.name}`,
    group: POE2_GROUPS[entry.kind],
    name: entry.name,
    sub: chaos != null ? `${kind} · ${formatChaos(chaos, deps.divine)}` : kind,
    icon: entry.item.icon || iconFor(entry.kind),
    tip: { name: entry.name },
    sections,
    actions
  }
}

function iconFor (kind: Poe2Kind): string {
  switch (kind) {
    case 'gem': return 'fas fa-gem'
    case 'waystone': return 'fas fa-map'
    case 'omen': return 'fas fa-eye'
    case 'rune': return 'fas fa-circle-dot'
    default: return 'fas fa-cube'
  }
}

// ---- the search ----

// Rows a group can list before "keep typing".
export const POE2_GROUP_LIMIT = 40

function words (q: string): string[] {
  return q.toLowerCase().split(/\s+/).filter(Boolean)
}

export function poe2Lookup (index: Poe2Index, deps: Poe2Deps): Lookup {
  return (query) => {
    const q = query.trim()
    if (q.length < 2) return []
    const hits: Array<{ entry: Poe2Entry, rank: number, chaos: number | null }> = []
    for (const entry of index.entries) {
      const rank = matchRank(entry.name, q)
      // Two or three letters find a name's start or its words' starts only.
      if (rank < 0 || (rank === 2 && q.length < 4)) continue
      hits.push({ entry, rank, chaos: deps.price(entry.name, entry.item.namespace) })
    }
    hits.sort((a, b) => a.rank - b.rank || (b.chaos ?? -1) - (a.chaos ?? -1) || a.entry.name.length - b.entry.name.length || a.entry.name.localeCompare(b.entry.name))
    const count = new Map<Poe2Kind, number>()
    const cards: LookupCard[] = []
    for (const h of hits) {
      const n = count.get(h.entry.kind) ?? 0
      if (n >= POE2_GROUP_LIMIT) continue
      count.set(h.entry.kind, n + 1)
      cards.push(poe2Card(h.entry, index, deps))
    }
    return [...cards, ...modCards(index, deps, q, new Set(cards.map(c => c.id)))]
  }
}

// Runes and soul cores whose mods have every word typed: "dexterity",
// "spirit", "armour". The line that matched is the result's second line.
function modCards (index: Poe2Index, deps: Poe2Deps, q: string, shown: ReadonlySet<string>): LookupCard[] {
  if (q.length < 3) return []
  const ws = words(q)
  const out: Array<{ card: LookupCard, chaos: number | null }> = []
  for (const entry of index.entries) {
    if (!entry.mods.length) continue
    const hit = entry.mods.find(m => ws.every(w => m.line.toLowerCase().includes(w)))
    if (!hit) continue
    const card = poe2Card(entry, index, deps)
    if (shown.has(card.id)) continue
    out.push({ card: { ...card, id: `${card.id}:mod`, group: POE2_MOD_GROUP, sub: `${hit.line} · ${hit.slots}` }, chaos: deps.price(entry.name, entry.item.namespace) })
  }
  return out.sort((a, b) => (b.chaos ?? -1) - (a.chaos ?? -1) || a.card.name.localeCompare(b.card.name))
    .slice(0, POE2_GROUP_LIMIT)
    .map(o => o.card)
}
