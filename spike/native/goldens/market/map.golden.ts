// Today's Map tab over made-up prices and poe.ninja pages: what is on the map
// of trades and of uniques, how big, its colours and where each tile lies.
import { vi } from 'vitest'
import { download, NAMES, random, save } from './made'
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: {} }))
vi.stubGlobal('window', { addEventListener () {} })
const Data = await import('@/assets/data')
const { splitJsonBlob } = await import('@/web/background/price-blob')
const M = await import('@/web/woke/market/market-map')
const { readVolumes, resetVolumeCache, TRADED, LISTED } = await import('@/web/woke/market/map-feed')
const { categoryLabel } = await import('@/web/woke/market/browser')
const { POE2_MARKET } = await import('@/web/woke/market/poe2/market')

for (const game of ['poe1', 'poe2'] as const) {
  it(`writes ${game}'s map`, async () => {
    Data.useGameData(game)
    const poe2 = game === 'poe2'
    const r = random(poe2 ? 32 : 31)
    const lines: unknown[] = []
    for (let n = 0; n < 60; n++) {
      const at = Date.UTC(2026, 11, 3 + r.upto(20))
      const made = download(r, poe2, 7)
      const rows = M.readDenseRows(splitJsonBlob(made.text).filter(c => !c.lookupOnly) as any)
      const league = r.one(['L', 'L', 'Standard'])
      const size = r.one([0.01, 10, 4000])
      const pages: Record<string, any> = {}
      const get = (url: string) => {
        const q = new URL(`https://${url}`)
        const type = q.searchParams.get('type')!
        const exchange = q.pathname.includes('/exchange/')
        const names: readonly string[] = [...((NAMES.poe1 as any)[type] ?? [`${type} thing`]), 'Gone Now']
        const amount = () => r.one([0, 0.5, 3, 40, 900, 20000]) * (0.5 + r.rnd()) * size
        const status = r.rnd() < 0.8 ? 200 : r.one([404, 500, 500, r.rnd() < 0.4 ? 429 : 500])
        const body = r.rnd() < 0.04 ? { odd: 1 } : exchange
          ? { core: { primary: r.rnd() < 0.05 ? 'divine' : 'chaos' }, items: names.map((name, i) => ({ id: `i${i}`, name })), lines: names.map((_, i) => ({ id: `i${i}`, primaryValue: 1, ...(r.rnd() < 0.9 ? { volumePrimaryValue: amount() } : {}) })) }
          : { lines: names.flatMap(name => [0, 5, 6].filter(l => !l || r.rnd() < 0.3).map(links => ({ name, detailsId: `${name.toLowerCase()}${links ? `-${links}l` : r.rnd() < 0.1 ? '-relic' : ''}`, ...(links && r.rnd() < 0.5 ? { links } : {}), listingCount: r.upto(50), chaosValue: amount() }))) }
        pages[type] = { of: exchange ? 'exchange' : 'stash', status, body }
        return Promise.resolve({ status, ok: status === 200, json: () => Promise.resolve(body) } as any)
      }
      const view = r.one(['traded', 'uniques'])
      resetVolumeCache()
      const read = poe2 ? null : await readVolumes(league, at, get, view === 'uniques' ? LISTED : TRADED)
      const items = poe2 ? (view === 'uniques' ? M.poe2UniqueItems(rows) : M.poe2MapItems(rows)) : view === 'uniques' ? M.poe1UniqueItems(rows, read!.volumes) : M.poe1MapItems(rows, read!.volumes)
      const tiles = M.mapTiles(items, poe2 ? POE2_MARKET.labels : undefined)
      const box = { x: 0, y: 0, w: r.one([640, 333, 200]), h: r.one([340, 500, 90]) }
      lines.push({
        at, league, view, text: made.text, pages, box,
        tiles: tiles.map(t => [t.kind, t.kind === 'item' ? t.item.name : t.label, t.kind === 'item' ? t.item.variant : t.count, t.value, t.change, t.kind === 'item' ? t.item.chaos : 0, M.tileBackground(t.change)]),
        laid: M.squarify(tiles, t => t.value, box).map(l => [l.x, l.y, l.w, l.h]),
        missing: read ? [...read.failed, ...read.dropped].map(t => categoryLabel(t)).join(', ') : '', limited: read?.limited ?? false, none: !!read && !read.volumes.size && read.failed.length > 0
      })
    }
    save(`map-${game}`, lines)
  })
}
