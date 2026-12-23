// Matching and grouping for the search boxes: the palette, the launcher and the
// Market all rank and group prices the same way.
import { itemKey, isCorrupted } from '../market/types'
import type { PriceItem, CorruptedFilter } from '../market/types'
import type { ItemTipRef } from '../ui/tooltip/item-tip'
import { dataUniqueName } from '../shared/item-identity'
import { tradeSearchUrl } from '../shared/trade-url'
import { isPoe2Data } from '@/assets/data'
import { forActiveGame } from '@/web/price-check/trade/poe2-trade'
import type { TradeRequest } from '@/web/price-check/trade/pathofexile-trade'

export const MIN_QUERY = 2
// More than this and the list is too long to read: keep typing.
export const PRICE_GROUP_LIMIT = 30

// "Kaom's Heart" should match "kaoms heart" too. Names repeat on every
// keystroke, across thousands of rows, so each is worked out once.
// Latin letters lose their accents, so "morrigan" finds Black Mórrigan. Other
// scripts (Cyrillic, Hangul) are left whole.
export function foldAccents (text: string): string {
  return text.replace(/[\u00C0-\u024F]/g, c => c.normalize('NFD').replace(/[\u0300-\u036F]/g, ''))
}

const normalized = new Map<string, string>()
function normalize (text: string): string {
  let n = normalized.get(text)
  if (n == null) {
    n = foldAccents(text.toLowerCase()).replace(/['’]/g, '').trim().replace(/\s+/g, ' ')
    if (normalized.size > 100_000) normalized.clear()
    normalized.set(text, n)
  }
  return n
}

// 0 name starts with it, 1 every word starts a word, 2 found inside a word,
// -1 no match. So "mage" lists Mageblood well before Minion Damage Support.
export function matchRank (name: string, query: string): number {
  const n = normalize(name)
  const q = normalize(query)
  if (!q) return -1
  if (n.startsWith(q)) return 0
  const parts = q.split(' ')
  if (!parts.every(p => n.includes(p))) return -1
  const words = n.split(/[^\p{L}\p{N}]+/u)
  return parts.every(p => words.some(w => w.startsWith(p))) ? 1 : 2
}

// One item's name and all its prices (links, flasks, gem level and quality).
export interface PriceGroup {
  type: string
  name: string
  variants: PriceItem[] // most expensive first
  high: number
  low: number
}

// A price row's name in its table. poe.ninja puts a unique's base in some
// variants ("4 Flasks, Heavy Belt", "Fire, Onyx Amulet, 6L"): when every row
// has the same one it says nothing, and it cut the part that differs.
// `bases`: the bases the unique comes on.
export function variantLabels (group: PriceGroup, bases: readonly string[]): Map<PriceItem, string> {
  const parts = group.variants.map(v => v.variant.split(', '))
  const base = parts.length > 1 && /^Unique/.test(group.type)
    ? bases.find(b => parts.every(p => p.length > 1 && p.includes(b)))
    : undefined
  return new Map(group.variants.map((v, i) => [v, (base ? parts[i].filter(p => p !== base).join(', ') : v.variant) || group.name]))
}

// The item tooltip for a whole result: one price is that price, several a range.
export function groupTip (group: PriceGroup): ItemTipRef {
  if (group.variants.length === 1) return group.variants[0]
  return { name: group.name, type: group.type, prices: { low: group.low, high: group.high, count: group.variants.length } }
}

export function groupKey (group: { type: string, name: string }): string {
  return `${group.type}\u0000${group.name}`
}

export function searchPrices (
  items: readonly PriceItem[],
  query: string,
  opts: { limit?: number, corrupted?: CorruptedFilter } = {}
): PriceGroup[] {
  if (normalize(query).length < MIN_QUERY) return []
  return groupPrices(items, item => matchRank(item.name, query), opts)
}

// The uniques on some bases, by name: "Shagreen Boots" brings Three-step
// Assault and its Foulborn one. Unique rows only, priciest first.
export function uniquePrices (
  items: readonly PriceItem[],
  names: ReadonlySet<string>,
  opts: { limit?: number, corrupted?: CorruptedFilter } = {}
): PriceGroup[] {
  if (!names.size) return []
  return groupPrices(items, item => /^Unique/.test(item.type) && names.has(baseUniqueName(item.name)) ? 0 : -1, opts)
}

// Uniques by their exact name, Foulborn ones apart from the plain: a mod
// search's hits. Priciest first.
export function namedUniquePrices (
  items: readonly PriceItem[],
  names: ReadonlySet<string>,
  opts: { limit?: number, corrupted?: CorruptedFilter } = {}
): PriceGroup[] {
  if (!names.size) return []
  return groupPrices(items, item => /^Unique/.test(item.type) && names.has(item.name) ? 0 : -1, opts)
}

// Each base's uniques and each unique's bases: shared/uniques-on-base.
export { uniqueBaseIndex } from '../shared/uniques-on-base'
export type { UniqueBaseIndex } from '../shared/uniques-on-base'

// One group per type and name, ranked (-1 leaves an item out), then priciest first.
function groupPrices (
  items: readonly PriceItem[],
  rankOf: (item: PriceItem) => number,
  opts: { limit?: number, corrupted?: CorruptedFilter }
): PriceGroup[] {
  const corrupted = opts.corrupted ?? 'any'
  const groups = new Map<string, PriceGroup & { rank: number }>()
  // poe.ninja sends Currency and Fragment in two feeds, so a snapshot can hold
  // the same row twice.
  const seen = new Set<string>()
  for (const item of items) {
    if (!passesCorrupted(item, corrupted)) continue
    const rank = rankOf(item)
    if (rank < 0) continue
    const k = itemKey(item)
    if (seen.has(k)) continue
    seen.add(k)
    const gk = groupKey(item)
    const group = groups.get(gk)
    if (group) {
      group.variants.push(item)
      group.high = Math.max(group.high, item.chaos)
      group.low = Math.min(group.low, item.chaos)
    } else {
      groups.set(gk, { type: item.type, name: item.name, variants: [item], high: item.chaos, low: item.chaos, rank })
    }
  }
  const out = [...groups.values()].sort((a, b) => a.rank - b.rank || b.high - a.high || a.name.localeCompare(b.name))
  for (const group of out) group.variants.sort((a, b) => b.chaos - a.chaos)
  return out.slice(0, opts.limit ?? PRICE_GROUP_LIMIT)
}

export function passesCorrupted (item: { type: string, variant: string }, filter: CorruptedFilter): boolean {
  if (filter === 'any') return true
  return isCorrupted(item) === (filter === 'only')
}

// Anything else with a name: tools, settings pages, items with no price.
// The one of several names (a tool's name and its old ones) that best matches
// the query, for searchNamed. The first name when none matches.
export function bestName (names: readonly string[], query: string): string {
  let best = names[0]
  let rank = -1
  for (const n of names) {
    const r = matchRank(n, query)
    if (r >= 0 && (rank < 0 || r < rank)) { best = n; rank = r }
  }
  return best
}

export function searchNamed<T> (list: readonly T[], query: string, name: (entry: T) => string, limit = 8): T[] {
  if (normalize(query).length < MIN_QUERY) return []
  return list
    .map(entry => ({ entry, rank: matchRank(name(entry), query) }))
    .filter(r => r.rank >= 0)
    .sort((a, b) => a.rank - b.rank)
    .slice(0, limit)
    .map(r => r.entry)
}

// Change since an older price, as a fraction. null when there is no older price.
export function changeSince (now: number, then: number | null | undefined): number | null {
  return then ? now / then - 1 : null
}

// poe.ninja category -> PoE item colour
export function rarityClass (type: string): string {
  if (/^Unique/.test(type)) return 'w-rarity-unique'
  if (/Gem/.test(type)) return 'w-rarity-gem'
  if (type === 'DivinationCard') return 'w-rarity-divination'
  return 'w-rarity-currency'
}

// poe.ninja's category names: "UniqueArmour" reads as "Unique Armour".
export function typeLabel (type: string): string {
  return type.replace(/([a-z])([A-Z])/g, '$1 $2')
}

// Foulborn items share their unique's page and base.
export const baseUniqueName = dataUniqueName

// Which listings a trade link shows, the same as the price check: Instant
// buyout while its setting is on (the default), else any seller who's online.
// Items sold only through the Currency Exchange (divination cards) have no
// Instant buyout listings, so they show any online seller, as in the price check.
export type TradeStatus = 'online' | 'securable' | 'available' | 'any'
export function tradeStatusFor (merchantOnly: boolean | undefined, info?: { exchangeable?: true, tradeTag?: string }): 'securable' | 'available' {
  if (merchantOnly === false) return 'available'
  return info?.exchangeable && !info.tradeTag ? 'available' : 'securable'
}

// In PoE 2 the page is PoE 2's trade site (/trade2/search/poe2/<league>), with
// PoE 1's filter groups moved to where PoE 2's site has them. Pass a PoE
// 1-shaped query only: a PoE 2-shaped one loses groups in the move.
export function tradeUrl (league: string, item: { name?: string | { option: string, discriminator: string }, type?: string | { option: string, discriminator: string }, filters?: object, status?: { option: TradeStatus } }, host = 'www.pathofexile.com', poe2 = isPoe2Data()): string {
  const query = forActiveGame({
    query: { status: { option: 'online' }, ...item },
    sort: { price: 'asc' }
  } as unknown as TradeRequest, poe2)
  return tradeSearchUrl(league, query, { host, poe2 })
}

// The group with exactly the name typed (the zone "The Ledge", PoE 2's map
// "Hive") goes ahead of groups that only have the words inside others ("The
// Hive of Knowledge", "Heatshiver"). A name the words start, with or without
// their spaces ("prism weave"), or a row found by a mod keeps its place.
function exactFirst<E> (query: string, sections: Array<ResultSection<E>>): Array<ResultSection<E>> {
  const namesIn = (s: ResultSection<E>) => s.entries.map(e => (e as { name?: unknown }).name)
  const inside = (n: unknown) => typeof n === 'string' && matchRank(n, query) === 2 && !letters(n).startsWith(letters(query))
  const at = sections.findIndex(s => namesIn(s).some(n => typeof n === 'string' && normalize(n) === normalize(query)))
  let to = at
  while (to > 0 && namesIn(sections[to - 1]).every(inside)) to--
  if (to === at) return sections
  const out = [...sections]
  out.splice(to, 0, ...out.splice(at, 1))
  return out
}

// The palette's result groups in order. A tool whose name starts with the
// query (4 letters or more) leads, ahead of prices (Guy's pick B): "watcher"
// opens the Watcher's Eye finder, "market" Market, not The Marketplace zone.
// An item named exactly what was typed ("stacked deck") keeps its price first,
// and "reg" stays Regal Orb. Otherwise prices and items lead and Tools come
// after the lookup cards.
export interface ResultSection<E> { label: string, entries: E[], capped?: boolean }
export function arrangeSections<E> (query: string, parts: {
  answer: Array<ResultSection<E>>
  items: Array<ResultSection<E>>
  cards: Array<ResultSection<E>>
  tools: Array<E & { name: string }>
  rest: Array<ResultSection<E>>
  web: Array<ResultSection<E>>
}): Array<ResultSection<E>> {
  const tools: ResultSection<E> = { label: 'Tools', entries: parts.tools }
  const q = normalize(query)
  const exactItem = parts.items.some(s => s.entries.some(e => {
    const name = (e as { name?: unknown }).name
    return typeof name === 'string' && normalize(name) === q
  }))
  const lead = q.length >= 4 && !exactItem && parts.tools.some(t => matchRank(t.name, query) === 0)
  return [
    ...parts.answer,
    ...(lead ? [tools] : []),
    ...exactFirst(query, [...parts.items, ...parts.cards]),
    ...(lead ? [] : [tools]),
    ...parts.rest,
    ...parts.web
  ].filter(s => s.entries.length)
}

// ---- a typo's closest name ----
// When a search finds nothing (only the web rows), the name one or two
// letters away (Guy's pick, Ctrl+Space polish 19 Dec): "three step asault"
// finds Three-step Assault, "kaltenhat" Kaltenhalt. Letters only, so a
// hyphen or a space counts for nothing. Up to 1 letter off for short
// queries, 2 from 10 letters. A name the query is the start of, with a
// typo, counts too ("mageblod fl" isn't, "kaltenhal" is). Ties: the shorter
// name, then the first in the list.
const lettersOf = new Map<string, string>()
function letters (text: string): string {
  let l = lettersOf.get(text)
  if (l == null) {
    l = normalize(text).replace(/[^\p{L}\p{N}]+/gu, '')
    if (lettersOf.size > 100_000) lettersOf.clear()
    lettersOf.set(text, l)
  }
  return l
}
// Edit distance with swaps of two neighbours, or `max + 1` once it's over.
function editDistance (a: string, b: string, max: number): number {
  if (Math.abs(a.length - b.length) > max) return max + 1
  let prev2: number[] = []
  let prev = Array.from({ length: b.length + 1 }, (_, j) => j)
  for (let i = 1; i <= a.length; i++) {
    const cur = [i]
    let low = i
    for (let j = 1; j <= b.length; j++) {
      const cost = a[i - 1] === b[j - 1] ? 0 : 1
      let v = Math.min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + cost)
      if (i > 1 && j > 1 && a[i - 1] === b[j - 2] && a[i - 2] === b[j - 1]) v = Math.min(v, prev2[j - 2] + 1)
      cur.push(v)
      if (v < low) low = v
    }
    if (low > max) return max + 1
    prev2 = prev
    prev = cur
  }
  return prev[b.length]
}
export function closestName (names: Iterable<string>, query: string): string | null {
  const q = letters(query)
  if (q.length < 4) return null
  const max = q.length >= 10 ? 2 : 1
  let best: { name: string, d: number, len: number } | null = null
  const seen = new Set<string>()
  for (const name of names) {
    if (seen.has(name)) continue
    seen.add(name)
    const n = letters(name)
    if (!n || n.length + max < q.length) continue
    const whole = editDistance(q, n, max)
    // The start of a longer name: only past 6 letters, so "mira" isn't
    // "Mirage"; a start a letter or two longer or shorter, for a letter
    // missed or doubled.
    let start = max + 1
    if (n.length > q.length && q.length >= 6) {
      for (let k = Math.max(1, q.length - max); k <= Math.min(n.length - 1, q.length + max); k++) start = Math.min(start, editDistance(q, n.slice(0, k), max) + 0.5)
    }
    // Same letters ("frost breath", "threestep assault"): the words split
    // otherwise, which the word search can't find, so the best guess.
    const d = Math.min(whole, start)
    // A start counts half a letter more, so a whole name wins a tie.
    if (d > max + 0.5) continue
    if (!best || d < best.d || (d === best.d && n.length < best.len)) best = { name, d, len: n.length }
  }
  return best?.name ?? null
}
