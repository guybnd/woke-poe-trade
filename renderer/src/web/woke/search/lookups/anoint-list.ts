// Amulet anoints across notables, priced: the three oils (PoE 1) or three
// Distilled Emotions (PoE 2) each notable takes, with what they cost together
// at poe.ninja's prices, cheapest first. A notable's own card (tree.ts) shows
// one recipe; this lists them all for "anoint <what it does>".
//
//   "anoint": the cheapest anoints, and every oil's price.
//   "anoint life": the notables that do it, cheapest first.
//   "anoint golden": the anoints that take a Golden Oil (PoE 2: an emotion).
//   "... by name": the same, A to Z (the card's Sort: Cost · Name switch).
import type { Passive } from './tree'
import { modQueryWords, normText, startsWords, wordsOf } from '../mod-words'
import type { Lookup, LookupCard, LookupContext, LookupSection, LookupTableRow } from './types'

export interface AnointRecipe {
  name: string
  stats: string[]
  // Its three oils or emotions, lowest tier first, as the game names them.
  oils: string[]
  anointOnly?: true
}

// Every notable (and keystone: Worship the Blightheart) an amulet can be
// anointed with, once each. Two notables can share a name (PoE 2's "Puppet
// Master chance"): by name and recipe.
export function anointRecipes (passives: readonly Passive[]): AnointRecipe[] {
  const out = new Map<string, AnointRecipe>()
  for (const p of passives) {
    const key = `${p.name}|${p.oils?.join('|')}`
    if ((p.kind !== 'Notable' && p.kind !== 'Keystone') || !p.oils || p.oils.length !== 3 || out.has(key)) continue
    out.set(key, { name: p.name, stats: p.stats, oils: [...p.oils], ...(p.anointOnly ? { anointOnly: true } : {}) })
  }
  return [...out.values()]
}

// The recipe's oils added up, or null when one has no price (a short total
// would read as cheaper than it is).
export function recipeCost (oils: readonly string[], price: (name: string) => number | null): number | null {
  let total = 0
  for (const o of oils) {
    const c = price(o)
    if (c == null) return null
    total += c
  }
  return total
}

interface Priced { r: AnointRecipe, cost: number | null, line?: string }

// Cheapest first; unpriced recipes last, by name.
export function byCost (a: Priced, b: Priced): number {
  return (a.cost ?? Infinity) - (b.cost ?? Infinity) || a.r.name.localeCompare(b.r.name)
}
export function byName (a: Priced, b: Priced): number {
  return a.r.name.localeCompare(b.r.name) || (a.cost ?? Infinity) - (b.cost ?? Infinity)
}

export type AnointSort = 'cost' | 'name'

// The switch under the list: the query without its sort words, then with.
function sortSection (base: string, sort: AnointSort): LookupSection {
  return {
    sort: {
      options: [
        { label: 'Cost', search: base, ...(sort === 'cost' ? { active: true } : {}) },
        { label: 'Name', search: `${base} by name`, ...(sort === 'name' ? { active: true } : {}) }
      ]
    }
  }
}

// What differs between the games.
export interface AnointGame {
  id: string
  group: string
  // Words that ask for anoints; the first word must be one.
  ask: RegExp
  // Words dropped from what's matched ("amulet").
  filler: RegExp
  // Left to another lookup when a word matches (PoE 1's Blight ring anoints).
  elsewhere?: RegExp
  // "Clear Oil" -> "Clear": the hover shows the item.
  short: (name: string) => string
  overviewName: string
  overviewSub: (count: number) => string
  // The list of every oil's price on the overview, and the cost column.
  oilsLabel: string
  hint: string
  noPrices: string
  stash: string
}

// Most rows a card lists.
export const ANOINT_LIMIT = 20

function table (list: readonly Priced[], game: AnointGame) {
  return {
    head: ['Notable', game.oilsLabel, 'Cost'],
    priceAt: 2,
    rows: list.map(({ r, cost, line }): LookupTableRow => ({
      cells: [
        { text: r.name, sub: line ?? r.stats[0] },
        // Each oil's name hovers the item, with its own price.
        { text: '', items: r.oils.map(o => ({ name: o, label: game.short(o) })) }
      ],
      chaos: cost
    }))
  }
}

// Prices the recipes and sorts them. With no total priced at all the list
// is A to Z whatever was asked, and says so.
function priceAndSort (list: Priced[], asked: AnointSort): { list: Priced[], sort: AnointSort, anyPrice: boolean } {
  const anyPrice = list.some(p => p.cost != null)
  const sort = anyPrice ? asked : 'name'
  list.sort(sort === 'name' ? byName : byCost)
  return { list, sort, anyPrice }
}

const orderText = (sort: AnointSort) => sort === 'name' ? 'by name' : 'cheapest first'

function overview (recipes: readonly AnointRecipe[], game: AnointGame, ctx: LookupContext, asked: AnointSort, ask: string): LookupCard {
  const { list: priced, sort, anyPrice } = priceAndSort(recipes.map(r => ({ r, cost: recipeCost(r.oils, ctx.price) })), asked)
  const oils = [...new Set(recipes.flatMap(r => r.oils))]
    .sort((x, y) => (ctx.price(x) ?? Infinity) - (ctx.price(y) ?? Infinity) || x.localeCompare(y))
  return {
    id: game.id,
    group: game.group,
    name: game.overviewName,
    sub: game.overviewSub(recipes.length),
    icon: 'fas fa-droplet',
    sections: [
      { text: [game.hint, ...anyPrice ? [] : [game.noPrices]] },
      { label: sort === 'name' ? 'A to Z' : 'Cheapest', table: table(priced.slice(0, ANOINT_LIMIT), game) },
      sortSection(ask, sort),
      { label: game.oilsLabel, rows: oils.map(o => ({ label: o, item: { name: o }, chaos: ctx.price(o), bulk: true })) }
    ],
    actions: [{ label: `Find ${game.oilsLabel.toLowerCase()} in stash`, stash: game.stash }]
  }
}

function matches (recipes: readonly AnointRecipe[], parts: string[], game: AnointGame, ctx: LookupContext, asked: AnointSort, base: string): LookupCard | null {
  const found: Priced[] = []
  for (const r of recipes) {
    const nameHit = startsWords(wordsOf(normText(r.name)), parts)
    const line = nameHit ? undefined : r.stats.find(s => startsWords(wordsOf(normText(s)), parts))
    if (nameHit || line) found.push({ r, cost: recipeCost(r.oils, ctx.price), line })
  }
  if (!found.length) return null
  const { list: hits, sort } = priceAndSort(found, asked)
  const words = parts.join(' ')
  return {
    id: `${game.id}:${words}`,
    group: game.group,
    name: `Anoints: ${words}`,
    sub: `${hits.length} ${hits.length === 1 ? 'notable' : 'notables'} · ${orderText(sort)}`,
    icon: 'fas fa-droplet',
    sections: [
      { table: table(hits.slice(0, ANOINT_LIMIT), game) },
      ...hits.length > ANOINT_LIMIT ? [{ text: [`And ${hits.length - ANOINT_LIMIT} more: add a word to narrow.`] }] : [],
      sortSection(base, sort)
    ],
    actions: [{ label: `Find ${game.oilsLabel.toLowerCase()} in stash`, stash: game.stash }]
  }
}

// Generic words in oil and emotion names: alone they name no oil.
const OIL_WORDS = new Set(['oil', 'oils', 'liquid', 'distilled', 'emotion', 'emotions'])

// The oils the words name: each word one of the oil's own words ("golden",
// "concentrated isolation"), at least one of them not generic.
export function oilsNamed (oils: Iterable<string>, words: readonly string[]): string[] {
  if (!words.some(w => !OIL_WORDS.has(w))) return []
  const out: string[] = []
  for (const o of oils) {
    const own = o.toLowerCase().split(/\s+/)
    if (words.every(w => own.includes(w))) out.push(o)
  }
  return out
}

// The anoints that take one of these oils, with each oil's price.
function withOil (recipes: readonly AnointRecipe[], named: readonly string[], words: string, game: AnointGame, ctx: LookupContext, asked: AnointSort, base: string): LookupCard | null {
  const want = new Set(named)
  const found = recipes.filter(r => r.oils.some(o => want.has(o))).map(r => ({ r, cost: recipeCost(r.oils, ctx.price) }))
  if (!found.length) return null
  const { list: hits, sort } = priceAndSort(found, asked)
  const what = named.length === 1 ? named[0] : `${named.length} ${game.oilsLabel.toLowerCase()}`
  return {
    id: `${game.id}:oil:${words}`,
    group: game.group,
    name: `Anoints: ${words}`,
    sub: `${hits.length} with ${what} · ${orderText(sort)}`,
    icon: 'fas fa-droplet',
    sections: [
      { label: game.oilsLabel, rows: named.map(o => ({ label: o, item: { name: o }, chaos: ctx.price(o), bulk: true })) },
      { table: table(hits.slice(0, ANOINT_LIMIT), game) },
      ...hits.length > ANOINT_LIMIT ? [{ text: [`And ${hits.length - ANOINT_LIMIT} more: add a word to narrow.`] }] : [],
      sortSection(base, sort)
    ],
    actions: [{ label: `Find ${game.oilsLabel.toLowerCase()} in stash`, stash: game.stash }]
  }
}

export function anointListLookup (recipes: readonly AnointRecipe[] | null, game: AnointGame): Lookup {
  const allOils = recipes ? [...new Set(recipes.flatMap(r => r.oils))] : []
  return (query, ctx) => {
    if (!recipes?.length) return []
    const words = query.trim().toLowerCase().split(/\s+/).filter(Boolean)
    // Only when asked: "life" alone is everyone's.
    if (!words.length || !game.ask.test(words[0]) || words[0].length < 5) return []
    if (game.elsewhere && words.some(w => game.elsewhere!.test(w))) return []
    // "by name" / "by cost" at the end picks the order; a "by" still being
    // typed ("life by", "life by na") isn't part of the search.
    let sort: AnointSort = 'cost'
    if (words.length > 1 && words.at(-1) === 'by') words.pop()
    else if (words.length > 2 && words.at(-2) === 'by' && ['name', 'cost', 'price'].some(k => k.startsWith(words.at(-1)!))) {
      if (words.at(-1) === 'name') sort = 'name'
      words.splice(-2)
    }
    const rest = words.slice(1).filter(w => !game.ask.test(w) && !game.filler.test(w))
    const base = words.join(' ')
    if (!rest.length) return [overview(recipes, game, ctx, sort, base)]
    // An oil's name: the anoints that take it, then any that do those words.
    const named = oilsNamed(allOils, rest)
    if (named.length) {
      const oilCard = withOil(recipes, named, rest.join(' '), game, ctx, sort, base)
      const parts = modQueryWords(rest.join(' '))
      const statCard = parts.length ? matches(recipes, parts, game, ctx, sort, base) : null
      return [oilCard, statCard].filter((c): c is LookupCard => c != null)
    }
    // "es" is how players write it.
    const parts = modQueryWords(rest.map(w => w === 'es' ? 'energy shield' : w).join(' '))
    if (!parts.length) return []
    const card = matches(recipes, parts, game, ctx, sort, base)
    return card ? [card] : []
  }
}

// PoE 1: Cassia's amulet anoints with three oils. Ring anoints (two oils, a
// Blight tower's enchant) are rings.ts's.
export const POE1_ANOINTS: AnointGame = {
  id: 'anoint',
  group: 'Amulet anoints',
  ask: /^(?:anoints?|anointed|anointing|anointments?)$/,
  filler: /^(?:amulets?|oils?|notables?)$/,
  elsewhere: /^(?:rings?|towers?|blight(?:ed)?)$/,
  short: name => name.replace(/ Oil$/, ''),
  overviewName: 'Anoints: cheapest amulet anoints',
  overviewSub: n => `${n} notables · three oils each`,
  oilsLabel: 'Oils',
  hint: 'Add a word for what you want ("anoint life", "anoint crit") to list the notables that do it. Costs are poe.ninja\'s oil prices added up.',
  noPrices: 'poe.ninja has no oil prices for this league yet.',
  stash: 'Oil'
}

// The PoE 1 amulet anoints, from the tree passives with their oils (withOils).
// Worked out once per tree read.
const poe1Cache = new WeakMap<readonly Passive[], Lookup>()
export function poe1AnointLookup (passives: readonly Passive[] | null): Lookup {
  if (!passives) return () => []
  let look = poe1Cache.get(passives)
  if (!look) poe1Cache.set(passives, look = anointListLookup(anointRecipes(passives), POE1_ANOINTS))
  return look
}
