// Headhunter stands for any unidentified unique with one plain poe.ninja row
// (Mageblood has none: it is priced by flask count, net-worth-mod-keyed.test.ts).
import { describe, it, expect, vi } from 'vitest'
import { ref } from 'vue'
vi.mock('@/web/background/Prices', () => ({
  usePoeninja: () => ({
    updatedAt: ref(1),
    xchgRate: ref(200),
    findPriceByQuery: (q: { ns: string, name: string }) => q.ns === 'UNIQUE' && q.name === 'Headhunter' ? { chaos: 40000, url: 'x' } : null,
    findPricesByName: (ns: string, name: string) => ns === 'UNIQUE' && name === 'Headhunter' ? [{ name: 'Headhunter', chaos: 40000 }] : []
  })
}))
vi.mock('@/web/woke/market/hook', () => ({ lastWokePrices: () => null }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))
vi.mock('@/web/woke/shared/unid-art', () => ({ uniqueFromArt: (base: string, icon: string) => base === 'Leather Belt' && icon.includes('Headhunter') ? 'Headhunter' : null }))
const { ninjaPriceOf } = await import('@/web/woke/net-worth/prices')
const { valueStash, baselineOf, diffStash, BASELINE_V4 } = await import('@/web/woke/net-worth/valuation')

describe('an unidentified unique', () => {
  const unid = { name: '', typeLine: 'Leather Belt', baseType: 'Leather Belt', frame: 3, stack: 1, icon: 'x/Headhunter.png' }
  const id = { ...unid, name: 'Headhunter' }
  const white = { ...unid, frame: 0, icon: 'x/Belt.png' }

  it('has its unique price', () => {
    expect(ninjaPriceOf()(id)?.chaos).toBe(40000)
    expect(ninjaPriceOf()(unid)?.chaos).toBe(40000)
  })

  it('identifying it is not profit', () => {
    const before = baselineOf(valueStash([{ name: 't', items: [unid] }], ninjaPriceOf()))
    const after = valueStash([{ name: 't', items: [id] }], ninjaPriceOf())
    const d = diffStash(before, after, 2)
    expect(d.netChaos).toBe(0)
    expect(d.added).toEqual([])
    expect(d.removed).toEqual([])
  })

  it('is its own line, apart from a white item of its base', () => {
    const v = valueStash([{ name: 't', items: [unid, white] }], ninjaPriceOf())
    expect(v.lines.find(l => l.name === 'Headhunter')?.chaos).toBe(40000)
    expect(v.unpricedLines.map(l => l.key)).toEqual(['Leather Belt'])
  })

  it('a read from before it had a price books nothing on update', () => {
    // Baselines before BASELINE_V4 kept it unpriced, by its base.
    const read = baselineOf(valueStash([{ name: 't', items: [unid, white] }], () => null))
    const old = Object.fromEntries(Object.entries(read).filter(([k]) => k !== BASELINE_V4))
    expect(old['Leather Belt'].count).toBe(2)
    const d = diffStash(old, valueStash([{ name: 't', items: [unid, white] }], ninjaPriceOf()), 2)
    expect(d.netChaos).toBe(0)
    expect(d.added).toEqual([])
    expect(d.unpricedOut).toBeUndefined()
  })
})

describe('an unidentified unique elsewhere in Net worth', () => {
  const unid = { name: '', typeLine: 'Leather Belt', baseType: 'Leather Belt', frame: 3, stack: 1, icon: 'x/Headhunter.png' }
  const white = { ...unid, frame: 0, icon: 'x/Belt.png' }

  it('its tab is worth what the total says, and an ignore on its own line counts', async () => {
    const { valueByTab } = await import('@/web/woke/net-worth/ledger')
    const tabs = [{ id: 't', name: 't', items: [unid, white] }]
    expect(valueByTab(tabs, ninjaPriceOf())[0].chaos).toBe(40000)
    expect(valueByTab(tabs, ninjaPriceOf(), { prices: {}, ignored: ['Headhunter Leather Belt'] })[0].chaos).toBe(0)
  })

  it('selling it takes its own line out of the change list', async () => {
    const { withoutSold } = await import('@/web/woke/net-worth/sales')
    const lines = [{ key: 'Headhunter Leather Belt', count: 1, chaos: 40000, dir: 'remove' as const }]
    const sold = [{ id: 's', at: 1, name: '', typeLine: 'Leather Belt', baseType: 'Leather Belt', frameType: 3, icon: 'x/Headhunter.png', stack: 1, price: { amount: 200, currency: 'divine' } }]
    expect(withoutSold(lines, sold, ninjaPriceOf().identify)).toEqual([])
  })

  it('a price typed on its base moves to its own line, once', async () => {
    const { unidPrefs } = await import('@/web/woke/net-worth/valuation')
    const prefs = { prices: { 'Leather Belt': 30000 }, ignored: [] }
    const moved = unidPrefs(prefs, [unid], ninjaPriceOf().identify)
    expect(moved).toEqual({ prices: { 'Headhunter Leather Belt': 30000 }, ignored: [], unidKeys: true })
    // A white Leather Belt shared that key: it keeps it too.
    expect(unidPrefs(prefs, [unid, white], ninjaPriceOf().identify).prices).toEqual({ 'Leather Belt': 30000, 'Headhunter Leather Belt': 30000 })
  })
})
