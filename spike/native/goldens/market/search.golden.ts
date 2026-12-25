// What Market answers in today's Ctrl + Space search (PoE 2): the provider
// itself, asked with made-up prices and watchlists.
import { vi } from 'vitest'
import { shallowRef } from 'vue'
import { stubPage } from '../../../../renderer/test/helpers/mount-setup'
import { download, NAMES, random, save } from './made'

let win: any = null
let loaded: any = null
let find: (q: any) => any = () => null
stubPage()
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: new Proxy({}, { get: () => () => ({ abort () {}, catch () {}, then: undefined }) }) }))
vi.mock('@/web/woke/search/tool-on', () => ({ toolOn: () => win ?? undefined }))
vi.mock('@/web/woke/market/hook', async (real) => ({ ...await real<object>(), lastWokePrices: () => loaded }))
vi.mock('@/web/background/Prices', async (real) => ({ ...await real<object>(), usePoeninja: () => ({ updatedAt: shallowRef(loaded ? 1 : null), findPriceByQuery: (q: any) => find(q) }) }))
// Today's card still goes by the days without a price, PoE 1's rule: in PoE 2 only
// the traded volume says a market is thin (shared/thin-market.ts), as Movers has it.
vi.mock('@/web/woke/market/types', async (real) => ({ ...await real<object>(), isThin: (i: any) => thinMark(i, true) != null }))
const { thinMark } = await import('@/web/woke/shared/thin-market')
const Data = await import('@/assets/data')
const { splitJsonBlob } = await import('@/web/background/price-blob')
const { provider } = await import('@/web/woke/search/poe2/market')
const { asksForMarket } = await import('@/web/woke/search/poe2/market-answers')

it('writes PoE 2\'s answers', () => {
  Data.useGameData('poe2')
  const r = random(22)
  const lines: unknown[] = [{ words: ['ma', 'mar', ' MARKET ', 'markets', 'mov', 'movers', 'watch', 'watch list', 'watchlist', 'list', '', 'mo', 'wat\t', 'orb'].map(q => [q, asksForMarket(q)]) }]
  const all = Object.entries(NAMES.poe2)
  for (let n = 0; n < 150; n++) {
    const made = download(r, true, r.one([1, 3, 7, 7, 7]))
    // Now and then a price is missing altogether.
    const lost = r.one([null, null, null, 'Exalted Orb', 'Divine Orb'])
    const text = lost ? made.text.replaceAll(`"name":"${lost}"`, '"name":"Another Orb"') : made.text
    const blocks = splitJsonBlob(text)
    loaded = { leagueId: 'L', at: 1, chunks: blocks.filter(c => !c.lookupOnly) }
    // Only what isn't in the list asks here; the lookup itself has goldens of its own.
    const asked: any[] = []
    find = q => { asked.push(q); return null }
    const watchlist = Array.from({ length: r.upto(7) }, () => {
      const [type, names] = r.one(all)
      return { type, name: r.rnd() < 0.1 ? 'Gone Now' : r.one(names as readonly string[]), variant: type === 'UniqueArmour' ? r.one(['', 'Viper Cap']) : '' }
    }).concat(r.rnd() < 0.5 ? [{ type: 'Currency', name: 'Exalted Orb', variant: '' }, { type: 'Currency', name: 'Divine Orb', variant: '' }] : [])
    win = { wmType: 'woke-market-tracker', watchlist: [{ type: 'Currency', name: 'PoE 1 watches this', variant: '' }], minChaos: 5, typeFilter: '', ...(r.rnd() < 0.9 ? { poe2: { watchlist, minChaos: 5, typeFilter: '' } } : {}) }
    lines.push({ text, tool: win, cards: provider.lookup()('movers', {} as any), asked })
  }
  save('search-poe2', lines)
})
