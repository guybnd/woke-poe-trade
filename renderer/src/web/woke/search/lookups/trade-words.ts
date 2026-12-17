// A trade search from words in Ctrl+Space (Guy's picks, 17 Dec), PoE 1 and
// PoE 2: "trade ring 70 life 30 fire res", "trade boots 25 ms 40 cold res",
// "trade headhunter". The words before the first number name the item (a
// class, a unique or a base); each number and the words after it are a stat
// with that minimum. Enter opens the trade site. Plain functions, so they test
// without the palette: the stat data and names come in as functions.
import { parseClass } from './unique-lists'
import { ITEMS_ITERATOR, STAT_BY_REF_V2 } from '@/assets/data'
import { tradeUrl } from '../search'
import type { Lookup, LookupContext, LookupRow } from './types'

// What players type for a stat, and the stat lines (data refs) it can mean,
// first found wins (PoE 1 and PoE 2 word some differently).
export const STAT_WORDS: Array<{ words: string[], refs: string[], label: string }> = [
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
  { words: ['crit', 'crit chance'], refs: ['#% increased Critical Hit Chance', '#% increased Global Critical Strike Chance', '#% increased Critical Strike Chance'], label: 'Critical Chance' },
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

export interface TradeStat { id: string, min: number, label: string }
export interface TradeWords {
  item: { name?: string, type?: string, category?: string, label: string } | null
  stats: TradeStat[]
  unknown: string[]
}

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')
const TRADE = /^(?:trade|wtb|buy) (.+)$/

/** `statId`: a stat line's explicit trade id, or undefined. `named`: an
 *  item's name in the data's case and whether it's a unique, or null. */
export function readTradeWords (text: string, statId: (ref: string) => string | undefined, named: (text: string) => { name: string, unique: boolean } | null): TradeWords {
  const q = norm(text)
  const first = q.search(/(^| )\+?\d/)
  const head = (first < 0 ? q : q.slice(0, first)).trim()
  const tail = first < 0 ? '' : q.slice(first)
  let item: TradeWords['item'] = null
  if (head) {
    const { cls } = parseClass(head)
    if (cls && CATEGORY[cls.label]) item = { category: CATEGORY[cls.label], label: cls.label }
    else {
      const n = named(head)
      if (n) item = n.unique ? { name: n.name, label: n.name } : { type: n.name, label: n.name }
    }
  }
  const stats: TradeStat[] = []
  const unknown: string[] = head && !item ? [head] : []
  for (const m of tail.matchAll(/\+?(\d+(?:\.\d+)?)%? ?([^\d+]+)/g)) {
    const words = m[2].trim().replace(/^(to |of |increased |inc )/, '').replace(/ (and|,)$/, '')
    const known = STAT_WORDS.find(s => s.words.includes(words))
    // PoE 2's data words them without the "+".
    const id = known?.refs.flatMap(r => [r, r.replace(/^\+/, '')]).map(statId).find(Boolean)
    if (!known || !id) { unknown.push(`${m[1]} ${words}`); continue }
    stats.push({ id, min: Number(m[1]), label: known.label })
  }
  return { item, stats, unknown }
}

/** The trade query (PoE 1-shaped) for what was read. */
export function tradeQueryOf (w: TradeWords): Record<string, unknown> {
  return {
    ...w.item?.name ? { name: w.item.name } : {},
    ...w.item?.type ? { type: w.item.type } : {},
    ...w.item?.category ? { filters: { type_filters: { filters: { category: { option: w.item.category } } } } } : {},
    stats: [{ type: 'and', filters: w.stats.map(s => ({ id: s.id, value: { min: s.min } })) }]
  }
}

export function tradeWordsLookup (statId: (ref: string) => string | undefined, named: (text: string) => { name: string, unique: boolean } | null, urlOf: (query: Record<string, unknown>, ctx: LookupContext) => string | null): Lookup {
  return (query, ctx) => {
    const m = TRADE.exec(norm(query))
    if (!m || m[1].length < 3) return []
    const w = readTradeWords(m[1], statId, named)
    if (!w.item && !w.stats.length) return []
    const url = urlOf(tradeQueryOf(w), ctx)
    const rows: LookupRow[] = w.stats.map(s => ({ label: s.label, value: `${s.min} or more` }))
    const what = w.item?.label ?? 'Any item'
    return [{
      id: `trade-words:${m[1]}`,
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
    }]
  }
}

// ---- the app's data ----
let names: Map<string, { name: string, unique: boolean }> | null = null
/** An item by its name, any case: uniques and bases. */
export function namedItem (text: string): { name: string, unique: boolean } | null {
  if (!names?.size) {
    names = new Map()
    for (const i of ITEMS_ITERATOR('"namespace":"')) {
      if (i.namespace !== 'UNIQUE' && !(i.namespace === 'ITEM' && i.craftable)) continue
      const k = i.refName.toLowerCase()
      if (!names.has(k) || i.namespace === 'UNIQUE') names.set(k, { name: i.refName, unique: i.namespace === 'UNIQUE' })
    }
  }
  return names.get(norm(text)) ?? null
}
export function forgetNames () { names = null }
export const statTradeId = (ref: string): string | undefined =>
  (STAT_BY_REF_V2(ref) as { trade?: { ids?: { explicit?: string[] } } } | undefined)?.trade?.ids?.explicit?.[0]
/** The trade site's url for a query, in the league picked; null without one. */
export function appTradeUrl (host: string) {
  return (query: Record<string, unknown>, ctx: LookupContext) => ctx.league ? tradeUrl(ctx.league.name, query as Parameters<typeof tradeUrl>[1], host) : null
}
