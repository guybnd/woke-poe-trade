// The ready-made Levelling folder in Trade searches (Guy's pick, 21 Dec): gear
// a character of level 30 or 60 can wear, and uniques worth levelling in, in
// each game's own list. Written as Ctrl+Space's trade words, so they read the
// game's own stats. Added once per list: changed, moved or removed, they're the
// player's. Its own chunk, loaded once for a list that hasn't got it.
import { isPoe2Data } from '@/assets/data'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { nextId } from '../shared/library'
import { cleanPath, fullOrder } from '../shared/saved-tree'
import { tradeUrl } from '../search/search'
import { forgetNames, namedItem, readTradeWords, statTradeIds, tradeQueryOf } from '../search/lookups/trade-words'
import type { StatIds } from '../search/lookups/trade-words'
import { emptyEntry } from './widget'
import type { TradeSearchEntry, TradeSearchList } from './widget'

export const LEVELLING = 'Levelling'
const ICON = "item:Blacksmith's Whetstone"

/** [name, the words after "trade"], by the folder under Levelling; levels go on by folder. */
type Presets = Array<{ folder: string, level?: number, searches: Array<[name: string, words: string]> }>
const uniques = (...names: string[]) => names.map((n): [string, string] => [n, n])

export const PRESETS: Record<'poe1' | 'poe2', Presets> = {
  poe1: [
    {
      folder: 'Level 30',
      level: 30,
      searches: [
        ['Boots: 20% movement speed', 'boots 20 ms'],
        ['Rings: life and resistances', 'ring 20 total life 20 total res'],
        ['Belts: life and resistances', 'belt 30 total life 20 total res'],
        ['Body armours: 4 links and life', 'body armour 4 links 30 total life'],
        ['Helmets: 4 links', 'helmet 4 links 20 total life'],
        ['Gloves: 4 links', 'gloves 4 links 20 total life'],
        ['Weapons: 70 DPS', 'weapon 70 dps'],
        ['Wands: spell damage', 'wand 30 spell damage']
      ]
    },
    {
      folder: 'Level 60',
      level: 60,
      searches: [
        ['Boots: 25% movement speed', 'boots 25 ms 20 total res'],
        ['Rings: life and resistances', 'ring 40 total life 50 total res'],
        ['Amulets: life and resistances', 'amulet 40 total life 30 total res'],
        ['Belts: life and resistances', 'belt 60 total life 40 total res'],
        ['Body armours: 4 links and life', 'body armour 4 links 60 total life'],
        ['Weapons: 200 DPS', 'weapon 200 dps'],
        ['Wands: spell damage', 'wand 50 spell damage']
      ]
    },
    { folder: 'Uniques', searches: uniques('Tabula Rasa', 'Goldrim', 'Wanderlust', 'Seven-League Step', 'Lifesprig', 'Quill Rain', 'Karui Ward', 'Praxis') }
  ],
  poe2: [
    {
      folder: 'Level 30',
      level: 30,
      searches: [
        ['Boots: 15% movement speed', 'boots 15 ms'],
        ['Rings: life and resistances', 'ring 20 total life 15 total res'],
        ['Belts: life and resistances', 'belt 30 total life 15 total res'],
        ['Body armours: life', 'body armour 40 total life'],
        ['Weapons: 60 DPS', 'weapon 60 dps'],
        ['Wands: spell damage', 'wand 30 spell damage'],
        ['Staves: spell damage', 'staff 40 spell damage']
      ]
    },
    {
      folder: 'Level 60',
      level: 60,
      searches: [
        ['Boots: 20% movement speed', 'boots 20 ms 20 total res'],
        ['Rings: life and resistances', 'ring 40 total life 40 total res'],
        ['Amulets: life and resistances', 'amulet 40 total life 20 total res'],
        ['Belts: life and resistances', 'belt 60 total life 30 total res'],
        ['Body armours: life and res', 'body armour 80 total life 20 total res'],
        ['Weapons: 180 DPS', 'weapon 180 dps'],
        ['Wands: spell damage', 'wand 60 spell damage'],
        ['Staves: spell damage', 'staff 80 spell damage']
      ]
    },
    { folder: 'Uniques', searches: uniques('Tabula Rasa', 'Goldrim', 'Wanderlust', 'Lifesprig', 'Quill Rain', 'Trenchtimbre', "Hrimnor's Hymn", 'The Searing Touch') }
  ]
}

/** The searches as links; one the game's data can't read in full is left out. */
export function levellingSearches (statIds: StatIds, league: string): Array<{ name: string, url: string, folder: string }> {
  return PRESETS[isPoe2Data() ? 'poe2' : 'poe1'].flatMap(({ folder, level, searches }) => searches.flatMap(([name, words]) => {
    const [read] = readTradeWords(level ? `${words} max level ${level}` : words, statIds, namedItem)
    if (!read?.item || read.unknown.length) return []
    return [{ name, folder, url: tradeUrl(league, tradeQueryOf(read) as Parameters<typeof tradeUrl>[1], getTradeEndpoint()) }]
  }))
}

/** Adds the folder to a list: last, and folded when the list has searches of the player's. */
export function addLevelling (list: TradeSearchList, searches: ReturnType<typeof levellingSearches>): void {
  if (list.levelling || !searches.length) return
  list.levelling = true
  const paths = [...(list.folders ?? []).map(f => f.name), ...list.entries.map(e => e.category)].map(cleanPath)
  // A Levelling folder of the player's own takes them.
  const own = paths.map(p => p.split('/')[0]).find(p => /^level{1,2}ing$/i.test(p))
  const root = own ?? LEVELLING
  const hadSome = list.entries.length > 0
  // The first gets the highest id: the list's own order is the newest first.
  const first = nextId(list.entries) + searches.length - 1
  const added = searches.map((s, i): TradeSearchEntry => ({ ...emptyEntry(list.entries), id: first - i, name: s.name, url: s.url, category: `${root}/${s.folder}`, preset: true }))
  list.entries = [...list.entries, ...added]
  const folders = [...new Set(added.map(e => e.category))]
  // Every folder of the player's keeps its place as drawn, parents too; ours come after.
  const listed = (list.folders ?? []).map(f => f.name)
  const before = fullOrder(list.entries.slice(0, -added.length), e => e.category, listed, listed)
  const records = new Map((list.folders ?? []).map(f => [f.name, f]))
  list.folders = [...new Set([...before, ...listed, root, ...folders])].map(name => records.get(name) ?? (name === LEVELLING ? { name, icon: ICON } : { name }))
  // Its folders start folded; the Levelling folder too, below searches of your own.
  if (hadSome) list.closedFolders = [...new Set([...list.closedFolders ?? [], ...own ? folders : [root]])]
}

export async function seedLevelling (list: TradeSearchList, league: string): Promise<void> {
  let ids: StatIds = statTradeIds
  if (isPoe2Data()) {
    const [{ poe2StatIds }, { loadExplicitPools }] = await Promise.all([import('../search/poe2/trade-words'), import('../price-insight/explicit-pools')])
    const pools = await loadExplicitPools()
    ids = poe2StatIds(() => pools)
  }
  addLevelling(list, levellingSearches(ids, league))
  // Every item's name, about a megabyte: the search window reads them again if it's used.
  forgetNames()
}
