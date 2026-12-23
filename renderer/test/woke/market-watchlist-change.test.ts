// Market watchlist's change over 24h, as Movers over 24h: in the unit the
// player reads, against the prices 24 hours back.
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { createRenderer, h, nextTick, reactive, ref, shallowRef, ssrContextKey } from 'vue'

process.env.TZ = 'Australia/Melbourne'
let poe2 = false
let now: any = null
let day: any[] = []
let snaps: any[] = []
vi.stubGlobal('Element', class {})
const el = (): any => ({ style: { setProperty () {}, removeProperty () {} }, classList: { add () {}, remove () {}, toggle () {} }, dataset: {}, setAttribute () {}, appendChild () {}, addEventListener () {}, removeEventListener () {}, querySelector: () => null, querySelectorAll: () => [] })
vi.stubGlobal('window', { innerHeight: 1080, innerWidth: 1920, devicePixelRatio: 1, addEventListener () {}, removeEventListener () {}, matchMedia: () => ({ matches: false, addEventListener () {}, removeEventListener () {} }) })
vi.stubGlobal('document', { ...el(), documentElement: el(), body: el(), head: el(), createElement: el })
vi.mock('@/assets/data', async (orig) => ({ ...(await orig() as object), isPoe2Data: () => poe2 }))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: ref('L') }) }))
vi.mock('@/web/woke/market/collector', () => ({ useMarketCollector: () => ({ revision: shallowRef(0), status: shallowRef(null), collect: () => {} }) }))
vi.mock('@/web/woke/market/db', () => ({
  latestSnapshots: async () => [now],
  snapshotAtOrBefore: async (_l: string, ts: number) => [...snaps].sort((a, b) => b.ts - a.ts).find(s => s.ts <= ts) ?? null,
  dailyRowsForDate: async (_l: string, date: string) => day.filter(r => r.date === date),
  dailyHistory: async (_l: string, i: any) => day.filter(r => r.name === i.name && r.type === i.type)
}))
const { default: Tracker } = await import('@/web/woke/market/WidgetMarketTracker.vue')
const { priceUnit } = await import('@/web/woke/ui/small-unit')

const node = () => ({ children: [] as unknown[] })
const { createApp } = createRenderer<any, any>({
  insert () {}, remove () {}, createElement: node, createText: node, createComment: node, setText () {}, setElementText () {},
  parentNode: () => null, nextSibling: () => null, patchProp () {}
})
const item = (type: string, name: string, chaos: number) => ({ type, name, variant: '', chaos })
const snap = (ts: number, divine: number, items: any[]) => ({ league: 'L', ts, divine, items })
// As main saves them: the UTC day's row is that day's last snapshot (market-store.ts dailyRows).
const rows = (s: any) => s.items.map((i: any) => ({ ...i, league: 'L', divine: s.divine, ts: s.ts, date: new Date(s.ts).toISOString().slice(0, 10) }))

async function open (watch: any, then?: () => void) {
  const config = reactive({ wmId: 1, wmType: 'woke-market-tracker', wmTitle: 'Market', wmFlags: [], wmWants: 'hide', anchor: {}, view: 'movers', period: '24h', minDiv: 0, minChaos: 0, typeFilter: '', showThin: true, watchlist: [watch], poe2: { watchlist: [watch], minDiv: 0, typeFilter: '' } })
  let state: any
  const Bare = { ...(Tracker as any), render: () => null, ssrRender: undefined }
  const app = createApp({ render: () => h(Bare, { config, ref: (r: any) => { if (r) state = r.$.setupState } }) } as never)
  app.provide('wm', { active: ref(true), show () {}, hide () {}, size: ref({ width: 1920, height: 1080 }) } as never)
  app.provide(ssrContextKey, {} as never)
  app.config.warnHandler = () => {}
  app.mount(node())
  for (let i = 0; i < 20; i++) { await nextTick(); await new Promise(resolve => setTimeout(resolve, 5)) }
  if (then) {
    then()
    for (let i = 0; i < 10; i++) { await nextTick(); await new Promise(resolve => setTimeout(resolve, 5)) }
  }
  const out = { watch: state.watchRows[0]?.change, line: state.watchRows[0]?.history, mover: state.movers.find((m: any) => m.name === watch.name)?.change }
  app.unmount()
  return out
}
const HOUR = 3_600_000

describe('Market watchlist: change over 24h', () => {
  beforeEach(() => { poe2 = false; priceUnit.value = 'chaos' })
  it('PoE 1 in chaos: agrees with Movers (control)', async () => {
    const t = Date.UTC(2026, 11, 22, 12)
    const was = snap(t - 24 * HOUR, 150, [item('Currency', 'Divine Orb', 150), item('Fragment', 'Writ', 300)])
    now = snap(t, 200, [item('Currency', 'Divine Orb', 200), item('Fragment', 'Writ', 600)])
    snaps = [was]; day = rows(was)
    const r = await open(item('Fragment', 'Writ', 0))
    expect(r.mover).toBeCloseTo(1)
    expect(r.watch).toBeCloseTo(1)
  })
  it('PoE 1 with Divines picked: 2 div to 3 div is +50%', async () => {
    priceUnit.value = 'div'
    const t = Date.UTC(2026, 11, 22, 12)
    const was = snap(t - 24 * HOUR, 150, [item('Currency', 'Divine Orb', 150), item('Fragment', 'Writ', 300)])
    now = snap(t, 200, [item('Currency', 'Divine Orb', 200), item('Fragment', 'Writ', 600)])
    snaps = [was]; day = rows(was)
    const r = await open(item('Fragment', 'Writ', 0))
    expect(r.mover).toBeCloseTo(0.5)
    expect(r.watch).toBeCloseTo(0.5)
    expect(r.line).toEqual([2])
    // A Divine Orb's own price reads in chaos, not always 1 div.
    expect((await open(item('Currency', 'Divine Orb', 0))).watch).toBeCloseTo(200 / 150 - 1)
  })
  it('follows the unit when it changes', async () => {
    const t = Date.UTC(2026, 11, 22, 12)
    const was = snap(t - 24 * HOUR, 150, [item('Currency', 'Divine Orb', 150), item('Fragment', 'Writ', 300)])
    now = snap(t, 200, [item('Currency', 'Divine Orb', 200), item('Fragment', 'Writ', 600)])
    snaps = [was]; day = rows(was)
    const r = await open(item('Fragment', 'Writ', 0), () => { priceUnit.value = 'div' })
    expect(r.watch).toBeCloseTo(0.5)
  })
  it('PoE 2 with Chaos picked: 10c to 15c is +50%', async () => {
    poe2 = true
    const t = Date.UTC(2026, 11, 22, 12)
    const was = snap(t - 24 * HOUR, 20, [item('Currency', 'Divine Orb', 20), item('Currency', 'Exalted Orb', 0.05), item('Currency', 'Orb of Annulment', 10)])
    now = snap(t, 20, [item('Currency', 'Divine Orb', 20), item('Currency', 'Exalted Orb', 0.1), item('Currency', 'Orb of Annulment', 15)])
    snaps = [was]; day = rows(was)
    const r = await open(item('Currency', 'Orb of Annulment', 0))
    expect(r.mover).toBeCloseTo(0.5)
    expect(r.watch).toBeCloseTo(0.5)
    // In exalts, its default: 200 ex to 150 ex.
    priceUnit.value = 'ex'
    const ex = await open(item('Currency', 'Orb of Annulment', 0))
    expect(ex.mover).toBeCloseTo(-0.25)
    expect(ex.watch).toBeCloseTo(-0.25)
    expect(ex.line?.map((v: number) => Math.round(v))).toEqual([200])
  })
  it('Melbourne, 11:30 in the morning: against 24 hours back, not 10:30 the same morning', async () => {
    // 22 Dec 11:30 AEDT = 00:30 UTC. 100c all of 21 Dec, 150c since 10:00 on the 22nd.
    const t = Date.UTC(2026, 11, 22, 0, 30)
    expect(new Date(t).getHours()).toBe(11)
    const at24 = snap(t - 24 * HOUR, 200, [item('Currency', 'Divine Orb', 200), item('Fragment', 'Writ', 100)])
    const last = snap(t - HOUR, 200, [item('Currency', 'Divine Orb', 200), item('Fragment', 'Writ', 150)])
    expect(new Date(last.ts).getDate()).toBe(22)
    now = snap(t, 200, [item('Currency', 'Divine Orb', 200), item('Fragment', 'Writ', 150)])
    snaps = [at24, last]; day = rows(last)
    const r = await open(item('Fragment', 'Writ', 0))
    expect(r.mover).toBeCloseTo(0.5)
    expect(r.watch).toBeCloseTo(0.5)
  })
})
