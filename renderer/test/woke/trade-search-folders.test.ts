// Saved trade searches: folders in the rail, views and sorting.
import { describe, expect, it } from 'vitest'
import { ensureFolder, folderNames, inView, pinnedFirst, sortEntries, UNCATEGORIZED } from '@/web/woke/trade-searches/widget'
import type { TradeSearchEntry, TradeSearchesWidget } from '@/web/woke/trade-searches/widget'

const DAY = 86_400_000
const NOW = 100 * DAY

function entry (id: number, name: string, category: string, extra: Partial<TradeSearchEntry> = {}): TradeSearchEntry {
  return { id, name, url: `https://www.pathofexile.com/trade/search/Standard/${id}`, category, tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null, ...extra }
}

function widget (entries: TradeSearchEntry[], extra: Partial<TradeSearchesWidget> = {}): TradeSearchesWidget {
  return { entries, ...extra } as unknown as TradeSearchesWidget
}

describe('folders', () => {
  it('lists the user order first, then other categories by name, with Uncategorized for blanks', () => {
    const w = widget([entry(1, 'a', 'Gems'), entry(2, 'b', ''), entry(3, 'c', 'Boots')], { folders: [{ name: 'Maps' }, { name: 'Gems' }] })
    expect(folderNames(w)).toEqual(['Maps', 'Gems', 'Boots', UNCATEGORIZED])
  })

  it('keeps an empty folder once listed', () => {
    const w = widget([entry(1, 'a', 'Gems')])
    ensureFolder(w, 'Maps')
    expect(folderNames(w)).toEqual(['Gems', 'Maps'])
  })
})

describe('Uncategorized', () => {
  it('is never stored, so it leaves the rail once empty', () => {
    const w = widget([entry(1, 'a', ''), entry(2, 'b', 'Gems')])
    ensureFolder(w, 'Gems').icon = 'item:Chaos Orb'
    expect(w.folders!.map(f => f.name)).toEqual(['Gems'])
    w.entries[0].category = 'Gems'
    expect(folderNames(w)).toEqual(['Gems'])
  })
})

describe('views and sort', () => {
  const list = [
    entry(1, 'Old', 'Gems', { lastOpened: NOW - 10 * DAY, openCount: 9 }),
    entry(2, 'Recent', 'Boots', { lastOpened: NOW - DAY, openCount: 2, pinned: true }),
    entry(3, 'Never', '', { url: 'https://www.pathofexile.com/trade/search/Standard/x/live' })
  ]

  it('filters by view', () => {
    const ids = (view: string) => list.filter(e => inView(e, view, NOW)).map(e => e.id)
    expect(ids('all')).toEqual([1, 2, 3])
    expect(ids('pinned')).toEqual([2])
    expect(ids('recent')).toEqual([2])
    expect(ids('live')).toEqual([3])
    expect(ids('folder:Gems')).toEqual([1])
    expect(ids(`folder:${UNCATEGORIZED}`)).toEqual([3])
  })

  it('sorts, pinned first', () => {
    expect(sortEntries(list, 'opened').map(e => e.id)).toEqual([2, 1, 3])
    expect(sortEntries(list, 'count').map(e => e.id)).toEqual([1, 2, 3])
    expect(sortEntries(list, 'name').map(e => e.name)).toEqual(['Never', 'Old', 'Recent'])
    expect(sortEntries(list, 'added').map(e => e.id)).toEqual([3, 2, 1])
    expect(pinnedFirst(sortEntries(list, 'name')).map(e => e.id)).toEqual([2, 3, 1])
  })
})

describe('a build\'s Trades tab', () => {
  it('lists the linked folder and every folder under it, with the path below it', async () => {
    const { searchesIn } = await import('@/web/woke/trade-searches/widget')
    const list = [
      entry(1, 'boots', 'Build X'),
      entry(2, 'ring', 'Build X/Jewellery'),
      entry(3, 'abyss', 'Build X/Jewellery/Abyss'),
      entry(4, 'other', 'Build X2'),
      entry(5, 'loose', ''),
      entry(6, 'untidy', ' Build X / Gear ')
    ]
    expect(searchesIn(list, 'Build X').map(f => [f.entry.id, f.sub])).toEqual([
      [1, ''], [2, 'Jewellery'], [3, 'Jewellery/Abyss'], [6, 'Gear']
    ])
    expect(searchesIn(list, 'Build X/Jewellery').map(f => f.entry.id)).toEqual([2, 3])
    expect(searchesIn(list, UNCATEGORIZED).map(f => f.entry.id)).toEqual([5])
    expect(searchesIn(list, '')).toEqual([])
  })

  it('keeps searches with no folder out of a real "Uncategorized" folder\'s subfolders', async () => {
    const { searchesIn } = await import('@/web/woke/trade-searches/widget')
    const list = [entry(1, 'loose', ''), entry(2, 'kept', 'Uncategorized/Old'), entry(3, 'x', 'X')]
    expect(searchesIn(list, 'X').map(f => f.entry.id)).toEqual([3])
    expect(searchesIn(list, UNCATEGORIZED).map(f => [f.entry.id, f.sub])).toEqual([[1, ''], [2, 'Old']])
  })

  it('offers parent folders that only hold folders', async () => {
    const { linkableFolders } = await import('@/web/woke/trade-searches/widget')
    const widget = {
      entries: [entry(1, 'a', 'Builds/Uber'), entry(2, 'b', 'Builds/Sirus/Gear'), entry(3, 'c', '')],
      folders: [{ name: 'Zed' }]
    }
    expect(linkableFolders(widget)).toEqual(['Zed', 'Builds', 'Builds/Sirus', 'Builds/Sirus/Gear', 'Builds/Uber', UNCATEGORIZED])
  })
})
