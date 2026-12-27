// The small rules of the Net worth window, in today's app: how it writes money,
// its hovers, the chart's marks, the basket and the tab picker.
import { vi } from 'vitest'
import { random, save } from './made'

vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), AppConfig: () => ({}) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => null }))
process.env.TZ = 'Australia/Melbourne'
const M = await import('@/web/woke/net-worth/money')
const T = await import('@/web/woke/net-worth/tips')
const L = await import('@/web/woke/net-worth/layout')
const S = await import('@/web/woke/net-worth/split-fit')
const C = await import('@/web/woke/net-worth/chart-marks')
const P = await import('@/web/woke/net-worth/tab-picker')
const H = await import('@/web/woke/net-worth/hub-row')
const W = await import('@/web/woke/net-worth/widget')
const B = await import('@/web/woke/net-worth/basket')
const N = await import('@/web/woke/net-worth/basket-now')
const U = await import('@/web/woke/ui/small-unit')
const { span } = await import('@/web/woke/net-worth/play-time')
const MIN = 60_000
const DAY = 1440 * MIN

it('writes the window', async () => {
  const out: any[] = []
  const r = random(911)
  const num = () => r.one([0, 0.004, 0.05, 0.5, 1, 3, 12.34, 99.96, 100, 250, 999.5, 12345, 250000]) * (1 + r.rnd()) * (r.rnd() < 0.3 ? -1 : 1)
  for (let n = 0; n < 400; n++) {
    const chaos = num()
    const divine = r.one([null, 0, 190, 212.7, 15])
    const exalt = r.one([undefined, undefined, 0.7, 12])
    U.setExaltRate(exalt)
    const m = M.useMoney(() => divine)
    out.push({ k: 'money', chaos, divine, exalt: exalt ?? null, said: [m.toDiv(chaos), m.div(chaos), m.unit.value, m.signed(m.toDiv(chaos)), m.inChaos(chaos)] })
  }
  U.setExaltRate(undefined)
  for (let n = 0; n < 200; n++) {
    const l: any = { heldSince: Date.UTC(2026, 9, 1 + r.upto(20), r.upto(24), r.upto(60)), heldKind: r.one([undefined, 'one-day', 'spike', 'drop-rate']), ninjaChaos: Math.abs(num()) * 50, unitChaos: r.one([0, Math.abs(num())]) }
    out.push({ k: 'held', l, said: T.heldNote(l, c => `${c.toFixed(2)} c`) ?? null })
  }
  for (const s of ['Empower Support 4/20 corrupted', 'Fireball 20/20', 'Strand Map (T16)', 'Tabula Rasa 6L', "Kaom's Heart 5L", 'Doom Loop, Sapphire Ring', 'Mageblood (5 Flasks)', 'Ancient Wombgift (Level 75+)', 'Divine Orb', 'Map (Tier 16)', 'Map (Tier 16) (T16, rare)', 'Grand Spectrum (Endurance)', '6L', '']) out.push({ k: 'plain', s, said: T.plainItemName(s) })
  for (const s of ['12 × Divine Orb', '−4 × Maven\'s Writ', '−Sacred Orb', 'Mageblood', '1,200 × Chaos Orb', '−1,200 × Chaos Orb', 'x × y']) out.push({ k: 'top', s, said: Object.values(T.parseTop(s)) })
  for (let n = 0; n < 300; n++) {
    const v = r.one([0, 0.5, 1, 1.5, 2, 10, 19, 20, 21, 95, 100, 125, 7.3])
    const c = r.rnd() < 0.5
    const set: any = { ...(r.rnd() < 0.8 ? { hideBelowDiv: v } : {}), ...(r.rnd() < 0.8 ? { hideBelowChaos: r.one([-1, 5, 300, 'x']) } : {}), hideDivOn: r.rnd() < 0.6, hideChaosOn: r.rnd() < 0.6 }
    const d = r.one([null, 0, 190])
    const f = W.valueFloor(set, d)
    out.push({ k: 'hide', v, c, said: [W.nudgeHide(v, 1, c), W.nudgeHide(v, -1, c)], set, d, floor: [f.minChaos, f.limiting] })
  }
  for (let n = 0; n < 200; n++) {
    const layout: any = r.rnd() < 0.1 ? undefined : { ...(r.rnd() < 0.7 ? { half: r.one([0.1, 0.44, 0.9, 'x', 0]) } : {}), ...(r.rnd() < 0.7 ? { chartH: r.one([10, 123.4, 900]) } : {}), ...(r.rnd() < 0.7 ? { midH: r.one([10, 123.6, 1900]) } : {}), ...(r.rnd() < 0.7 ? { cols: { changes: r.one([2, 0, 0.4]), ...(r.rnd() < 0.5 ? { side: 3 } : {}) } } : {}), ...(r.rnd() < 0.7 ? { folded: ['chart', 'where', 'old'] } : {}) }
    const w = L.colWeights(layout, ['changes', 'side'])
    const dx = (r.rnd() - 0.5) * 900
    out.push({ k: 'layout', layout: layout ?? null, said: [L.topOf(layout), w, L.hasChartH(layout) ? L.chartHOf(layout) : null, L.midHOf(layout)], folded: Object.entries(L.foldedOf(layout)).filter(x => x[1]).map(x => x[0]), dx, drag: L.dragCols(w, 0, dx, 600) })
  }
  const ms = () => r.one([0, 0, 30_000, 8 * MIN, 44 * MIN, 130 * MIN]) * (1 + r.rnd())
  const amount = (c: number) => `${c.toFixed(1)}c`
  for (let n = 0; n < 400; n++) {
    const parts = ['Maps', 'Other', 'Hideout', 'Off'].map(short => ({ id: short, short, ms: ms() })).filter(x => x.ms >= MIN)
    const wide = 60 + r.upto(400)
    out.push({ k: 'split', parts: parts.map(p => [p.short, p.ms]), wide, said: parts.map(p => S.splitLabels(parts, wide, span)[p.id]) })
    const rate: any = { perHour: null, chaos: num(), rateChaos: num(), hubChaos: r.one([0, num()]), hubOnlyMs: ms(), hubOnly: false, mapMs: ms(), otherMs: ms(), hubMs: ms(), offMs: ms(), playMs: ms(), maps: 3, medianMapMs: null }
    const [log, hub, off] = [r.rnd() < 0.8, r.rnd() < 0.5, r.rnd() < 0.3]
    const infl = r.one([null, num()])
    const sold = r.one([0, Math.abs(num())])
    const t = H.hubTiles(rate, log, hub || off)
    out.push({ k: 'hub', rate, log, hub, off, infl, sold, said: [t.tip, t.hubChaos, t.hubTip, H.playedTip(rate, log, hub, off, span), H.netTip(rate, infl, sold, amount)] })
  }
  for (let n = 0; n < 500; n++) {
    // Over both changes of the clocks.
    const t0 = Date.UTC(2026, r.one([2, 3, 8, 9, 11]), 1 + r.upto(28), r.upto(24), r.upto(60))
    const t1 = t0 + r.one([0, 3 * 60 * MIN, DAY, 7 * DAY, 40 * DAY, 200 * DAY]) * (0.6 + r.rnd())
    const sales = Array.from({ length: r.upto(20) }, () => ({ at: Math.round(t0 + r.rnd() * (t1 - t0)), text: '', div: r.one([null, r.rnd() * 9, 2, 2]), ...(r.rnd() < 0.3 ? { out: true } : {}) }))
    const maps = Array.from({ length: r.upto(5) }, (_, i) => ({ from: t0 + i * 25 * MIN, to: t0 + i * 25 * MIN + r.upto(24) * MIN, name: `Map ${i + 1}`, gainDiv: null }))
    const at = t0 + r.upto(150) * MIN
    const s = C.soldSummary(sales as any)
    const lo = r.one([0, 100 * r.rnd()])
    const hi = lo + r.one([0, 0.01, 1, 40, 3000]) * r.rnd()
    out.push({ k: 'marks', t0, t1: Math.round(t1), sales, said: C.groupSales(sales as any, t0, Math.round(t1), 48).map(x => [x.at, x.div, x.count, x.out]), sold: [s.count, s.div, s.out], maps: maps.map(m => [m.from, m.to, m.name]), at, map: C.mapOf(maps, at)?.name ?? null, lo, hi, values: C.valueTicks(lo, hi, 3), times: C.timeTicks(t0, Math.round(t1), 7).map(t => [t.at, t.day]) })
  }
  for (let n = 0; n < 300; n++) {
    const side = (lift: number) => Object.fromEntries([...B.BASKET, B.DIVINE].filter(() => r.rnd() < 0.9).map(x => [x, r.rnd() < 0.05 ? 0 : (x === B.DIVINE ? 190 : 5) * lift * (0.97 + r.rnd() * 0.06)]))
    const before = side(1)
    const after = side(r.one([1, 1, 1.02, 1.2, 0.8, 4]))
    if (r.rnd() < 0.5) after[B.DIVINE] = 190 * r.one([1, 1.3, 0.7])
    const gap = Math.round(r.rnd() * r.one([30, 200]) * 60 * MIN)
    const b = B.basketMove(before, after)
    out.push({ k: 'basket', before, after, gap, said: b && [b.items, b.chaos, b.divines, b.divine, b.moved, B.basketSentence(b), B.basketLine(b, N.gapLabel(gap)), B.movePct(b.chaos), B.moveSize(b.divines)] })
  }
  const TYPES = ['NormalStash', 'PremiumStash', 'QuadStash', 'UniqueStash', 'MapStash', 'CurrencyStash', 'DivinationCardStash']
  for (let n = 0; n < 200; n++) {
    const tabs = Array.from({ length: r.upto(12) }, (_, i) => ({ id: `t${i}`, index: i, name: r.one(['~price', '$', 'Dump', 'Ångström', '']), type: r.one(TYPES), colour: r.one([null, '#ff0000']) }))
    const ids = () => ['t0', 't1', 't2', 't5', 't30'].filter(() => r.rnd() < 0.5)
    const list: any = { league: 'L', tabs, fits: { reasonable: ids(), currency: ids(), league: ids() }, sets: [{ name: 'A', ids: ids() }], choice: r.one([null, { template: 'league', ids: [] }, { template: 'custom', ids: ids() }, { template: 'custom', ids: ids(), set: 'A' }, { template: 'custom', ids: ids(), set: 'gone' }]) }
    const start = P.startingPick(list)
    const pick: any = r.one([{ kind: 'template', template: 'currency' }, { kind: 'set', name: 'A' }, { kind: 'set', name: 'zz' }, { kind: 'custom' }])
    const ticked = P.ticksFor(list, pick, start.ticked)
    const q = r.one(['', ' å', 'du', 'zz'])
    out.push({ k: 'tabs', list, start: [start.picked, [...start.ticked].sort()], pick, ticked: [...ticked].sort(), choice: P.choiceOf(pick, ticked, tabs), q, shown: P.KIND_OPTIONS.map(o => P.shownTabs(tabs, q, o.value, ticked).map(t => t.id)) })
  }
  for (const t of [...TYPES, 'Stash', '']) out.push({ k: 'kind', t, said: P.typeLabel(t) })
  save('window', out)
})
