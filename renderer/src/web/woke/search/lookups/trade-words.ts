// A trade search from words in Ctrl+Space (Guy's picks, 17 Dec), PoE 1 and
// PoE 2: "trade ring 70 life 30 fire res", "trade boots 25 ms 40 cold res",
// "trade headhunter". The words before the first number name the item (a
// class, a unique or a base); each number and the words after it are a stat
// with that minimum. "max level 30" keeps to gear a level 30 can wear, "4 links"
// and "100 dps" are the site's own boxes, and in PoE 2 "breach tablet 10 uses"
// asks for uses left. Enter opens the trade site. Plain functions, so they test
// without the palette: the stat data and names come in as functions.
import { parseClass } from './unique-lists'
import { ITEMS_ITERATOR, STAT_BY_REF_V2, isPoe2Data } from '@/assets/data'
import { WEAPON } from '@/parser/meta'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import type { ItemCategory } from '@/parser/meta'
import { buildAddIndex, idsForItem } from '../../price-insight/add-mod-search'
import { tradeUrl } from '../search'
import type { Lookup, LookupContext, LookupField, LookupRow } from './types'

// What players type for a stat, and the stat lines (data refs) it can mean,
// first found wins (PoE 1 and PoE 2 word some differently). `weapon`: the line
// a weapon has instead.
// `pseudo`: the trade site's own total, in place of a mod.
export interface StatWord { words: string[], refs: string[], weapon?: string, label: string, pseudo?: true }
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
  { words: ['spell damage', 'spell dmg'], refs: ['#% increased Spell Damage'], label: 'increased Spell Damage' },
  { words: ['armour', 'armor'], refs: ['+# to Armour'], label: 'Armour' },
  { words: ['evasion', 'eva'], refs: ['+# to Evasion Rating'], label: 'Evasion Rating' },
  { words: ['total res', 'total ele res', 'total elemental resistance'], refs: ['+#% total Elemental Resistance'], label: 'total Elemental Resistance', pseudo: true },
  { words: ['total life'], refs: ['+# total maximum Life'], label: 'total maximum Life', pseudo: true }
]
// The trade site's own number boxes, by group and key (PoE 1-shaped).
interface PropWord { words: string[], label: string, site: string, key: string, poe1?: true }
const PROP_WORDS: PropWord[] = [
  { words: ['dps'], label: 'DPS', site: 'weapon_filters', key: 'dps' },
  { words: ['pdps', 'phys dps', 'physical dps'], label: 'Physical DPS', site: 'weapon_filters', key: 'pdps' },
  { words: ['edps', 'ele dps', 'elemental dps'], label: 'Elemental DPS', site: 'weapon_filters', key: 'edps' },
  { words: ['link', 'links', 'l', 'linked'], label: 'Links', site: 'socket_filters', key: 'links', poe1: true }
]

// ---- "max level 30" and "10 uses", anywhere in a search ----
// "item level 82" is another thing, and a bare "lvl 84" is most likely that too:
// past 70 it takes a word ("max level 84") to be the level to wear it.
const MAX_LEVEL = /(?:^|(?<!\b(?:item|gem|area|map|monster)) )((?:(?:max(?:imum)?|up to|under|for) )?(?:req(?:uired)? )?)(?:level|lvl|lv) ?(\d{1,3})(?= |,|$)/i
const BARE_LEVEL_MAX = 70
const USES = /(^| )(?:(\d{1,2})\+? ?uses?(?: (?:left|remaining))?|uses?(?: left| remaining)? ?(\d{1,2})\+?)(?= |,|$)/i
export interface Taken { rest: string, value: number | null }
const tidy = (s: string) => s.replace(/\s+/g, ' ').replace(/ ,/g, ',').replace(/,+(?=,|$)/g, '').trim()
export function takeMaxLevel (text: string): Taken {
  const m = MAX_LEVEL.exec(text)
  return m && Number(m[2]) >= 1 && Number(m[2]) <= (m[1] ? 100 : BARE_LEVEL_MAX) ? { rest: tidy(text.replace(MAX_LEVEL, ' ')), value: Number(m[2]) } : { rest: text, value: null }
}
export function takeUses (text: string): Taken {
  const m = USES.exec(text)
  return m ? { rest: tidy(text.replace(USES, ' ')), value: Number(m[2] ?? m[3]) } : { rest: text, value: null }
}
export const maxLevelField = (query: string): LookupField => {
  const { rest, value } = takeMaxLevel(query)
  return { label: 'Max level', value, max: 100, search: v => v == null ? rest : `${rest} max level ${v}` }
}
export const usesField = (query: string): LookupField => {
  const { rest, value } = takeUses(query)
  return { label: 'Uses left', value, max: 20, search: v => v == null ? rest : `${rest} ${v} uses` }
}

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
export interface TradeItem { name?: string, type?: string, category?: string, nonunique?: true, classes: ItemCategory[], label: string }
/** `ids`: the stat's trade ids, any of which will do. */
export interface TradeStat { ids: string[], min: number, label: string }
export interface TradeProp { site: string, key: string, min: number, label: string }
export interface TradeWords {
  item: TradeItem | null
  stats: TradeStat[]
  props: TradeProp[]
  /** The highest level requirement. */
  maxLevel: number | null
  /** A PoE 2 tablet's uses left, at least. */
  uses: number | null
  unknown: string[]
}

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')
const TRADE = /^(?:trade|wtb|buy) (.+)$/
// PoE 2's tablets need no "trade" in front: "breach tablet", "breach precursor tablet 10 uses".
const TABLET = /\btablets?\b/
const TABLET_CLASS = 'TowerAugment'
const isTablet = (item: TradeItem | null) => !!item && (item.classes as string[]).includes(TABLET_CLASS)
const USES_ID = 'pseudo.pseudo_number_of_uses_remaining'

/** A stat's explicit trade ids on an item; none when the game hasn't got it. */
export type StatIds = (stat: StatWord, item: TradeItem | null) => string[]
export interface NamedItem { name: string, unique: boolean, category?: string }

export function classItems (cls: { label: string, classes: string[] }): TradeItem[] {
  const classes = cls.classes as ItemCategory[]
  const hand = HANDS[cls.label]
  if (hand) return (['One', 'Two'] as const).map((n, i) => ({ category: `weapon.${n.toLowerCase()}${hand}`, classes: [classes[i]], label: `${n}-handed ${cls.label.toLowerCase()}` }))
  return CATEGORY[cls.label] ? [{ category: CATEGORY[cls.label], classes, label: cls.label }] : []
}

/** The searches the words mean: one, or one per hand ("mace"). `named`: an
 *  item's name in the data's case, whether it's a unique and its class, or null. */
export function readTradeWords (text: string, statIds: StatIds, named: (text: string) => NamedItem | null): TradeWords[] {
  // "1,000" is one number.
  const level = takeMaxLevel(norm(text).replace(/(\d),(?=\d{3}(?!\d))/g, '$1'))
  const used = isPoe2Data() && TABLET.test(level.rest) ? takeUses(level.rest) : { rest: level.rest, value: null }
  const q = used.rest
  const first = q.search(/(^| )\+?\d/)
  const head = (first < 0 ? q : q.slice(0, first)).trim().replace(/,$/, '')
  const tail = first < 0 ? '' : norm(q.slice(first).replace(/(?<!\d),|,(?!\d)/g, ' '))
  let items: TradeItem[] = []
  if (head) {
    const { cls } = parseClass(head)
    if (cls) items = classItems(cls)
    const tablet = isPoe2Data() && TABLET.test(head)
    if (tablet && /^(?:any )?(?:precursor )?tablets?$/.test(head)) items = [{ category: 'map.tablet', classes: [TABLET_CLASS as ItemCategory], label: 'Any tablet' }]
    const n = items.length ? null : named(tablet ? head.replace(/\bprecursor /, '').replace(/tablets$/, 'tablet') : head)
    if (n) items = [{ ...n.unique ? { name: n.name } : { type: n.name }, classes: n.category ? [n.category as ItemCategory] : [], label: n.name }]
  }
  const read = items.length ? items.map(i => readStats(i, tail, [], statIds)) : [readStats(null, tail, head ? [head] : [], statIds)]
  return read.map(w => ({ ...w, maxLevel: level.value, uses: isTablet(w.item) ? used.value : null }))
}

function readStats (item: TradeItem | null, tail: string, unknown: string[], statIds: StatIds): TradeWords {
  const stats: TradeStat[] = []
  const props: TradeProp[] = []
  for (const m of tail.matchAll(/\+?(\d+(?:\.\d+)?)%? ?([^\d+]+)/g)) {
    const words = m[2].trim().replace(/^(to |of |increased |inc )/, '').replace(/ and$/, '')
    const prop = PROP_WORDS.find(p => p.words.includes(words) && !(p.poe1 && isPoe2Data()))
    if (prop) { props.push({ site: prop.site, key: prop.key, min: Number(m[1]), label: prop.label }); continue }
    const known = STAT_WORDS.find(s => s.words.includes(words))
    const ids = known ? statIds(known, item) : []
    if (!known || !ids.length) { unknown.push(`${m[1]} ${words}`); continue }
    stats.push({ ids, min: Number(m[1]), label: known.label })
  }
  return { item, stats, props, maxLevel: null, uses: null, unknown }
}

function filtersOf (w: TradeWords): Record<string, unknown> {
  const groups: Record<string, { filters: Record<string, unknown> }> = {}
  const put = (group: string, key: string, value: unknown) => { (groups[group] ??= { filters: {} }).filters[key] = value }
  if (w.item?.category) put('type_filters', 'category', { option: w.item.category })
  if (w.item?.nonunique) put('type_filters', 'rarity', { option: 'nonunique' })
  for (const p of w.props) put(p.site, p.key, { min: p.min })
  if (w.maxLevel != null) put('req_filters', 'lvl', { max: w.maxLevel })
  return Object.keys(groups).length ? { filters: groups } : {}
}

/** The trade query (PoE 1-shaped) for what was read. */
export function tradeQueryOf (w: TradeWords): Record<string, unknown> {
  return {
    ...w.item?.name ? { name: w.item.name } : {},
    ...w.item?.type ? { type: w.item.type } : {},
    ...filtersOf(w),
    stats: [
      {
        type: 'and',
        filters: [
          ...w.stats.filter(s => s.ids.length === 1).map(s => ({ id: s.ids[0], value: { min: s.min } })),
          ...w.uses != null ? [{ id: USES_ID, value: { min: w.uses } }] : []
        ]
      },
      // Any of a stat's versions, as the price check asks it.
      ...w.stats.filter(s => s.ids.length > 1).map(s => ({ type: 'count', value: { min: 1 }, filters: s.ids.map(id => ({ id, value: { min: s.min } })) }))
    ]
  }
}

export function tradeWordsLookup (statIds: StatIds, named: (text: string) => NamedItem | null, urlOf: (query: Record<string, unknown>, ctx: LookupContext) => string | null): Lookup {
  return (query, ctx) => {
    const q = norm(query)
    const m = TRADE.exec(q)
    const bare = !m && isPoe2Data() && TABLET.test(q)
    const said = m?.[1] ?? (bare ? q : '')
    if (said.length < 3) return []
    return readTradeWords(said, statIds, named).filter(w => bare ? isTablet(w.item) && !w.unknown.length : w.item || w.stats.length || w.props.length).map((w, n) => {
      const url = urlOf(tradeQueryOf(w), ctx)
      const rows: LookupRow[] = [...w.props, ...w.stats].map(s => ({ label: s.label, value: `${s.min} or more` }))
      const what = w.item?.label ?? 'Any item'
      return {
        // Not its numbers: the card stays picked while its boxes change them.
        id: `trade-words:${takeUses(takeMaxLevel(said).rest).rest}${n ? `:${n}` : ''}`,
        group: 'Trade',
        name: `Search trade: ${what}`,
        sub: [
          ...isTablet(w.item) ? [w.uses != null ? `${w.uses}+ uses left` : 'any uses left'] : [rows.length ? `${rows.length} stat filter${rows.length > 1 ? 's' : ''}` : 'no stat filters'],
          ...w.maxLevel != null ? [`up to level ${w.maxLevel}`] : []
        ].join(' · '),
        icon: 'fas fa-scale-balanced',
        ...w.item?.name || w.item?.type ? { tip: { name: (w.item.name ?? w.item.type)! } } : {},
        sections: [
          { fields: [isTablet(w.item) ? usesField(query.trim()) : maxLevelField(query.trim())] },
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
onSharedDataChange(forgetNames)
/** A stat's trade ids as "Add a mod" picks them: the item class's own version
 *  (a helmet's local Energy Shield, a ring's global one). With no class to go
 *  by, every version. */
export function statTradeIds (stat: StatWord, item: TradeItem | null): string[] {
  // PoE 2's data words them without the "+".
  const find = (ref: string) => STAT_BY_REF_V2(ref) ?? STAT_BY_REF_V2(ref.replace(/^\+/, ''))
  if (stat.pseudo) {
    const g = find(stat.refs[0])
    return (!g ? [] : 'stats' in g ? g.stats : [g]).flatMap(s => s.trade.ids.pseudo ?? []).slice(0, 1)
  }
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
