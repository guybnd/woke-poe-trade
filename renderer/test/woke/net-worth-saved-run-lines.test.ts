// Runs saved while lines could be added by hand and items held outside the
// stash with a hotkey: they load, count and show as they did.
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { inside, stubPage } from '../helpers/inside-component'
import type { Bag } from '../helpers/inside-component'

stubPage()
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], language: 'en' }), saveConfig: () => {}, saveConfigQuietly: () => {} }))
const docs = vi.hoisted(() => new Map<string, unknown>())
vi.mock('@/web/woke/shared/host', async (orig) => ({
  ...(await orig<object>()),
  hostRequest: async (name: string, p: { key: string, value?: unknown }) => {
    if (name === 'doc-put') docs.set(p.key, p.value)
    return name.startsWith('doc-get') ? docs.get(p.key) ?? null : null
  }
}))

const { default: RunsView } = await import('@/web/woke/net-worth/RunsView.vue')
const { loadRuns } = await import('@/web/woke/net-worth/run-store')

const M = 60_000
const T0 = Date.parse('2026-12-20T10:00:00Z')
const item = (id: string, name: string, unitChaos: number, count = 1) => ({ id, key: name, name, icon: '', count, unitChaos, at: T0 + 5 * M, tallyAdded: 0 })
const run = (id: string, extra: object) => ({
  id,
  league: 'Covens',
  name: 'Old maps',
  startAt: T0,
  tally: { 'The Apothecary': { name: 'The Apothecary', icon: '', added: 2, removed: 0, addedChaos: 600, removedChaos: 0 } },
  tallyAt: T0 + 30 * M,
  // A cost a map, and one for the whole run.
  costs: [{ id: 'c1', key: null, name: 'Strand Map', qty: 1, unitChaos: 5 }],
  once: [{ id: 'o1', name: 'Kirac mission', chaos: 20 }],
  // Added by hand, in and out.
  manual: [
    { id: 'm1', name: 'Headhunter', key: null, count: 1, each: 1000, side: 'in' },
    { id: 'm2', name: 'Ambush Scarab', key: null, count: 10, each: 4, side: 'out' }
  ],
  // Held with the hotkey: one, two, and one the stash has had since.
  held: [item('h1', 'The Doctor', 900), item('h2', 'Reality Fragment', 50, 2), item('h3', 'The Apothecary', 300)],
  ...extra
})
// The chart no longer goes back to it: the stash change saved at Stop.
const done = run('done', { stoppedAt: T0 + 60 * M, final: { profitChaos: 1490, maps: 10, perMapChaos: 149, perHourChaos: 1490, stashChaos: 600, faustusChaos: 1000 } })
const points = [{ at: T0 + 30 * M, chaos: 0, divine: 200, byCategory: {}, netChaos: 600, top: [] }]

describe('a run saved with hand-added and held lines', () => {
  beforeEach(() => { docs.clear() })
  // Another league each time, so the store reads the doc again.
  const view = async (league: string, doc: object): Promise<Bag> => {
    docs.set(`${league}-runs`, doc)
    await loadRuns(league)
    return await inside(RunsView, { league, divine: 200, points, diffs: [], lines: [], tips: new Map(), from: null })
  }
  const saved = (league: string) => docs.get(`${league}-runs`) as { live: any, done: any[] }

  it('a finished one opens with every line and the totals it had', async () => {
    const v = await view('A', { live: null, done: [{ ...done, league: 'A' }] })
    v.opened.value = 'done'
    expect(v.manualIn.value.map((m: Bag) => m.name)).toEqual(['Headhunter'])
    expect(v.manualOut.value.map((m: Bag) => m.name)).toEqual(['Ambush Scarab'])
    expect(v.held.value.map((h: Bag) => [h.item.name, h.left, h.chaos])).toEqual([['The Doctor', 1, 900], ['Reality Fragment', 2, 100]])
    const t = v.totals.value
    // 600 from the stash, 1,000 and 40 by hand, 5 a map for 10 maps, 20 once.
    expect([t.manualChaos, t.costChaos, t.onceChaos, t.profitChaos, t.faustusChaos, t.totalChaos]).toEqual([960, 50, 20, 1490, 1000, 2490])
    expect(v.pastRows.value.map((r: Bag) => [r.name, r.maps, r.profitChaos])).toEqual([['Old maps', 10, 1490]])
    expect(v.profitTitle.value).toContain('added by hand')
  })

  it('one still going counts them too', async () => {
    const v = await view('B', { live: run('live', { league: 'B' }), done: [] })
    const t = v.totals.value
    expect([t.manualChaos, t.onceChaos, t.profitChaos, t.faustusChaos]).toEqual([960, 20, 1540, 1000])
    expect(v.held.value).toHaveLength(2)
  })

  it('its lines can still be changed and removed', async () => {
    const v = await view('C', { live: run('live', { league: 'C' }), done: [] })
    v.editManual('m1', { each: 800 })
    v.removeManual('m2')
    v.removeHeld('h1', false)
    v.removeCost('c1')
    await vi.waitFor(() => { expect(saved('C').live.costs).toEqual([]) })
    expect(saved('C').live.manual).toMatchObject([{ id: 'm1', each: 800 }])
    expect(saved('C').live.held.map((h: Bag) => h.id)).toEqual(['h2', 'h3'])
  })

  it('its costs come along to the next run of that name', async () => {
    const v = await view('D', { live: null, done: [{ ...done, league: 'D' }] })
    v.name.value = 'Old maps'
    expect(v.kit.value).toEqual([{ id: 'c1', key: null, name: 'Strand Map', qty: 1, unitChaos: 5 }])
    expect(v.kitPerMap.value).toBe(5)
  })
})
