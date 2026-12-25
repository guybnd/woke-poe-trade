// What Net worth keeps and shows after a read, in today's app: history, the
// chart's points, price moves, per hour from the log, sales, and PoE 2's syncs.
import fs from 'fs'
import { vi } from 'vitest'
import { AREAS_JSON, madeLog } from '../sessions/made'
import { random, save } from './made'
import type { Random } from './made'

vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), AppConfig: () => ({}) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => null }))
import * as Data from '@/assets/data'
import { Poe2Areas } from '@/assets/data/poe2/areas'
import { poe2AreaRules } from '@/web/woke/poe2/area-rules'
import { poe2LogEvent } from '@/web/woke/poe2/client-log'
import { useAreaRules } from '@/web/woke/shared/area-rules'
import { useLogReader } from '@/web/woke/campaign/log-parse'
import { setAreaSkip } from '@/web/woke/shared/map-areas'
import { isSkippedArea, knownAreaName } from '@/web/woke/shared/skip-areas'
import { classify, resolveSpends } from '@/web/woke/shared/spend'

const V = await import('@/web/woke/net-worth/valuation')
const L = await import('@/web/woke/net-worth/ledger')
const I = await import('@/web/woke/net-worth/inflation')
const P = await import('@/web/woke/net-worth/play-time')
const S = await import('@/web/woke/net-worth/sales')
const { DIVINE_ON, divineOnFrom } = S
const Q = await import('@/web/woke/net-worth/poe2-ledger')
const Y = await import('@/web/woke/net-worth/poe2-stash')

process.env.TZ = 'Australia/Melbourne'
const HOUR = 3_600_000
const DAY = 24 * HOUR
const CATS = ['currency', 'fragments', 'cards', 'gear', 'other'] as const
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v ?? null))
const NAMES = ['Divine Orb', 'Chaos Orb', 'Exalted Orb', 'Mageblood', 'The Doctor', 'Orb of Fusing', "Maven's Writ", 'Ángel', 'apple', 'Zed 6L']
const cats = (r: Random, total: number) => { const w = CATS.map(() => r.rnd()); const s = w.reduce((a, b) => a + b); return Object.fromEntries(CATS.map((c, i) => [c, total * w[i] / s])) as any }
const change = (r: Random, sign: number) => ({ key: r.one(NAMES), name: r.one(NAMES), icon: '', count: 1 + r.upto(r.one([1, 5, 500])), chaos: r.rnd() * r.one([0, 1, 50, 5000]), cat: r.one(CATS), ...(r.rnd() < 0.2 ? { tip: 'Tip' } : {}), sign })
const lines = (r: Random, n: number, sign: number) => Array.from({ length: n }, () => { const c: any = change(r, sign); delete c.sign; return c }).sort((a, b) => b.chaos - a.chaos)
const graph = (r: Random) => { const n = r.one([0, 2, 6, 7, 7, 7]); let v = 0; return Array.from({ length: n }, (_, i) => { v += (r.rnd() - 0.6) * r.one([5, 20, 60]); return i && r.rnd() < 0.12 ? null : i ? Math.max(-100, v) : 0 }) }

it('writes the rules', async () => {
  const out: any[] = []
  const r = random(21)
  // ---- history and ledger, read after read ----
  for (let n = 0; n < 24; n++) {
    let at = Date.UTC(2026, 9, 1 + r.upto(30), r.upto(24), r.upto(60))
    let h = V.emptyHistory()
    let points: any[] = []
    let diffs: any[] = []
    let gains: any[] = []
    let chaos = 1000 + r.rnd() * 50_000
    let divine = 150 + r.rnd() * 100
    let bump = 0
    const steps: any[] = []
    for (let k = 0; k < 32; k++) {
      const since = h.countedReadAt
      at += Math.round(r.one([4 * 60_000, 20 * 60_000, HOUR, 5 * HOUR, 30 * HOUR]) * (0.5 + r.rnd()))
      divine *= 0.95 + r.rnd() / 10
      const rate = r.rnd() < 0.1 ? null : divine
      const net = (r.rnd() - 0.4) * r.one([50, 500, 5000])
      if (r.rnd() < 0.12) bump = bump ? 0 : chaos * r.one([0.3, 0.6, 1.4, -0.4])
      if (r.rnd() < 0.3) bump *= r.one([0.4, 0.8, 1.1])
      chaos = Math.max(1, chaos + net)
      const v: any = { chaos: Math.max(0, chaos + bump), byCategory: cats(r, Math.max(0, chaos + bump)) }
      const had = copy(h)
      h = V.recordRead(h, v, rate, at)
      const diff: any = r.rnd() < 0.1 ? null : { at, added: lines(r, r.upto(12), 1), removed: lines(r, r.upto(12), -1), netChaos: r.rnd() < 0.15 ? -(12 + r.upto(40)) * divine : net, cashChaos: (r.rnd() < 0.5 ? -(12 + r.upto(40)) : 0.1) * divine }
      const step: any = { at, rate, v, diff, since }
      if (diff) {
        h = { ...h, lastDiff: diff }
        const g = V.gainOf(diff, since, rate, classify(diff, rate ?? V.lastDivine(had)))
        gains = V.addGain(gains, g)
        step.gain = copy(g)
      } else if (k) {
        const prev = had.today.points.at(-1)?.chaos ?? null
        step.prev = prev
        h = V.withTabShift(h, prev, v.chaos, rate, at)
      }
      const listed = r.rnd() < 0.3 ? r.rnd() * 900 : undefined
      step.listed = listed ?? null
      const added = L.addPoint(points, { at, chaos: v.chaos, divine: rate, byCategory: v.byCategory, netChaos: diff?.netChaos ?? null, top: L.topChanges(diff), ...(listed ? { listed } : {}) })
      // store.ts withSpends, word for word.
      const share = resolveSpends(gains)
      const round1 = (x: number) => Math.round(x * 10) / 10
      points = added.map(p => {
        const s = share.get(p.at)
        if (!s) return p
        const next = { ...p }
        delete next.counted
        delete next.spent
        if (p.netChaos != null && round1(s.counted) !== p.netChaos) next.counted = round1(s.counted)
        if (s.spent) next.spent = round1(s.spent)
        return next
      })
      if (diff) diffs = L.keepDiff(diffs, diff)
      step.lastDivine = V.lastDivine(h)
      step.since = V.sinceDayOf(h, at)
      step.sinceAt = since
      step.day = V.sinceYesterday(h, v.chaos, rate, at)
      const day = step.since
      step.today = [false, true].map(w => I.todayOf(step.day, points, day ? h.days[day].at : null, at, rate, w))
      steps.push(step)
    }
    const now = at + r.upto(3 * HOUR)
    const runs = points.slice(5, 20).filter(() => r.rnd() < 0.5).map((p, i) => ({ name: `Map ${i}`, enteredAt: p.at - r.upto(2 * HOUR), mapMs: r.upto(20 * 60_000) })).sort((a, b) => a.enteredAt - b.enteredAt)
    vi.useFakeTimers({ toFake: ['Date'], now })
    const series = (['3h', '24h', '7d', 'league'] as const).map(g => L.seriesFor(points, h.days, g, now, divine))
    const goals = [0.5, 1, 1.1, 5].map(k => (series[3].at(-1)?.div ?? 0) * k)
    out.push({ k: 'reads', steps, now, divine, history: copy(h), points: copy(points), diffs: copy(diffs), gains: copy(gains), glitches: [...L.priceGlitches(points)], clean: copy(L.unglitched(points)), series, goals: goals.map(g => [g, L.goalEta(series[3], g)]),
      moves: [...I.inflationByRead(points)], runs, start: points[8].at, byRuns: copy(L.groupByRuns(diffs, runs, points[8].at)), byRead: copy(L.groupByRefresh(diffs, 4)), card: L.topCardChanges(diffs.at(-1), ['Divine Orb']) })
    vi.useRealTimers()
  }
  // ---- prices moving, and the table ----
  for (let n = 0; n < 300; n++) {
    const ls: any[] = Array.from({ length: 1 + r.upto(30) }, (_, i) => ({ key: `k${i}`, name: r.one(NAMES), icon: '', count: 1, chaos: r.rnd() * r.one([10, 300, 9000]), category: r.one(CATS), tabIds: [`t${r.upto(4)}`, 't9'], graph: r.rnd() < 0.1 ? undefined : graph(r), ...(r.rnd() < 0.1 ? { mine: true } : {}), ...(r.rnd() < 0.1 ? { heldSince: 5, heldKind: 'spike' } : {}) }))
    const by = new Map(ls.map(l => [l.key, l]))
    const f = { cat: r.one(['all', ...CATS]), tabs: r.one([[], ['t1'], ['t1', 't3'], ['t9']]), query: r.one(['', ' orb ', 'MAGE', 'zz']), minChaos: r.one([0, 20, 500]) }
    const divine = r.one([null, 0, 180])
    const last = Date.UTC(2026, 10, 5)
    const s = r.one([null, { lastReadAt: null, error: null }, { lastReadAt: last - r.upto(20) * 60_000, error: r.one([null, {}, { retryAt: last + r.upto(9) * 60_000 }]) }])
    out.push({ k: 'lines', lines: ls, f, divine, d1: ls.map(l => L.change24h(l.graph)), d7: ls.map(l => L.change7d(l.graph)), moves: L.priceMoves(ls, k => L.change24h(by.get(k)!.graph)).map(m => [m.key, m.change, m.valueChaos]),
      sell: L.worthSelling(ls, L.sellMinChaos(divine)).map(x => [x.key, x.d1, x.d7, x.lostChaos]), kept: L.filterLines(ls, f as any).map((l: any) => l.key), s, now: last, wait: L.refreshWaitMs(s as any, last) })
  }
  // ---- per hour ----
  const areas = new Poe2Areas(JSON.parse(fs.readFileSync(AREAS_JSON, 'utf-8')))
  for (const poe2 of [false, true]) {
    Data.useGameData(poe2 ? 'poe2' : 'poe1')
    useLogReader(poe2 ? poe2LogEvent : null)
    useAreaRules(poe2 ? poe2AreaRules(areas) : null)
    setAreaSkip((id) => isSkippedArea(knownAreaName(id)))
    for (let n = 0; n < 24; n++) {
      const log = madeLog(r, poe2, 10 + r.upto(60))
      const { lineTime } = await import('@/web/woke/campaign/log-tail')
      const first = log.map(lineTime).find(x => x != null)!
      const end = log.map(lineTime).filter(x => x != null).at(-1)!
      const from = first - r.upto(HOUR)
      let m = P.emptyMarks(from)
      const cuts = [r.upto(log.length), r.upto(log.length)].sort((a, b) => a - b)
      m = P.feedMarks(m, log.slice(0, cuts[0]))
      m = P.feedMarks(m, log.slice(cuts[0], cuts[1]))
      m = P.feedMarks(m, log.slice(cuts[1]))
      const now = end + r.upto(r.one([1, 3])) * HOUR + r.upto(HOUR)
      const marks = P.marksUntil(m, now)
      const reads = Array.from({ length: 3 + r.upto(30) }, () => first - HOUR + r.upto(now - first + HOUR)).sort((a, b) => a - b).map(at => ({ at, netChaos: r.rnd() < 0.1 ? null : (r.rnd() - 0.3) * 900 }))
      const rates = (['play', 'hub', 'all'] as const).map(t => {
        const x = P.playRates(reads, marks, now, n % 9 !== 0, t !== 'play', m.maps, t === 'all')
        return { t, x, tips: (['1h', '2h', '3h', 'today'] as const).map(w => P.rateTip(w, x[w], x.fromLog, c => `${Math.round(c)}`, t !== 'play', t === 'all')), share: reads.slice(1).map((p, i) => P.countedShare(marks, true, t)(reads[i].at, p.at)) }
      })
      const cut = first + r.upto(Math.max(1, end - first))
      const t = P.trimMarks(m, cut)
      out.push({ k: 'hours', poe2, log, from, now, reads, marks, maps: m.maps, fights: m.fights, fromLog: n % 9 !== 0, rates, cut, trimmed: [t.marks, t.maps, t.fights], logFrom: P.marksFrom(now, reads.map(p => p.at)), spans: rates[0].x.today.mapMs, short: [P.shortSpan(rates[0].x.today.mapMs), P.span(rates[0].x.today.mapMs), P.shortSpan(rates[0].x.today.mapMs / 100)] })
    }
  }
  // ---- sales ----
  Data.useGameData('poe1')
  const TYPES = ['Strand Map', 'Map (Tier 16)', 'Waystone (Tier 15)', 'Contract: Bunker', 'Rare Blueprint: Vault', 'Mapmaker', 'Ambush Scarab', "The Maven's Writ", 'Mortal Hope', 'Key to Decay', 'Timeless Jewel', 'Divine Orb', 'Sapphire Ring', 'Fireball', 'The Doctor', 'Blighted Strand Map', 'Leather Belt', 'Breachstone', 'Splinters', 'Contracted', "Precursor Tablet of x", 'Beachhead Map', 'Mageblood', 'Heavy Belt', 'Ancient Wombgift']
  const sale = (now: number, i: number): any => {
    const frameType = r.one([0, 1, 2, 2, 3, 3, 4, 5, 6, 9, 10, 8])
    const typeLine = r.one(TYPES)
    return { id: `s${i}`, at: now - r.upto(40 * DAY) + r.upto(3) * 60_000, name: frameType === 3 ? r.one(['Mageblood', 'Headhunter', 'Ángel', '']) : frameType === 2 ? 'Doom Loop' : '', typeLine, baseType: r.rnd() < 0.1 ? '' : typeLine.replace('Blighted ', ''), frameType, icon: '', stack: r.one([1, 1, 1, 5, 40]),
      ...(r.rnd() < 0.5 ? { ilvl: r.upto(87) } : {}), ...(r.rnd() < 0.2 ? { corrupted: true } : {}), ...(frameType === 4 ? { gemLevel: r.upto(22), quality: r.upto(21) } : {}), ...(r.rnd() < 0.15 ? { mapTier: 1 + r.upto(17) } : {}), ...(r.rnd() < 0.2 ? { links: 5 + r.upto(2) } : {}),
      price: { amount: r.one([1, 5, 12.5, 100, 0.5]), currency: r.one(['chaos', 'divine', 'divine', 'exalted', 'mirror', 'zzz']) },
      ...(r.rnd() < 0.3 ? { tip: { implicitMods: ['Map is occupied by The Purifier', { description: 'x' }], explicitMods: r.one([[], ['Leftmost 4 Magic Utility Flasks constantly apply their Flask Effects to you'], ['a', { no: 1 }]]) } } : {}) }
  }
  for (let n = 0; n < 80; n++) {
    const now = Date.UTC(2026, 9, 1 + r.upto(40), r.upto(24), r.upto(60))
    const list = Array.from({ length: r.upto(50) }, (_, i) => sale(now, i)).sort((a, b) => b.at - a.at)
    const days = Object.fromEntries(Array.from({ length: r.upto(9) }, (_, i) => [`d${i}`, { at: now - r.upto(40 * DAY), divine: r.one([null, 0, 170, 200, 233]) }]))
    const plain = { chaos: 1, divine: 190, exalted: 12, ...(r.rnd() < 0.5 ? { mirror: 90_000 } : {}) }
    const rates: any = { ...plain, [DIVINE_ON]: divineOnFrom(days) }
    const ninja = Object.fromEntries(list.map(s => [s.id, r.one([null, 0, 10, 190, 1000])]))
    const market = (s: any) => S.versusMarket(S.saleChaos({ price: s.price }, rates), ninja[s.id], s.stack)
    const range = r.one(['today', '7d', '30d', 'league'] as const)
    const kept = S.inRange(list, range, now)
    const w = [r.one([null, now - 9 * DAY]), now - r.upto(20) * DAY] as const
    const read = lines(r, 4, 1).map(l => ({ ...l, dir: 'add' })).concat(list.filter(() => r.rnd() < 0.3).map(s => ({ key: S.saleKey(s), name: '', icon: '', count: s.stack + r.upto(3), chaos: 100, dir: 'remove' })))
    out.push({ k: 'sales', now, list, days: Object.values(days), plain, ninja, range, kept: kept.map(s => s.id), totals: S.totals(kept, rates), kinds: S.byType(kept, rates).map(x => [x.id, x.label, x.chaos, x.count, x.unpriced, x.share, x.best?.id ?? null, x.bestChaos]),
      words: list.map(s => [S.saleType(s), S.saleName(s), S.saleBaseName(s), S.saleFact(s), S.saleMods(s), S.saleKey(s), S.saleChaos(s, rates), S.saleChaos({ price: s.price }, rates), market(s), S.marketText(market(s))]),
      sorts: (['item', 'price', 'value', 'market', 'when'] as const).flatMap(key => (['asc', 'desc'] as const).map(dir => [key, dir, S.sortSales(list, { key, dir }, rates, market).map(s => s.id)])),
      next: S.nextSaleSort({ key: 'item', dir: 'asc' }, r.one(['item', 'price'] as const)), days2: S.perDay(kept, rates, S.rangeStart(range, now), now), w, between: S.salesInWindow(list, w[0], w[1]).map(s => s.id), read, left: S.withoutSold(read as any, list) })
  }
  // ---- PoE 2's syncs ----
  Data.useGameData('poe2')
  const ART = ['2DItems/Currency/Runes/StrengthRune', '2DItems/Currency/SoulCores/SoulCoreX', '2DItems/Currency/Essence/Greed', '2DItems/Maps/PrecursorTabletA', '2DItems/Currency/Abyss/Bone', '2DItems/Currency/Expedition/x', '2DItems/Currency/Breach/Splinter', '2DItems/Currency/DistilledIre', '2DItems/Currency/Ritual/OmenX', '2DItems/Relics/SanctumR', '2DItems/Currency/CurrencyChaos', '2DItems/Rings/Ring1', '']
  const icon = (f: string) => f ? `https://web.poecdn.com/gen/image/${Buffer.from(JSON.stringify([25, 14, { f, scale: 1 }])).toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')}/abc/x.png` : r.one(['', 'https://web.poecdn.com/x.png'])
  for (let n = 0; n < 24; n++) {
    let at = Date.UTC(2026, 9, 1 + r.upto(30), r.upto(24))
    let points: any[] = []
    const pool = Array.from({ length: 25 }, (_, i) => ({ frameType: r.one([0, 1, 2, 3, 4, 5, 5, 5, 6]), typeLine: `${r.one(NAMES)} ${i}`, name: r.rnd() < 0.3 ? r.one(NAMES) : '', icon: icon(r.one(ART)), category: r.one([undefined, 'currency', 'currency', 'weapon', 'jewel', 'gem', 'map', 'card', 'sanctum.relic', 'odd']) }))
    const steps: any[] = []
    let divine = 100
    let exalt = 2
    for (let k = 0; k < 8; k++) {
      at += Math.round(r.one([HOUR, 5 * HOUR, 20 * HOUR]) * (0.5 + r.rnd()))
      divine *= 0.9 + r.rnd() / 4
      exalt *= 0.9 + r.rnd() / 4
      const items: any[] = Array.from({ length: r.upto(40) }, (_, i) => { const p = r.upto(pool.length); return { ...pool[p], baseType: '', id: `i${p}-${i % 7}`, stack: r.one([0, 1, 1, 20]), tab: r.one(['~price', 'Sell', 'Ångstrom', '']), x: r.upto(12), y: r.upto(12), ask: r.rnd() < 0.5 ? null : { amount: 5, currency: 'exalted' }, indexed: r.rnd() < 0.2 ? 0 : at - r.upto(DAY), readAt: at - 1000, ...(pool[p].category ? {} : { category: undefined }) } })
      const price: any = Object.fromEntries(pool.map(p => [p.typeLine, r.rnd() < 0.2 ? null : { chaos: r.rnd() < 0.05 ? 0 : r.rnd() * r.one([1, 50, 2000]), ...(r.rnd() < 0.5 ? { graph: graph(r) } : {}) }]))
      const keys = [...new Set(items.map(Q.lineKey))]
      const mine = Object.fromEntries(keys.filter(() => r.rnd() < 0.08).map(x => [x, r.one([0, 3, 80, -1])]))
      const ignored = keys.filter(() => r.rnd() < 0.08)
      const status: any = { league: 'L', readAt: at, running: r.rnd() < 0.2, phase: r.one([null, 'listing', 'reading']), progress: r.one([null, { done: 4, total: 9 }]), waiting: r.one([0, 0, 1200]), unseen: r.one([0, 0, 1500]), error: r.one([null, null, { kind: 'failed', message: 'x' }]), excluded: r.one([[], ['gem'], ['gem', 'card']]), nextSyncAt: r.one([null, at + 90_000, at - 5]), resumeAt: r.one([null, at + 210_500]), ...(r.rnd() < 0.8 ? { readOnce: r.one([null, [], [], ['gem']]) } : {}) }
      const l = Q.poe2Ledger(items, i => price[i.typeLine], { mine, ignored })
      const rate = r.rnd() < 0.1 ? null : divine
      const scope = Y.scopeOf(status)
      const p: any = Q.pointOf(at, l, rate, scope, r.rnd() < 0.1 ? null : exalt)
      const ex = p.exalt ?? null
      const before = points.filter(x => x.at < at).at(-1)
      if (before) { const s = Q.splitFrom(before, p); p.gain = s?.gain ?? null; p.held = s?.held ?? null }
      const start = at - r.one([HOUR, DAY, 3 * DAY])
      const now = Q.pointOf(at + 5, l, null, scope)
      const today = Q.gainToday(points, now, start)
      points = [...points, copy(p)]
      // As main keeps them: only the two newest with their counts. Older versions kept less.
      points = points.map((x, i) => { if (i < points.length - 2) { const y = { ...x }; for (const f of ['counts', 'units', 'own', 'out']) delete y[f]; return y } return x })
      if (r.rnd() < 0.08) { const y = points.at(-1); delete y.held; delete y.gain; if (r.rnd() < 0.5) delete y.units }
      const kept = copy(points)
      steps.push({ at, status: { ...status, items: copy(items) }, price: copy(price), mine, ignored, rate, ex, start,
        lines: l.lines.map(x => [x.key, x.name, x.icon, x.category, x.count, x.unitChaos, x.chaos, x.tabs, x.frame, x.graph ?? null, !!x.mine, x.ninjaChaos ?? null, x.state ?? null]), first: [...l.first.values()].map(i => items.indexOf(i)),
        sums: [l.chaos, l.unpriced, l.ignored, l.byKind], kinds: l.kinds.map(x => [x.kind, x.chaos, x.icon]), tabs: l.tabs.map(t => [t.name, t.count, t.chaos]), point: copy(p), today, points: kept,
        series: Q.seriesOf(points, divine), reads: Q.readPointsOf(points), moves: (['div', 'ex', 'chaos'] as const).map(u => Q.movePointsOf(points, u, u === 'div' ? divine : u === 'ex' ? exalt : null)), divine, exalt, since: Q.sinceLastSync(points, l, at),
        words: [Y.syncLine(status), Y.resumeLine(status, at), Y.restLine({ ...status, items }), Y.syncNowLabel(status.nextSyncAt, at), Y.excludedLine(status.excluded, { gem: 'Gems' })], listed: copy(Y.listedRead({ ...status, items })) })
    }
    out.push({ k: 'poe2', steps })
  }
  save('rules', out)
})
