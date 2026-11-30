import { beforeAll, it, vi } from 'vitest'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'
vi.mock('@/web/woke/ui/layer', () => ({ toast: () => {} }))
vi.mock('@/web/woke/net-worth/run-store', () => ({ loadRuns: async () => {}, runsDoc: {}, editRun: async () => {} }))
vi.mock('@/web/woke/net-worth/prices', () => ({ ninjaPriceOf: () => () => null }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))
beforeAll(loadGameData)
it('probe', async () => {
  const { stashLike } = await import('@/web/woke/net-worth/run-hold')
  const { itemKey } = await import('@/web/woke/net-worth/valuation')
  for (const f of ['map-citadel.txt', 'map-originator-elder.txt', 'map-rare-t16.txt']) {
    const p: any = parseItem(fixture(`items/${f}`))
    const s = stashLike(p)
    console.log('PROBE', f, JSON.stringify(s), itemKey(s), p.info.refName, JSON.stringify((p.newMods ?? []).length), JSON.stringify(p.statsByType?.slice(0, 4).map((x: any) => x.stat.ref)))
  }
})
