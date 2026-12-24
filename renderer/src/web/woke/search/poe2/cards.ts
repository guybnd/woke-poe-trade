// Ctrl+Space's item answers in PoE 2: uniques, bases, gems, waystones, runes
// and soul cores, omens and the rest, from PoE 2's own item data
// (data/poe2), each a card with its facts, poe.ninja's price and links. A
// rune's or soul core's mods are searched too: "dexterity" lists the ones
// that give it. Plain functions, so they test without the palette; index.ts
// feeds them the live data. Loaded only in PoE 2, as its own chunk.
import { defenceLines } from './defences'
import { matchRank } from '../search'
import { formatChaos } from '../../ui/format'
import { POE2_GROUPS, POE2_MOD_GROUP } from './groups'
import type { Poe2Kind } from './groups'
import { isImageIcon } from '../lookups/types'
import type { Poe2Gem, Poe2Stackable, Poe2UniqueInfo } from '@/assets/data/poe2/wiki'
import { template } from '@/assets/data/poe2/mod-tiers'
import type { Poe2Mod } from '@/assets/data/poe2/mod-tiers'
import { MOD_GROUP } from '../groups'
import type { Lookup, LookupAction, LookupCard, LookupRow, LookupSection, LookupTableHead } from '../lookups/types'
import type { LadderRow } from '../../ui/tooltip/tooltip'
import { poe2LookupUrl } from '@/web/woke/item-lookup/poe2/links'
import { UNCUT, cheapestUncut, uncutKindFor, uncutName } from './uncut'
import { poe2GemRange, poe2GemTip } from '../../ui/tooltip/poe2/gem-tip'
import { limitText } from '../../ui/tooltip/poe2/limit'
import { shownLines } from '../../ui/tooltip/poe2/hidden-lines'
import { poe2SlotLines } from '../../ui/tooltip/gear-groups'
import { withVaries } from '../../ui/tooltip/poe2/varies'
import { ATTRIBUTE_NAMES, attributeAt } from '../../ui/tooltip/poe2/gem-attributes'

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
  // A 0.5 gem 1.0 removed (Rapid Attacks III): kept so an old copy reads, never searched.
  gone?: boolean
}

// Gear: a base with these classes is a base type, with its uniques (the
// martial weapons and armour join below).
// Traps (TrapTool) are two-handed weapons with their own mods, but not martial
// weapons: a rune's "Martial weapons" list doesn't name them (slotLabel).
const GEAR = new Set(['Amulet', 'Ring', 'Belt', 'Quiver', 'Staff', 'Wand', 'Sceptre', 'Flask', 'Charm', 'Jewel', 'Relic', 'TrapTool'])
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
  'TrapTool': 'Trap',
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
  // Each copy's defences, for a base listed more than once (defences.ts).
  armours?: Armour[]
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
    if (item.gone) continue
    // The trade site's placeholders, never dropped: "INCOMPLETE" uniques, "[DNT]" items.
    if (item.name === 'INCOMPLETE' || item.name.startsWith('[DNT]')) continue
    const key = `${item.namespace}|${item.name}`
    let entry = byKey.get(key)
    if (!entry) {
      entry = { name: item.name, kind: kindOf(item), item, bases: [], mods: [], armours: item.armour ? [item.armour] : [] }
      byKey.set(key, entry)
    } else {
      // Copies of a base with other defences (Ascetic Garb): their span.
      if (item.armour) {
        entry.item = { ...entry.item, armour: mergeArmour(entry.item.armour, item.armour) }
        entry.armours = [...entry.armours ?? [], item.armour]
      }
      // A gem whose copies disagree (Unleash): the support row, when its art is a support's.
      if (item.craftable?.category === 'Support Skill Gem' && entry.item.craftable?.category !== item.craftable.category && /Support/.test(entry.item.icon ?? '')) {
        entry.item = { ...entry.item, craftable: item.craftable }
        entry.kind = kindOf(entry.item)
      }
    }
    const base = item.unique?.base
    if (base && !entry.bases.includes(base)) {
      entry.bases.push(base)
      const list = uniquesOn.get(base) ?? []
      if (!list.includes(item.name)) list.push(item.name)
      uniquesOn.set(base, list)
    }
    for (const a of splitAugments(item.augment ?? [])) {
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

type Armour = NonNullable<Poe2Item['armour']>
function mergeArmour (a: Armour | undefined, b: Armour): Armour {
  if (!a) return b
  const span = (x?: number[], y?: number[]) => {
    const all = [...x ?? [], ...y ?? []]
    return all.length ? [Math.min(...all), Math.max(...all)] : undefined
  }
  return { ar: span(a.ar, b.ar), ev: span(a.ev, b.ev), es: span(a.es, b.es) }
}

// ---- a rune's mods ----

// The data splits a mod with several stats into a row per stat, each row with
// every stat's values (Rune of Accumulation: Life [3, 1], Mana [3, 1]). A run
// of such rows gets one value each: Life 3, Mana 1.
export function splitAugments (list: readonly Poe2Augment[]): Poe2Augment[] {
  const out: Poe2Augment[] = []
  for (let i = 0; i < list.length;) {
    const a = list[i]
    let j = i + 1
    while (j < list.length && sameSet(list[j].categories, a.categories) && sameValues(list[j].values, a.values)) j++
    const run = list.slice(i, j)
    if (run.length > 1 && run.length === a.values.length) run.forEach((r, k) => out.push({ ...r, values: [a.values[k]] }))
    else out.push(...run)
    i = j
  }
  return out
}
const sameValues = (a: readonly number[], b: readonly number[]) => a.length === b.length && a.every((v, i) => v === b[i])

const MARTIAL = ['Bow', 'Claw', 'Crossbow', 'Dagger', 'Flail', 'One Hand Axe', 'One Hand Mace', 'One Hand Sword', 'Spear', 'Talisman', 'Two Hand Axe', 'Two Hand Mace', 'Two Hand Sword', 'Warstaff']
const ARMOUR = ['Helmet', 'Body Armour', 'Boots', 'Gloves', 'Buckler', 'Focus', 'Shield']
for (const c of [...MARTIAL, ...ARMOUR]) GEAR.add(c)
const PLURAL: Record<string, string> = {
  'Body Armour': 'Body armours',
  'Staff': 'Staves',
  'Warstaff': 'Warstaves',
  'Focus': 'Foci',
  'Talisman': 'Talismans',
  'TrapTool': 'Traps'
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
// both. A negative "increased" reads as the game writes it: "25% reduced".
export function augmentLine (a: Pick<Poe2Augment, 'string' | 'values'>): string {
  const v = a.values ?? []
  let i = 0
  let line = a.string.replace(/#/g, () => String(v[Math.min(i++, v.length - 1)] ?? '#'))
  // The game writes a flat "to" bonus with its sign: "+9 to Dexterity".
  if (/^#%? to /.test(a.string) && !line.startsWith('-')) line = `+${line}`
  line = line.replace(/-(\d+(?:\.\d+)?%) increased/g, '$1 reduced').replace(/-(\d+(?:\.\d+)?%) more/g, '$1 less')
  return line.replace(/\s*\n\s*/g, ' ')
}

// ---- links ----

// The same pages as Item info's hotkeys (item-lookup/poe2/links.ts).
export function poe2dbUrl (name: string): string {
  return poe2LookupUrl('poedb', { rawText: '', info: { refName: name } })
}
export function poe2WikiUrl (name: string): string {
  return poe2LookupUrl('wiki', { rawText: '', info: { refName: name } })
}

// What the trade site searches for: a unique by name, anything else by base.
export function tradeQuery (entry: Pick<Poe2Entry, 'name' | 'kind'>): { name?: string, type?: string } {
  return entry.kind === 'unique' ? { name: entry.name } : { type: entry.name }
}

// ---- cards ----

// `damage` and `speed`: an attack's damage and speed as % of base.
export interface Poe2GemLevel { cost?: string, reserve?: string, cooldown?: number, damage?: number, speed?: number, lines?: string[] }
// `damage`: the set's own Attack Damage % by level (Sunder's Shockwave hits for
// less than its Wave); `crit`: its own crit chance %. The tooltip shows the picked tab's.
export interface Poe2GemTab { name?: string, static?: string[], levels?: Record<string, string[]>, damage?: Record<string, number>, crit?: number }
export interface Poe2GemLevels {
  supports?: string[]
  // Seconds.
  cast?: number
  // Percent.
  crit?: number
  quality?: string
  // What quality also adds with the Gemling Legionnaire's Advanced Thaumaturgy.
  altQuality?: string
  static?: string[]
  // Its stat sets as the game's tabs ("Slam", "Explosion"): each one's own
  // lines, fixed and by level. Set 0's has no name when the game gives none.
  tabs?: Poe2GemTab[]
  // The weapons it needs, as its tooltip says ("Any Melee Martial Weapon").
  weapons?: string[]
  // The character level each gem level needs (index = gem level, 0: none); a
  // gem without its own takes the file's shared table (see the tooltip loader).
  requires?: number[]
  // How its attribute requirement splits: Str, Dex, Int in % (gem-attributes.ts).
  attributes?: number[]
  levels?: Record<string, Poe2GemLevel>
}

// A gem's numbers by level, as poedb lays them out: a row per level, a
// column per number that changes (what it needs, costs, deals). A changing
// line's column is headed by the game's own wording ("Limit # Fissures"),
// wrapped; lines sharing a column list the rest on hover. A column that
// holds still for some levels and then steps up (Entangle's fissure limit:
// 4, 4, 4, 4, 5) is lit only where it steps, and its header lists the
// levels it steps at; a column that changes every level isn't lit (pick
// page Ls5SzWpjXWRoDMUbB1BVqg). Levels past 20 (corruption, +levels) fold
// away. What stays the same is in the gem's tooltip above it.
const NUM = /-?\d+(?:\.\d+)?/g
// The last level a gem reaches without corruption or +levels.
const NATURAL = 20
type LevelCell = (lvl: number, r: Poe2GemLevel) => string
export function gemLevelSections (g: Poe2GemLevels, from = 1): LookupSection[] {
  // From the lowest level the gem can be (its uncut tier).
  const levels = Object.entries(g.levels ?? {}).map(([l, r]) => [Number(l), r] as const).filter(([l]) => l >= from).sort((a, b) => a[0] - b[0])
  if (levels.length < 2) return []
  const cols: Array<{ head: string, pre?: string, title?: string, cell: LevelCell }> = []
  const varies = (f: LevelCell) => new Set(levels.map(([l, r]) => f(l, r))).size > 1
  const add = (head: string, cell: LevelCell, title?: string) => { if (varies(cell)) cols.push({ head, cell, ...(title ? { title } : {}) }) }
  // The character level it needs ("Requires" read as "requires what"). The
  // game's table stops at 20: past it, 20's. Level 1 needs nothing, which
  // is level 1.
  const charLevel = (l: number) => g.requires?.[Math.min(l, g.requires.length - 1)] ?? 0
  add('Char level', l => g.requires ? String(charLevel(l) || 1) : '')
  // What it needs of each attribute at that character level ("what about
  // stat requirement?").
  ;(g.attributes ?? []).forEach((p, k) => { if (p) add(ATTRIBUTE_NAMES[k], l => String(attributeAt(charLevel(l), p) || '')) })
  // "5 Mana": the number under a "Mana" heading when every cost is mana.
  const mana = levels.every(([, r]) => !r.cost || / Mana$/.test(r.cost))
  add(mana ? 'Mana' : 'Cost', (_, r) => mana ? (r.cost ?? '').replace(/ Mana$/, '') : r.cost ?? '')
  add('Reserves', (_, r) => r.reserve ?? '')
  add('Cooldown', (_, r) => r.cooldown ? `${r.cooldown} s` : '')
  add('Damage', (_, r) => r.damage != null ? `${r.damage}%` : '')
  add('Speed', (_, r) => r.speed != null ? `${r.speed}%` : '')
  // Each line by its wording with the numbers taken out; "Deals 9 to 13" reads
  // "9–13" ("1 to 1" reads 1). A line whose wording moves with its number is
  // one line: "a Frenzy Charge" is 1 of "# Frenzy Charges", "36% reduced" is
  // -36 of "#% increased", "every second" is every 1 second, "1 Volcano" and
  // "2 Volcanoes" are one count. An "a" counts as 1 only where another level
  // has a number in its place (Disengage); Arctic Armour's steady "a Stage"
  // stays a word.
  const shapes = new Map<string, { label: string, most: number }>()
  for (const [, r] of levels) {
    for (const t of r.lines ?? []) {
      const k = shapeKey(t)
      const n = (signed(t).match(NUM) ?? []).length
      const most = Math.max(n, shapes.get(k)?.most ?? 0)
      shapes.set(k, { label: (n < most ? counted(signed(t)) : signed(t)).replace(NUM, '#'), most })
    }
  }
  const lineCols = [...shapes].map(([key, { label: s, most }]) => {
    // The number's unit from its wording: 1.5 m, 8 s, -35%.
    const unit = statUnit(s)
    return {
      shape: s,
      cell: (_: number, r: Poe2GemLevel) => {
        const raw = r.lines?.find(x => shapeKey(x) === key)
        if (!raw) return ''
        const own = signed(raw)
        const t = (own.match(NUM) ?? []).length < most ? counted(own) : own
        const n = t.match(NUM) ?? []
        if (!n.length) return ''
        if (/# to #/.test(s) && n.length === 2) return n[0] === n[1] ? n[0] : `${n[0]}–${n[1]}`
        return [`${n[0]}${unit}`, ...n.slice(1)].join(' / ')
      }
    }
  }).filter(c => varies(c.cell))
    // Lines with the same numbers at every level share a column: Fireball's
    // bolt, explosion and firebolts all deal 9–13 at level 1.
    .reduce<Array<{ shape: string, cell: LevelCell }>>((acc, c) => {
      const key = (f: LevelCell) => levels.map(([l, r]) => f(l, r)).join('|')
      const same = acc.find(a => key(a.cell) === key(c.cell))
      if (same) same.shape += ` · ${c.shape}`
      else acc.push({ ...c })
      return acc
    }, [])
  // "Vines: Deals # to # Physical Damage": the part ("Vines") on a small line
  // over the wording, so the header wraps less (Delivered page).
  lineCols.forEach(c => {
    const first = c.shape.split(' · ')[0]
    const part = first.match(/^([^:]{1,30}): (.+)$/)
    cols.push({ head: part ? part[2] : first, ...(part ? { pre: part[1] } : {}), title: c.shape, cell: c.cell })
  })
  if (!cols.length) return []
  const text = cols.map(c => levels.map(([l, r]) => c.cell(l, r)))
  // A column steps when it holds still for at least half the levels up to 20:
  // lit where it changes, the levels named in its header.
  const natural = levels.filter(([l]) => l <= NATURAL).length
  const steps = text.map(vals => {
    const pairs = Math.max(1, natural - 1)
    const changes = vals.slice(1, natural).filter((v, i) => v !== vals[i]).length
    return changes > 0 && changes * 2 <= pairs
  })
  const head: LookupTableHead[] = ['Level', ...cols.map((c, k) => {
    if (!steps[k] && !c.title) return c.head
    const at = levels.filter(([l], i) => i && l <= NATURAL && text[k][i] !== text[k][i - 1]).map(([l]) => l)
    const sub = steps[k] && at.length ? `steps at ${at.slice(0, 6).join(' ')}${at.length > 6 ? ' …' : ''}` : undefined
    return { text: c.head, ...(c.pre ? { pre: c.pre } : {}), ...(c.title ? { title: c.title } : {}), ...(sub ? { sub } : {}) }
  })]
  const rows = levels.map(([l], i) => ({
    level: l,
    cells: [String(l), ...cols.map((_, k) => {
      const t = text[k][i]
      const lit = steps[k] && i > 0 && t !== text[k][i - 1]
      return { text: t || '–', ...(t && lit ? { hi: true } : {}) }
    })]
  }))
  // Past 20 (corruption, +levels) behind a fold, when the gem reaches 20.
  const fold = rows.findIndex(r => r.level > NATURAL)
  const folded = fold > 0 ? { fold, foldLabel: `Levels ${NATURAL + 1} to ${levels[levels.length - 1][0]}` } : {}
  return [{ label: 'By level', table: { head, rows, numeric: true, ...folded } }]
}

// The unit a gem line's number takes in the level table, from its wording
// (numbers as "#"): "Curse radius is # metres" gives 1.5 m, "#% to Chaos
// Resistance" -35%, "duration is # seconds" 8 s.
function statUnit (shape: string): '%' | ' m' | ' s' | '' {
  const first = shape.match(/#(%| metres?\b| seconds?\b| second\b)?/)
  const u = first?.[1] ?? ''
  if (u === '%') return '%'
  if (/^ metre/.test(u)) return ' m'
  if (/^ second/.test(u)) return ' s'
  return ''
}

// "36% reduced" -> "-36% increased".
function signed (t: string): string {
  return t.replace(/\bevery second\b/g, 'every 1 seconds').replace(/(\d+(?:\.\d+)?)% reduced/g, '-$1% increased')
    .replace(/(\d+(?:\.\d+)?)% less/g, '-$1% more')
}
// "Grants a Frenzy Charge" -> "Grants 1 Frenzy Charge".
const counted = (t: string) => t.replace(/\b(a|an) (?=[A-Z])/g, '1 ')
// The wording with numbers, articles and plural endings taken out.
const shapeKey = (t: string) => counted(signed(t)).replace(NUM, '#').replace(/oes\b/g, 'o').replace(/(\w)s\b/g, '$1')

export interface Poe2Deps {
  // poe.ninja's price in chaos, or null.
  price: (name: string, namespace: string) => number | null
  divine: number | null
  // Trade site search page for a query, or null without a league.
  tradeUrl: (query: { name?: string, type?: string }) => string | null
  // 'loaded': poe.ninja's prices are in, so no price means none; 'loading':
  // still coming; 'none': poe.ninja has none for this league (or failed).
  prices: 'loaded' | 'loading' | 'none'
  // The price check can price it by name (item-price-check.ts canPriceCheck).
  canPrice: (name: string, namespace: string) => boolean
  // The prefixes and suffixes a base rolls (assets/data/poe2/mod-tiers.ts),
  // once that's loaded.
  baseMods?: (base: Poe2Item) => Poe2Mod[]
  // The item level a gear base starts dropping at (data/poe2/base-drops.json),
  // once that's loaded.
  dropLevel?: (base: string) => number | undefined
  // A gear base's implicit lines, from the same file.
  implicits?: (base: string) => readonly string[] | undefined
  // A gem's numbers by level
  // (data/poe2/gem-levels.json), once that's loaded.
  gemLevels?: (gem: string) => Poe2GemLevels | undefined
  // poe2wiki's text (assets/data/poe2/wiki.ts), once it's loaded.
  wiki?: {
    unique: (name: string) => Poe2UniqueInfo | undefined
    gem: (name: string) => Poe2Gem | undefined
    stackable: (name: string) => Poe2Stackable | undefined
  }
}

function priceRow (entry: Poe2Entry, deps: Poe2Deps): LookupRow {
  const chaos = deps.price(entry.name, entry.item.namespace)
  if (chaos != null) return { label: 'poe.ninja', chaos, bulk: entry.kind !== 'unique' && entry.kind !== 'base' }
  const why = deps.prices === 'loaded' ? 'Not listed' : deps.prices === 'loading' ? 'Prices still loading' : 'No prices for this league'
  return { label: 'poe.ninja', value: why, dim: true }
}

export function kindLine (entry: Poe2Entry, index: Poe2Index): string {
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

// One row per set of defences the base's copies have, never one copy's
// Armour beside another's Energy Shield (defences.ts).
function defenceRows (entry: Poe2Entry | undefined): LookupRow[] {
  const copies = entry?.armours ?? [entry?.item.armour]
  return defenceLines(copies, { ar: 'Armour', ev: 'Evasion', es: 'Energy Shield' })
}

function itemRow (name: string, namespace: string, deps: Poe2Deps): LookupRow {
  return { label: name, item: { name }, chaos: deps.price(name, namespace) }
}

const cardId = (entry: Poe2Entry) => `poe2:${entry.item.namespace}:${entry.name}`

export function poe2Card (entry: Poe2Entry, index: Poe2Index, deps: Poe2Deps): LookupCard {
  const sections: LookupSection[] = []
  const facts: LookupRow[] = [priceRow(entry, deps)]
  const kind = kindLine(entry, index)
  const wiki = deps.wiki
  const unique = entry.kind === 'unique' ? wiki?.unique(entry.name) : undefined
  const gem = entry.kind === 'gem' ? wiki?.gem(entry.name) : undefined
  // A trap is a base with a stackable's row: the skill it grants.
  const stack = entry.kind !== 'unique' && entry.kind !== 'gem' ? wiki?.stackable(entry.name) : undefined
  // A gem's level, tags and tier are in its own tooltip below.
  if (unique?.level) facts.push({ label: 'Requires level', value: String(unique.level) })
  if (entry.kind === 'unique') {
    facts.push(...defenceRows(index.byName.get(entry.bases[0])).map(r => ({ ...r, label: `Base ${r.label.toLowerCase()}` })))
  } else if (entry.kind === 'base') {
    facts.push(...defenceRows(entry))
    const drop = deps.dropLevel?.(entry.name)
    if (drop != null) facts.push({ label: 'Drops from item level', value: String(drop) })
  } else if (entry.kind === 'waystone' && entry.item.map?.tier != null) {
    facts.push({ label: 'Tier', value: String(entry.item.map.tier) })
  }
  sections.push({ rows: facts })
  // Its base, as an item row with the base's tooltip.
  if (entry.bases.length) sections.push({ label: entry.bases.length > 1 ? 'Bases' : 'Base', rows: entry.bases.map(b => ({ label: b, item: { name: b } })) })
  const implicits = entry.kind === 'base' ? deps.implicits?.(entry.name) : undefined
  if (implicits?.length) sections.push({ label: 'Implicit', text: [...implicits] })
  if (unique) sections.push(...uniqueSections(unique))
  // A gem: its own tooltip from its lowest level (the wheel moves it), as the game draws it (tags, cost,
  // description, lines, quality, the uncut gem), then its numbers by level.
  const levels = entry.kind === 'gem' ? deps.gemLevels?.(entry.name) : undefined
  const range = gem ? poe2GemRange(gem, levels) : null
  if (gem) sections.push({ tip: poe2GemTip(entry.name, gem, { levels }), ...(range ? { tipAt: (l: number) => poe2GemTip(entry.name, gem, { levels, variant: String(l) }) } : {}) })
  else if (levels?.static?.length) sections.push({ text: levels.static })
  if (levels) sections.push(...gemLevelSections(levels, range?.min))
  // In the tooltip's order (poe2StackableTip): its lines (a trap's skill), a
  // rune's slot lines, then the description.
  if (stack?.stats?.length) sections.push({ text: stack.stats.map(withVaries) })
  // A rune's slot lines: the game's, from item-text.json, as its tooltip shows
  // them. The item list's (entry.mods) are the trade site's older numbers, so
  // only when the game's tables have none.
  const gameSlots = !!stack?.augment?.stats.length
  if (gameSlots) sections.push({ text: stack.augment!.stats })
  if (stack?.augment?.bonded?.length) sections.push({ label: 'Bonded', text: stack.augment.bonded })
  if (stack?.augment?.limit) sections.push({ text: [limitText(stack.augment.limit)] })
  // An essence's gear groups, a line each, as its tooltip has them.
  if (stack?.text) sections.push({ text: poe2SlotLines(withVaries(stack.text), 'text').map(l => l.map(p => p.text).join('')) })
  // No description, only how it's used (a signet, a key): that, unless it's
  // a rune's "Place into an empty Augment Socket" (its slots say more).
  else if (stack?.help && stack.class !== 'SoulCore') sections.push({ text: [stack.help] })
  if (entry.mods.length && !gameSlots) {
    // One section per slot group, its mod lines under it.
    const bySlot = new Map<string, string[]>()
    for (const m of entry.mods) bySlot.set(m.slots, [...bySlot.get(m.slots) ?? [], m.line])
    for (const [slots, lines] of bySlot) sections.push({ label: slots, text: lines })
  }
  if (entry.kind === 'base' && deps.baseMods) sections.push(...modTierSections(deps.baseMods(entry.item)))
  const uniques = entry.kind === 'base' ? index.uniquesOn.get(entry.name) ?? [] : []
  if (uniques.length) {
    const rows = uniques.map(u => itemRow(u, 'UNIQUE', deps))
      .sort((a, b) => (b.chaos ?? -1) - (a.chaos ?? -1) || a.label.localeCompare(b.label))
    sections.push({ label: 'Uniques on this base', rows })
  }
  // An item row's buttons and keys (ItemActions): Enter price checks it here.
  // Else Enter opens the trade site, as on PoE 1's item rows.
  const trade = deps.tradeUrl(tradeQuery(entry))
  const actions: LookupAction[] = deps.canPrice(entry.name, entry.item.namespace)
    ? [{ label: 'Price check', checkItem: { name: entry.name, namespace: entry.item.namespace } }]
    : [{ label: 'Trade site', url: trade ?? '' }]
  const item = {
    name: entry.name,
    namespace: entry.item.namespace,
    trade,
    wiki: poe2WikiUrl(entry.name),
    db: poe2dbUrl(entry.name),
    dbName: 'poe2db'
  }
  const chaos = facts[0].chaos
  return {
    id: cardId(entry),
    group: POE2_GROUPS[entry.kind],
    name: entry.name,
    sub: chaos != null ? `${kind} · ${formatChaos(chaos, deps.divine)}` : kind,
    icon: entry.item.icon && isImageIcon(entry.item.icon) ? entry.item.icon : iconFor(entry.kind),
    tip: { name: entry.name },
    sections,
    actions,
    item
  }
}

// What a base can roll: each mod once (a family can hold several, such as Fire
// and Cold damage: one row each, by wording), at its best tier, the commonest first
// (spawn weight), with how many tiers it has and the item level the best needs.
export function modTierSections (mods: readonly Poe2Mod[]): LookupSection[] {
  const out: LookupSection[] = []
  for (const gen of ['prefix', 'suffix'] as const) {
    const best = new Map<string, { top: Poe2Mod, weight: number, all: Poe2Mod[] }>()
    for (const m of mods) {
      if (m.gen !== gen) continue
      const key = `${m.family}|${affixKey(m.text)}`
      const b = best.get(key)
      if (!b) best.set(key, { top: m, weight: m.weight, all: [m] })
      else {
        b.weight += m.weight
        b.all.push(m)
        if (m.tier < b.top.tier) b.top = m
      }
    }
    const rows = [...best.values()]
      .sort((a, b) => b.weight - a.weight || a.top.text.localeCompare(b.top.text))
      .map(({ top, all }) => ({ cells: [top.text.replace(/\n/g, ' / '), String(top.tiers), String(top.level)], ladder: modLadder(all) }))
    if (rows.length) out.push({ label: gen === 'prefix' ? 'Prefixes' : 'Suffixes', table: { head: ['Best tier', 'Tiers', 'Item level'], rows } })
  }
  return out
}

// Every tier of one affix, best first, for its row's dropdown: the values
// ("125–149", a hybrid's "39–42 / 33–39"), the item level and the spawn weight.
// A tier rolled both plainly and from a desecrated mod shows once.
export function modLadder (all: readonly Poe2Mod[]): LadderRow[] {
  const byTier = new Map<number, Poe2Mod>()
  for (const m of [...all].sort((a, b) => Number(!!a.desecrated) - Number(!!b.desecrated))) {
    if (!byTier.has(m.tier)) byTier.set(m.tier, m)
  }
  return [...byTier.values()].sort((a, b) => a.tier - b.tier).map(m => ({
    tier: m.tier,
    min: 0,
    max: 0,
    level: m.level,
    text: m.text.split('\n').map(rangesOf).join(' / '),
    ...(m.weight && !m.guessed ? { weight: m.weight } : {})
  }))
}
// "+(125-149) to maximum Mana" -> "125–149"; "(18.1-23) Life ..." -> "18.1–23";
// "Adds (3-5) to (8-10)" -> "3–5 to 8–10"; a line with no range keeps its number.
// "Adds (1-2) to 3" -> "1–2 to 3": each range and fixed number, in order.
function rangesOf (line: string): string {
  const parts = [...line.matchAll(/\((-?[\d.]+)-(-?[\d.]+)\)|-?\d+(?:\.\d+)?/g)].map(r => r[1] != null ? `${r[1]}–${r[2]}` : r[0])
  // "an additional Projectile": the 1 of the ladder's "# additional Projectiles".
  return parts.join(' to ') || (/\ban? [A-Za-z]/.test(line) ? '1' : line)
}
// One mod's wording, whatever its tier: "an additional Projectile" and
// "# additional Projectiles" are one ladder.
const affixKey = (text: string) => template(text).replace(/\b(an?) (?=[A-Za-z])/g, '# ').replace(/(\w)s\b/g, '$1')

// A unique's mods, flavour, where it drops and its other versions.
function uniqueSections (u: Poe2UniqueInfo): LookupSection[] {
  const out: LookupSection[] = []
  const implicit = shownLines(u.implicit)
  const explicit = shownLines(u.explicit)
  if (implicit.length) out.push({ label: 'Implicit', text: implicit.map(withVaries) })
  if (explicit.length) out.push({ label: 'Mods', text: explicit })
  if (u.flavour?.length) out.push({ text: [u.flavour.join(' ')] })
  for (const v of u.variants ?? []) {
    out.push({ label: `On ${v.base}`, text: [...shownLines(v.implicit), ...shownLines(v.explicit)] })
  }
  if (u.removed) out.push({ label: 'Where it drops', text: ['Not in the game now.'] })
  else if (u.noDrop) out.push({ label: 'Where it drops', text: [u.drop || "Doesn't drop."] })
  else if (u.restricted && u.drop) out.push({ label: 'Where it drops', text: [u.drop] })
  return out
}

// Every mod line of a unique, for its mod search.
export function uniqueLines (u: Poe2UniqueInfo): string[] {
  return [...shownLines(u.implicit).map(withVaries), ...shownLines(u.explicit), ...(u.variants ?? []).flatMap(v => [...shownLines(v.implicit), ...shownLines(v.explicit)])]
}

const ICONS: Partial<Record<Poe2Kind, string>> = { gem: 'gem', waystone: 'map', omen: 'eye', rune: 'circle-dot' }
const iconFor = (kind: Poe2Kind) => `fas fa-${ICONS[kind] ?? 'cube'}`

// ---- the search ----

// Most rows a group lists: keep typing for the rest.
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
    const shown = new Set(cards.map(c => c.id))
    // The closest gems: where to get them, as PoE 1's "Where to get gems".
    const gemCards = hits.filter(h => h.entry.kind === 'gem' && h.rank < 2).slice(0, 3)
      .map(h => gemSource(h.entry.name, deps.wiki?.gem(h.entry.name), n => deps.price(n, 'ITEM')))
      .filter((c): c is LookupCard => c != null)
    cards.push(...gemCards)
    if (q.length < 3) return cards
    const ws = words(q)
    const has = (line: string) => ws.every(w => line.toLowerCase().includes(w))
    const wiki = deps.wiki
    // Uniques with a mod line that has every word typed ("item rarity"), as
    // PoE 1's "Uniques with this mod"; then runes and soul cores ("spirit").
    return [
      ...cards,
      ...modHits(index, deps, shown, MOD_GROUP, e => {
        const u = e.kind === 'unique' ? wiki?.unique(e.name) : undefined
        return u && uniqueLines(u).find(has)
      }),
      ...modHits(index, deps, shown, POE2_MOD_GROUP, e => {
        const m = e.mods.find(m => has(m.line))
        return m && `${m.line} · ${m.slots}`
      })
    ]
  }
}

// PoE 2 gems are engraved from uncut gems: skills from Uncut Skill Gems,
// persistent buffs from Uncut Spirit Gems, supports from Uncut Support Gems.
// A gem's tier is the lowest uncut gem level that can make it: skills run odd
// tiers 1-13, Spirit gems 4, 8 and 14 (Uncut Spirit Gems start at level 4),
// supports 1-5. A gem with no tier (lineage supports, skills an item grants)
// can't be engraved: no card.
export function gemSource (name: string, gem: Poe2Gem | undefined, price?: (name: string) => number | null): LookupCard | null {
  if (!gem?.tier) return null
  const kind = uncutKindFor(gem.class, gem.tier)
  const uncut = UNCUT[kind].name
  // The uncut gem of its tier, and a pricier level's only when it's cheaper
  // (poe.ninja's prices can run that way).
  const lowest = uncutName(kind, gem.tier)
  const cheapest = price ? cheapestUncut(kind, gem.tier, price) : null
  const uncutRows: LookupRow[] = price
    ? [{ label: lowest, item: { name: lowest }, note: 'lowest', chaos: price(lowest), bulk: true }]
    : [{ label: uncut, item: { name: uncut } }]
  if (price && cheapest && cheapest.level !== gem.tier && cheapest.chaos < (price(lowest) ?? Infinity)) {
    uncutRows.push({ label: uncutName(kind, cheapest.level), item: { name: uncutName(kind, cheapest.level) }, note: 'cheapest', chaos: cheapest.chaos, bulk: true })
  }
  const text = `Engrave it with an ${uncut} of level ${gem.tier} or higher.`
  return {
    id: `poe2:gem-source:${name}`,
    group: 'Where to get gems',
    name: `Where to get ${name}`,
    title: name,
    sub: `${uncut}, level ${gem.tier}+`,
    icon: 'fas fa-gem',
    tip: { name },
    sections: [
      { text: [text, gem.class === 'support' ? 'Uncut gems drop anywhere.' : 'Uncut gems drop anywhere, at a level that follows the area level; the gem starts at that level.'] },
      { rows: uncutRows }
    ],
    actions: [{ label: 'poe2wiki', url: poe2WikiUrl(name) }]
  }
}

// Entries with a line that matched (`hit`: it, else nothing), priciest first,
// the line under the name.
function modHits (index: Poe2Index, deps: Poe2Deps, shown: ReadonlySet<string>, group: string, hit: (e: Poe2Entry) => string | undefined): LookupCard[] {
  const out: Array<{ entry: Poe2Entry, line: string, chaos: number | null }> = []
  for (const entry of index.entries) {
    const line = shown.has(cardId(entry)) ? undefined : hit(entry)
    if (line) out.push({ entry, line, chaos: deps.price(entry.name, entry.item.namespace) })
  }
  return out.sort((a, b) => (b.chaos ?? -1) - (a.chaos ?? -1) || a.entry.name.localeCompare(b.entry.name))
    .slice(0, POE2_GROUP_LIMIT)
    .map(({ entry, line }) => ({ ...poe2Card(entry, index, deps), id: `${cardId(entry)}:${group}`, group, sub: line }))
}
