// Amulet anoints across notables, priced: the three oils (PoE 1) or three
// Distilled Emotions (PoE 2) each notable takes, with what they cost together
// at poe.ninja's prices, cheapest first. A notable's own card (tree.ts) shows
// one recipe; this lists them all for "anoint <what it does>".
//
//   "anoint": the cheapest anoints, and every oil's price.
//   "anoint life": the notables that do it, cheapest first.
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

// Every notable an amulet can be anointed with, once each. Two notables can
// share a name (PoE 2's "Puppet Master chance"): by name and recipe.
export function anointRecipes (passives: readonly Passive[]): AnointRecipe[] {
  const out = new Map<string, AnointRecipe>()
  for (const p of passives) {
    const key = `${p.name}|${p.oils?.join('|')}`
    if (p.kind !== 'Notable' || !p.oils || p.oils.length !== 3 || out.has(key)) continue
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

function overview (recipes: readonly AnointRecipe[], game: AnointGame, ctx: LookupContext, sort: AnointSort, ask: string): LookupCard {
  const priced = recipes.map(r => ({ r, cost: recipeCost(r.oils, ctx.price) })).sort(sort === 'name' ? byName : byCost)
  const oils = [...new Set(recipes.flatMap(r => r.oils))]
    .sort((x, y) => (ctx.price(x) ?? Infinity) - (ctx.price(y) ?? Infinity) || x.localeCompare(y))
  const anyPrice = priced.some(p => p.cost != null)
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

function matches (recipes: readonly AnointRecipe[], parts: string[], game: AnointGame, ctx: LookupContext, sort: AnointSort, base: string): LookupCard | null {
  const hits: Priced[] = []
  for (const r of recipes) {
    const nameHit = startsWords(wordsOf(normText(r.name)), parts)
    const line = nameHit ? undefined : r.stats.find(s => startsWords(wordsOf(normText(s)), parts))
    if (nameHit || line) hits.push({ r, cost: recipeCost(r.oils, ctx.price), line })
  }
  if (!hits.length) return null
  hits.sort(sort === 'name' ? byName : byCost)
  const words = parts.join(' ')
  return {
    id: `${game.id}:${words}`,
    group: game.group,
    name: `Anoints: ${words}`,
    sub: `${hits.length} ${hits.length === 1 ? 'notable' : 'notables'} · ${sort === 'name' ? 'by name' : 'cheapest first'}`,
    icon: 'fas fa-droplet',
    sections: [
      { table: table(hits.slice(0, ANOINT_LIMIT), game) },
      ...hits.length > ANOINT_LIMIT ? [{ text: [`And ${hits.length - ANOINT_LIMIT} more: add a word to narrow.`] }] : [],
      sortSection(base, sort)
    ],
    actions: [{ label: `Find ${game.oilsLabel.toLowerCase()} in stash`, stash: game.stash }]
  }
}

export function anointListLookup (recipes: readonly AnointRecipe[] | null, game: AnointGame): Lookup {
  return (query, ctx) => {
    if (!recipes?.length) return []
    const words = query.trim().toLowerCase().split(/\s+/).filter(Boolean)
    // Only when asked: "life" alone is everyone's.
    if (!words.length || !game.ask.test(words[0]) || words[0].length < 5) return []
    if (game.elsewhere && words.some(w => game.elsewhere!.test(w))) return []
    // "by name" / "by cost" at the end picks the order.
    let sort: AnointSort = 'cost'
    const tail = words.slice(-2).join(' ')
    if (/^by (?:name|cost|price)$/.test(tail)) {
      if (tail === 'by name') sort = 'name'
      words.splice(-2)
    }
    const rest = words.slice(1).filter(w => !game.ask.test(w) && !game.filler.test(w))
    const base = words.join(' ')
    if (!rest.length) return [overview(recipes, game, ctx, sort, base)]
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
