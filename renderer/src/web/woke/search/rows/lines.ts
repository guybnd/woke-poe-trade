// The empty box: your Saved lines, then Recent (what you typed, then items
// you looked up), each game's own (widget.ts searchLists).
import { isPoe2Data } from '@/assets/data'
import { cardEntry, priceEntry } from '../entries'
import type { ActionEntry, Entry, Found } from '../entries'
import { PRICES_LOADING, NO_LEAGUE_PRICES } from '../game-snapshot'
import { HELP_QUERY } from '../lookups/examples'
import type { LookupCard } from '../lookups/types'
import type { SearchPrices } from '../prices'
import { searchPrices } from '../search'
import { RECENT_MAX, addQuery, sameLine, searchLists, searchListsRead } from '../widget'
import type { SearchLine, SearchWidget } from '../widget'

// `config`: the palette's window, where they're kept. `cards`: the cards a
// search gives. `again`: puts a search back in the box.
export function searchLines (config: () => SearchWidget, prices: SearchPrices, cards: (q: string) => LookupCard[], again: (q: string) => void) {
  const read = () => searchListsRead(config(), isPoe2Data())
  const write = () => searchLists(config(), isPoe2Data())

  const againEntry = (q: string): ActionEntry => ({
    kind: 'again',
    id: `q:${q}`,
    name: q,
    sub: 'Search again',
    icon: 'fas fa-history',
    about: 'Puts this search back in the box.',
    verb: 'Search',
    action: () => { again(q) }
  })

  // A line as its row: a past search, or an item at today's prices (gone while
  // prices load, or when it has none this league).
  function lineEntry (line: SearchLine, saved: boolean): Entry | null {
    if ('q' in line) return { ...againEntry(line.q), line, saved }
    const byName = (sub?: string) => saved ? { ...againEntry(line.name), id: `s:${line.type}:${line.name}`, ...sub ? { sub } : {}, line, saved } : null
    // woke: a PoE 2 item line is its item card (`type`: the card's namespace).
    if (isPoe2Data()) {
      const card = cards(line.name).find(c => c.item?.name === line.name && c.item.namespace === line.type)
      return card ? { ...cardEntry(card), line, saved } : byName()
    }
    const group = searchPrices(prices.items.value.filter(i => i.type === line.type && i.name === line.name), line.name, { limit: 1 })[0]
    if (group) return { ...priceEntry(group), line, saved }
    // A saved item with no price yet (prices loading, none this league) stays
    // listed, so it can still be searched or removed.
    return byName(prices.snapshot.value ? 'No price right now' : prices.standIns() ? NO_LEAGUE_PRICES : PRICES_LOADING)
  }

  function sections (): Found[] {
    const mine = read()
    const savedList = mine.saved ?? []
    const rows = (lines: SearchLine[], saved: boolean) => lines.map(l => lineEntry(l, saved)).filter((e): e is Entry => e != null)
    const recent = [...(mine.queries ?? []).map(q => ({ q })), ...(mine.recent ?? [])].filter(l => !savedList.some(s => sameLine(s, l)))
    return [
      { label: 'Saved', entries: rows(savedList, true) },
      { label: 'Recent', entries: rows(recent, false) }
    ].filter(s => s.entries.length)
  }

  // An item you opened goes to the top of Recent. Whether the list changed.
  function remember (entry: Entry | null): boolean {
    // woke: a PoE 2 item card counts as an item, by its namespace and name.
    const item = entry?.kind === 'price'
      ? { type: entry.group.type, name: entry.group.name }
      : entry?.kind === 'lookup' && entry.card.item && isPoe2Data() ? { type: entry.card.item.namespace, name: entry.card.item.name } : null
    if (!item) return false
    const mine = read()
    // A saved item stays under Saved: listing it in Recent too would only take a slot.
    if (mine.saved?.some(s => sameLine(s, item))) return false
    const recent = mine.recent ?? []
    if (recent[0] && sameLine(recent[0], item)) return false
    write().recent = [item, ...recent.filter(r => !sameLine(r, item))].slice(0, RECENT_MAX)
    return true
  }

  // What was typed, opened or not: a quick look is a search too.
  function rememberQuery (text: string): boolean {
    const mine = read()
    const saved = (mine.saved ?? []).flatMap(s => 'q' in s ? [s.q] : [])
    const list = addQuery(mine.queries, text, [HELP_QUERY, ...saved])
    if (list) write().queries = list
    return list != null
  }

  return { read, write, againEntry, sections, remember, rememberQuery }
}
