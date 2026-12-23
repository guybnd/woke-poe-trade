// Unique lists in Ctrl+Space, PoE 1 and PoE 2 alike (Guy's picks, 17 Dec):
//
//   "unique crossbow", "boots uniques": every unique of that item class, priciest first.
//   "chase uniques", "chase weapons": the league's priciest uniques, by kind.
//   "boots under 1 div", "uniques under 20c": the priced ones at or under that.
//
// Plain functions over the item data and poe.ninja's rows, so they test
// without the palette. PoE 1's provider is poe1/lists.ts, PoE 2's
// poe2/unique-lists.ts.
import { ITEMS_ITERATOR, isPoe2Data } from '@/assets/data'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { currencyNamer, parseCurrencyQuery } from './answers'
import type { Lookup, LookupCard, LookupContext, LookupRow } from './types'
import type { PriceItem } from '../../market/types'

export interface UniqueEntry {
  name: string
  base: string
  // The base's item class, as the data names it ("Crossbow", "Body Armour").
  category: string
  icon?: string
}

// What players type for a class, and the classes it means (both games' names).
export const CLASS_WORDS: Array<{ label: string, words: string[], classes: string[] }> = [
  { label: 'Helmets', words: ['helmet', 'helmets', 'helm', 'helms'], classes: ['Helmet'] },
  { label: 'Body armours', words: ['body armour', 'body armours', 'body armor', 'body', 'chest', 'chests'], classes: ['Body Armour'] },
  { label: 'Boots', words: ['boots', 'boot'], classes: ['Boots'] },
  { label: 'Gloves', words: ['gloves', 'glove'], classes: ['Gloves'] },
  { label: 'Shields', words: ['shield', 'shields'], classes: ['Shield'] },
  { label: 'Bucklers', words: ['buckler', 'bucklers'], classes: ['Buckler'] },
  { label: 'Foci', words: ['focus', 'foci'], classes: ['Focus'] },
  { label: 'Amulets', words: ['amulet', 'amulets', 'ammy', 'amu'], classes: ['Amulet'] },
  { label: 'Rings', words: ['ring', 'rings'], classes: ['Ring'] },
  { label: 'Belts', words: ['belt', 'belts'], classes: ['Belt'] },
  { label: 'Flasks', words: ['flask', 'flasks'], classes: ['Flask'] },
  { label: 'Charms', words: ['charm', 'charms'], classes: ['Charm'] },
  { label: 'Jewels', words: ['jewel', 'jewels'], classes: ['Jewel', 'Abyss Jewel', 'Cluster Jewel'] },
  { label: 'Quivers', words: ['quiver', 'quivers'], classes: ['Quiver'] },
  { label: 'Tinctures', words: ['tincture', 'tinctures'], classes: ['Tincture'] },
  { label: 'Bows', words: ['bow', 'bows'], classes: ['Bow'] },
  { label: 'Crossbows', words: ['crossbow', 'crossbows'], classes: ['Crossbow'] },
  { label: 'Spears', words: ['spear', 'spears'], classes: ['Spear'] },
  { label: 'Flails', words: ['flail', 'flails'], classes: ['Flail'] },
  { label: 'Talismans', words: ['talisman', 'talismans'], classes: ['Talisman'] },
  { label: 'Traps', words: ['trap', 'traps'], classes: ['TrapTool'] },
  { label: 'Claws', words: ['claw', 'claws'], classes: ['Claw'] },
  { label: 'Daggers', words: ['dagger', 'daggers'], classes: ['Dagger', 'Rune Dagger'] },
  { label: 'Wands', words: ['wand', 'wands'], classes: ['Wand'] },
  { label: 'Sceptres', words: ['sceptre', 'sceptres', 'scepter', 'scepters'], classes: ['Sceptre'] },
  { label: 'Staves', words: ['staff', 'staves', 'staffs'], classes: ['Staff', 'Warstaff'] },
  { label: 'Quarterstaves', words: ['quarterstaff', 'quarterstaves', 'warstaff', 'warstaves'], classes: ['Warstaff'] },
  { label: 'Axes', words: ['axe', 'axes'], classes: ['One-Handed Axe', 'Two-Handed Axe'] },
  { label: 'Maces', words: ['mace', 'maces'], classes: ['One-Handed Mace', 'Two-Handed Mace'] },
  { label: 'Swords', words: ['sword', 'swords'], classes: ['One-Handed Sword', 'Two-Handed Sword'] },
  { label: 'Weapons', words: ['weapon', 'weapons'], classes: ['Bow', 'Crossbow', 'Spear', 'Flail', 'Talisman', 'TrapTool', 'Claw', 'Dagger', 'Rune Dagger', 'Wand', 'Sceptre', 'Staff', 'Warstaff', 'One-Handed Axe', 'Two-Handed Axe', 'One-Handed Mace', 'Two-Handed Mace', 'One-Handed Sword', 'Two-Handed Sword'] }
]

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')
const UNIQUE_WORD = /(^| )uniques?( |$)/

// "unique crossbow" -> Crossbows; "crossbows" alone -> Crossbows with unique false.
// PoE 2's quarterstaves (Warstaff) aren't staves: their own class, with their own word.
export function parseClass (text: string, poe2 = isPoe2Data()): { cls: typeof CLASS_WORDS[number] | null, unique: boolean, bare: boolean } {
  let q = norm(text)
  const unique = UNIQUE_WORD.test(q)
  q = q.replace(/(^| )uniques?(?= |$)/g, ' ').trim().replace(/ (for|of)$|^(for|of) /g, ' ').trim()
  if (!q) return { cls: null, unique, bare: unique }
  const cls = CLASS_WORDS.find(c => c.words.includes(q)) ?? null
  return { cls: poe2 && cls?.label === 'Staves' ? { ...cls, classes: ['Staff'] } : cls, unique, bare: false }
}

// Every unique once by name, on its plain base (not the Runeforged copy).
export function readUniques (items: Iterable<{ name: string, refName: string, namespace: string, icon?: string, unique?: { base: string }, craftable?: { category: string } }>): UniqueEntry[] {
  const all = [...items]
  const cat = new Map<string, string>()
  // PoE 2's data says "Two Hand Axe" where PoE 1's says "Two-Handed Axe".
  for (const i of all) if (i.namespace === 'ITEM' && i.craftable) cat.set(i.refName, i.craftable.category.replace(/^(One|Two) Hand /, '$1-Handed '))
  const out = new Map<string, UniqueEntry>()
  for (const i of all) {
    // INCOMPLETE: the data's placeholder for a unique not in the game yet.
    if (i.namespace !== 'UNIQUE' || !i.unique || i.refName === 'INCOMPLETE') continue
    const category = cat.get(i.unique.base)
    if (!category) continue
    const had = out.get(i.refName)
    if (had && !/^(Runeforged|Runemastered) /.test(had.base)) continue
    out.set(i.refName, { name: i.refName, base: i.unique.base, category, icon: i.icon && /^https?:/.test(i.icon) ? i.icon : had?.icon })
  }
  return [...out.values()]
}

let read: UniqueEntry[] | null = null
export function loadUniques (): UniqueEntry[] {
  if (read?.length) return read
  read = readUniques(ITEMS_ITERATOR('"namespace":"'))
  return read
}
onSharedDataChange(() => { read = null })

// Most rows one card lists.
export const LIST_LIMIT = 30
const GROUP = 'Uniques'

const priced = (ctx: LookupContext, name: string) => ctx.price(name)
function rowOf (u: UniqueEntry, ctx: LookupContext): LookupRow {
  return { label: u.name, item: { name: u.name }, chaos: priced(ctx, u.name), note: u.base }
}
function byPrice (ctx: LookupContext) {
  return (a: UniqueEntry, b: UniqueEntry) => (priced(ctx, b.name) ?? -1) - (priced(ctx, a.name) ?? -1) || a.name.localeCompare(b.name)
}
const iconOf = (list: readonly UniqueEntry[]) => list.find(u => u.icon)?.icon ?? 'fas fa-gem'

function listCard (id: string, name: string, sub: string, list: UniqueEntry[], ctx: LookupContext, extra: string[] = []): LookupCard {
  const shown = list.slice(0, LIST_LIMIT)
  return {
    id,
    group: GROUP,
    name,
    sub,
    icon: iconOf(shown),
    sections: [
      { rows: shown.map(u => rowOf(u, ctx)) },
      ...list.length > LIST_LIMIT ? [{ text: [`And ${list.length - LIST_LIMIT} more.`] }] : [],
      ...extra.length ? [{ text: extra }] : []
    ],
    actions: []
  }
}

// ---- chase ----
const CHASE = /^(?:chase|top|priciest|most expensive|best)(?: (uniques?|weapons?|armou?rs?|jewell?ery|accessor(?:y|ies)|jewels?|flasks?|charms?))?$/
const CHASE_KINDS: Array<{ key: string, label: string, types: string[] }> = [
  { key: 'uniques', label: 'All', types: [] },
  { key: 'weapons', label: 'Weapons', types: ['UniqueWeapon'] },
  { key: 'armour', label: 'Armour', types: ['UniqueArmour'] },
  { key: 'jewellery', label: 'Jewellery', types: ['UniqueAccessory'] },
  { key: 'jewels', label: 'Jewels', types: ['UniqueJewel'] },
  { key: 'flasks', label: 'Flasks', types: ['UniqueFlask', 'UniqueCharm'] }
]
export const CHASE_LIMIT = 15

function chaseKind (word: string | undefined) {
  if (!word || /^uniques?$/.test(word)) return CHASE_KINDS[0]
  if (/^weapon/.test(word)) return CHASE_KINDS[1]
  if (/^armou?r/.test(word)) return CHASE_KINDS[2]
  if (/^(jewell?ery|accessor)/.test(word)) return CHASE_KINDS[3]
  if (/^jewel/.test(word)) return CHASE_KINDS[4]
  return CHASE_KINDS[5]
}

function chaseCard (word: string | undefined, ctx: LookupContext): LookupCard | null {
  const kind = chaseKind(word)
  const best = new Map<string, PriceItem>()
  for (const i of ctx.items) {
    if (!i.type.startsWith('Unique') || i.held || !(i.chaos > 0)) continue
    if (kind.types.length && !kind.types.includes(i.type)) continue
    // Foulborn and other copies share the name; the plain row is the price.
    const had = best.get(i.name)
    if (!had || (i.variant === '' && had.variant !== '') || (i.variant === had.variant && i.chaos < had.chaos)) best.set(i.name, i)
  }
  const top = [...best.values()].sort((a, b) => b.chaos - a.chaos).slice(0, CHASE_LIMIT)
  if (!top.length) return null
  return {
    id: `uniques:chase:${kind.key}`,
    group: GROUP,
    name: kind.key === 'uniques' ? 'Chase uniques' : `Chase ${kind.label.toLowerCase()}`,
    sub: `top ${top.length} · this league`,
    icon: 'fas fa-crown',
    title: kind.key === 'uniques' ? 'Priciest uniques' : `Priciest unique ${kind.label.toLowerCase()}`,
    sections: [
      {
        rows: top.map(i => ({ label: i.name, item: { name: i.name }, chaos: i.chaos })),
        sort: { options: CHASE_KINDS.map(k => ({ label: k.label, search: `chase ${k.key}`, active: k === kind })) }
      }
    ],
    actions: []
  }
}

// ---- under a price ----
const UNDER = /^(.+?) (?:under|below|less than|for less than|for under|<|<=|max|up to) ?(.+)$/

function capOf (text: string, ctx: LookupContext): { chaos: number, label: string } | null {
  const names = [...new Set(ctx.items.filter(i => i.type === 'Currency').map(i => i.name))]
  const q = parseCurrencyQuery(text, currencyNamer(names))
  if (!q || q.to) return null
  const each = q.from === 'Chaos Orb' ? 1 : ctx.price(q.from)
  if (!each) return null
  return { chaos: q.amount * each, label: text.trim() }
}

// ---- by level ----
// "uniques lvl 30", "boots level 20", "lvl 30 uniques", "leveling uniques" (up to 30), "leveling wand".
const LEVEL = /^(?:(.+?) )?(?:lvl|level|lv) ?(\d{1,3})(?: (.+))?$/
const LEVELING = /^level(?:l)?ing(?: (.+))?$/
export const LEVELING_CAP = 30
/** Whether a search asks for uniques by level, so their levels are needed. */
export const asksLevel = (query: string) => LEVELING.test(norm(query)) || LEVEL.test(norm(query))

function levelCard (clsText: string, cap: number, list: readonly UniqueEntry[], levelOf: (u: UniqueEntry) => number | undefined, ctx: LookupContext): LookupCard[] {
  const { cls, bare } = parseClass(clsText)
  if (!cls && !bare && clsText.trim()) return []
  const hits = list.map(u => ({ u, lv: levelOf(u) }))
    .filter((x): x is { u: UniqueEntry, lv: number } => x.lv != null && x.lv <= cap && (!cls || cls.classes.includes(x.u.category)))
    .sort((a, b) => a.lv - b.lv || (priced(ctx, a.u.name) ?? Infinity) - (priced(ctx, b.u.name) ?? Infinity) || a.u.name.localeCompare(b.u.name))
  if (!hits.length) return []
  const what = cls ? `Unique ${cls.label.toLowerCase()}` : 'Uniques'
  const shown = hits.slice(0, LIST_LIMIT)
  return [{
    id: `uniques:level:${cls?.label ?? 'all'}:${cap}`,
    group: GROUP,
    name: `${what} up to level ${cap}`,
    sub: `${hits.length} · lowest level first`,
    icon: iconOf(shown.map(h => h.u)),
    sections: [
      { rows: shown.map(({ u, lv }) => ({ ...rowOf(u, ctx), note: `${u.base} · lv ${lv}` })) },
      ...hits.length > LIST_LIMIT ? [{ text: [`And ${hits.length - LIST_LIMIT} more: add a slot ("boots lvl ${cap}").`] }] : []
    ],
    actions: []
  }]
}

export function uniqueListLookup (list: readonly UniqueEntry[], levelOf: (u: UniqueEntry) => number | undefined = () => undefined): Lookup {
  return (query, ctx) => {
    const q = norm(query)
    if (q.length < 4) return []
    const leveling = LEVELING.exec(q)
    if (leveling) return levelCard(leveling[1] ?? '', LEVELING_CAP, list, levelOf, ctx)
    const level = LEVEL.exec(q)
    if (level && (level[1] || level[3]) && !(level[1] && level[3])) {
      const cap = Number(level[2])
      if (cap >= 1 && cap <= 100) return levelCard(level[1] ?? level[3], cap, list, levelOf, ctx)
    }
    const chase = CHASE.exec(q)
    if (chase) {
      const card = chaseCard(chase[1], ctx)
      return card ? [card] : []
    }
    const under = UNDER.exec(q)
    if (under) {
      const { cls, bare } = parseClass(under[1])
      if (!cls && !bare) return []
      const cap = capOf(under[2], ctx)
      if (!cap) return []
      const hits = list.filter(u => (!cls || cls.classes.includes(u.category)) && (priced(ctx, u.name) ?? Infinity) <= cap.chaos).sort(byPrice(ctx))
      if (!hits.length) return []
      const what = cls ? `Unique ${cls.label.toLowerCase()}` : 'Uniques'
      return [listCard(`uniques:under:${cls?.label ?? 'all'}:${cap.chaos}`, `${what} under ${cap.label}`, `${hits.length} · priciest first`, hits, ctx)]
    }
    const { cls, unique } = parseClass(q)
    if (!cls || !unique) return []
    const hits = list.filter(u => cls.classes.includes(u.category)).sort(byPrice(ctx))
    if (!hits.length) return []
    return [listCard(`uniques:class:${cls.label}`, `Unique ${cls.label.toLowerCase()}`, `${hits.length} · priciest first`, hits, ctx,
      [`Add a price for the ones you can afford: "${cls.words[0]} under 1 div".`])]
  }
}
