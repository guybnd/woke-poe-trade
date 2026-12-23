// A trade search from words in Ctrl+Space (Guy's picks, 17 Dec), PoE 1 and
// PoE 2: "trade ring 70 life 30 fire res", "trade boots 25 ms 40 cold res",
// "trade headhunter". The words before the first number name the item (a
// class, a unique or a base); each number and the words after it are a stat
// with that minimum. Enter opens the trade site. Plain functions, so they test
// without the palette: the stat data and names come in as functions.
import { parseClass } from './unique-lists'
import { ITEMS_ITERATOR, STAT_BY_REF_V2 } from '@/assets/data'
import { WEAPON } from '@/parser/meta'
import type { ItemCategory } from '@/parser/meta'
import { buildAddIndex, idsForItem } from '../../price-insight/add-mod-search'
import { tradeUrl } from '../search'
import type { Lookup, LookupContext, LookupRow } from './types'

// What players type for a stat, and the stat lines (data refs) it can mean,
// first found wins (PoE 1 and PoE 2 word some differently). `weapon`: the line
// a weapon has instead.
export interface StatWord { words: string[], refs: string[], weapon?: string, label: string }
export const STAT_WORDS: StatWord[] = [
  { words: ['life', 'hp', 'max life'], refs: ['+# to maximum Life'], label: 'maximum Life' },
  { words: ['mana', 'max mana'], refs: ['+# to maximum Mana'], label: 'maximum Mana' },
  { words: ['es', 'energy shield'], refs: ['+# to maximum Energy Shield'], label: 'maximum Energy Shield' },
  { words: ['fire res', 'fire resistance', 'fire'], refs: ['+#% to Fire Resistance'], label: 'Fire Resistance' },
  { words: ['cold res', 'cold resistance', 'cold'], refs: ['+#% to Cold Resistance'], label: 'Cold Resistance' },
  { words: ['lightning res', 'light res', 'lightning resistance', 'lightning', 'light'], refs: ['+#% to Lightning Resistance'], label: 'Lightning Resistance' },
  { words: ['chaos res', 'chaos resistance', 'chaos'], refs: ['+#% to Chaos Resistance'], label: 'Chaos Resistance' },
  { words: ['all res', 'ele res', 'all ele res', 'all elemental resistances'], refs: ['+#% to all Elemental Resistances'], label: 'all Elemental Resistances' },
  { words: ['ms', 'movement speed', 'move speed', 'movespeed'], refs: ['#% increased Movement Speed'], label: 'Movement Speed' },
  { words: ['str', 'strength'], refs: ['+# to Strength'], label: 'Strength' },
  { words: ['dex', 'dexterity'], refs: ['+# to Dexterity'], label: 'Dexterity' },
  { words: ['int', 'intelligence'], refs: ['+# to Intelligence'], label: 'Intelligence' },
  { words: ['all attributes', 'attributes', 'attr'], refs: ['+# to all Attributes'], label: 'all Attributes' },
  { words: ['spirit'], refs: ['+# to Spirit'], label: 'Spirit' },
  { words: ['attack speed', 'as'], refs: ['#% increased Attack Speed'], label: 'Attack Speed' },
  { words: ['cast speed', 'cs'], refs: ['#% increased Cast Speed'], label: 'Cast Speed' },
  { words: ['crit', 'crit chance'], refs: ['#% increased Critical Hit Chance', '#% increased Global Critical Strike Chance'], weapon: '#% increased Critical Strike Chance', label: 'Critical Chance' },
  { words: ['rarity', 'item rarity', 'iir'], refs: ['#% increased Rarity of Items found'], label: 'Rarity of Items found' },
  { words: ['phys', 'physical damage', 'inc phys'], refs: ['#% increased Physical Damage'], label: 'increased Physical Damage' },
  { words: ['armour', 'armor'], refs: ['+# to Armour'], label: 'Armour' },
  { words: ['evasion', 'eva'], refs: ['+# to Evasion Rating'], label: 'Evasion Rating' }
]

// Our class labels to the trade site's categories (PoE 1-shaped; tradeUrl
// renames them for PoE 2).
const CATEGORY: Record<string, string> = {
  'Helmets': 'armour.helmet',
  'Body armours': 'armour.chest',
  'Boots': 'armour.boots',
  'Gloves': 'armour.gloves',
  'Shields': 'armour.shield',
  'Bucklers': 'armour.buckler',
  'Foci': 'armour.focus',
  'Quivers': 'armour.quiver',
  'Amulets': 'accessory.amulet',
  'Rings': 'accessory.ring',
  'Belts': 'accessory.belt',
  'Flasks': 'flask',
  'Charms': 'azmeri.charm',
  'Jewels': 'jewel',
  'Tinctures': 'tincture',
  'Bows': 'weapon.bow',
  'Crossbows': 'weapon.crossbow',
  'Spears': 'weapon.spear',
  'Flails': 'weapon.flail',
  'Talismans': 'weapon.talisman',
  'Traps': 'weapon.trap',
  'Claws': 'weapon.claw',
  'Daggers': 'weapon.dagger',
  'Wands': 'weapon.wand',
  'Sceptres': 'weapon.sceptre',
  'Staves': 'weapon.staff',
  'Quarterstaves': 'weapon.warstaff',
  'Weapons': 'weapon'
}
// The trade site has these by hand only: one search each.
const HANDS: Record<string, string> = { Axes: 'axe', Maces: 'mace', Swords: 'sword' }

/** `classes`: the item classes it can be, for the stats' own versions. */
export interface TradeItem { name?: string, type?: string, category?: string, classes: ItemCategory[], label: string }
/** `ids`: the stat's trade ids, any of which will do. */
export interface TradeStat { ids: string[], min: number, label: string }
export interface TradeWords {
  item: TradeItem | null
  stats: TradeStat[]
  unknown: string[]
}

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')
const TRADE = /^(?:trade|wtb|buy) (.+)$/

/** A stat's explicit trade ids on an item; none when the game hasn't got it. */
export type StatIds = (stat: StatWord, item: TradeItem | null) => string[]
export interface NamedItem { name: string, unique: boolean, category?: string }

function classItems (cls: { label: string, classes: string[] }): TradeItem[] {
  const classes = cls.classes as ItemCategory[]
  const hand = HANDS[cls.label]
  if (hand) return (['One', 'Two'] as const).map((n, i) => ({ category: `weapon.${n.toLowerCase()}${hand}`, classes: [classes[i]], label: `${n}-handed ${cls.label.toLowerCase()}` }))
  return CATEGORY[cls.label] ? [{ category: CATEGORY[cls.label], classes, label: cls.label }] : []
}

/** The searches the words mean: one, or one per hand ("mace"). `named`: an
 *  item's name in the data's case, whether it's a unique and its class, or null. */
export function readTradeWords (text: string, statIds: StatIds, named: (text: string) => NamedItem | null): TradeWords[] {
  // "1,000" is one number.
  const q = norm(text).replace(/(\d),(?=\d{3}(?!\d))/g, '$1')
  const first = q.search(/(^| )\+?\d/)
  const head = (first < 0 ? q : q.slice(0, first)).trim().replace(/,$/, '')
  const tail = first < 0 ? '' : norm(q.slice(first).replace(/(?<!\d),|,(?!\d)/g, ' '))
  let items: TradeItem[] = []
  if (head) {
    const { cls } = parseClass(head)
    if (cls) items = classItems(cls)
    const n = items.length ? null : named(head)
    if (n) items = [{ ...n.unique ? { name: n.name } : { type: n.name }, classes: n.category ? [n.category as ItemCategory] : [], label: n.name }]
  }
  return items.length ? items.map(i => readStats(i, tail, [], statIds)) : [readStats(null, tail, head ? [head] : [], statIds)]
}

function readStats (item: TradeItem | null, tail: string, unknown: string[], statIds: StatIds): TradeWords {
  const stats: TradeStat[] = []
  for (const m of tail.matchAll(/\+?(\d+(?:\.\d+)?)%? ?([^\d+]+)/g)) {
    const words = m[2].trim().replace(/^(to |of |increased |inc )/, '').replace(/ and$/, '')
    const known = STAT_WORDS.find(s => s.words.includes(words))
    const ids = known ? statIds(known, item) : []
    if (!known || !ids.length) { unknown.push(`${m[1]} ${words}`); continue }
    stats.push({ ids, min: Number(m[1]), label: known.label })
  }
  return { item, stats, unknown }
}

/** The trade query (PoE 1-shaped) for what was read. */
export function tradeQueryOf (w: TradeWords): Record<string, unknown> {
  return {
    ...w.item?.name ? { name: w.item.name } : {},
    ...w.item?.type ? { type: w.item.type } : {},
    ...w.item?.category ? { filters: { type_filters: { filters: { category: { option: w.item.category } } } } } : {},
    stats: [
      { type: 'and', filters: w.stats.filter(s => s.ids.length === 1).map(s => ({ id: s.ids[0], value: { min: s.min } })) },
      // Any of a stat's versions, as the price check asks it.
      ...w.stats.filter(s => s.ids.length > 1).map(s => ({ type: 'count', value: { min: 1 }, filters: s.ids.map(id => ({ id, value: { min: s.min } })) }))
    ]
  }
}

export function tradeWordsLookup (statIds: StatIds, named: (text: string) => NamedItem | null, urlOf: (query: Record<string, unknown>, ctx: LookupContext) => string | null): Lookup {
  return (query, ctx) => {
    const m = TRADE.exec(norm(query))
    if (!m || m[1].length < 3) return []
    return readTradeWords(m[1], statIds, named).filter(w => w.item || w.stats.length).map((w, n) => {
      const url = urlOf(tradeQueryOf(w), ctx)
      const rows: LookupRow[] = w.stats.map(s => ({ label: s.label, value: `${s.min} or more` }))
      const what = w.item?.label ?? 'Any item'
      return {
        id: `trade-words:${m[1]}${n ? `:${n}` : ''}`,
        group: 'Trade',
        name: `Search trade: ${what}`,
        sub: w.stats.length ? `${w.stats.length} stat filter${w.stats.length > 1 ? 's' : ''}` : 'no stat filters',
        icon: 'fas fa-scale-balanced',
        ...w.item?.name || w.item?.type ? { tip: { name: (w.item.name ?? w.item.type)! } } : {},
        sections: [
          ...w.item?.name ? [{ rows: [{ label: w.item.name, item: { name: w.item.name } }] }] : [],
          ...rows.length ? [{ label: 'Stats', rows }] : [],
          ...w.unknown.length ? [{ text: [`Not understood, left out: ${w.unknown.join(', ')}.`] }] : [],
          ...url ? [] : [{ text: ['Pick a league in the settings first.'] }]
        ],
        actions: url ? [{ label: 'Open in trade', url }] : []
      }
    })
  }
}

// ---- the app's data ----
let names: Map<string, NamedItem> | null = null
/** An item by its name, any case: uniques and bases. */
export function namedItem (text: string): NamedItem | null {
  if (!names?.size) {
    names = new Map()
    const classes = new Map<string, string>()
    const bases = new Map<NamedItem, string>()
    for (const i of ITEMS_ITERATOR('"namespace":"')) {
      if (i.namespace !== 'UNIQUE' && !(i.namespace === 'ITEM' && i.craftable)) continue
      const k = i.refName.toLowerCase()
      if (i.craftable) classes.set(i.refName, i.craftable.category.replace(/^(One|Two) Hand /, '$1-Handed '))
      if (names.has(k) && i.namespace !== 'UNIQUE') continue
      const n: NamedItem = { name: i.refName, unique: i.namespace === 'UNIQUE' }
      names.set(k, n)
      bases.set(n, i.unique?.base ?? i.refName)
    }
    for (const [n, base] of bases) n.category = classes.get(base)
  }
  return names.get(norm(text)) ?? null
}
export function forgetNames () { names = null }
/** A stat's trade ids as "Add a mod" picks them: the item class's own version
 *  (a helmet's local Energy Shield, a ring's global one). With no class to go
 *  by, every version. */
export function statTradeIds (stat: StatWord, item: TradeItem | null): string[] {
  // PoE 2's data words them without the "+".
  const find = (ref: string) => STAT_BY_REF_V2(ref) ?? STAT_BY_REF_V2(ref.replace(/^\+/, ''))
  const own = stat.weapon ? [stat.weapon] : []
  if (!item?.classes.length) {
    return uniq([...stat.refs, ...own].flatMap(r => {
      const g = find(r)
      return !g ? [] : ('stats' in g ? g.stats : [g]).flatMap(s => s.trade.ids.explicit ?? [])
    }))
  }
  return uniq(item.classes.flatMap(c => {
    const group = (WEAPON.has(c) ? [...own, ...stat.refs] : [...stat.refs, ...own]).map(find).find(Boolean)
    const entry = group && buildAddIndex('stats' in group ? group.stats : [group])[0]
    return entry?.ids.explicit ? idsForItem(entry, 'explicit', group, c) : []
  }))
}
const uniq = (ids: string[]) => [...new Set(ids)]
/** The trade site's url for a query, in the league picked; null without one. */
export function appTradeUrl (host: string) {
  return (query: Record<string, unknown>, ctx: LookupContext) => ctx.league ? tradeUrl(ctx.league.name, query as Parameters<typeof tradeUrl>[1], host) : null
}
