// What Net worth says of your listings, your runs and the dock's number, in today's app.
import { vi } from 'vitest'
import { random, save } from './made'
import type { Random } from './made'

vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), AppConfig: () => ({}) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => null }))
import * as Data from '@/assets/data'

const F = await import('@/web/woke/net-worth/faustus')
const R = await import('@/web/woke/net-worth/runs')
const P = await import('@/web/woke/net-worth/pending')
const PG = await import('@/web/woke/net-worth/pending-glance')
const C = await import('@/web/woke/net-worth/cheapest')
const G = await import('@/web/woke/net-worth/glance')
const U = await import('@/web/woke/net-worth/run-summary')
const T = await import('@/web/woke/net-worth/run-start').catch(() => null)
const { DIVINE_ON, divineOnFrom } = await import('@/web/woke/net-worth/sales')

process.env.TZ = 'Australia/Melbourne'
const MIN = 60_000
const HOUR = 3_600_000
const DAY = 24 * HOUR
const copy = <X>(v: X): X => JSON.parse(JSON.stringify(v ?? null))
const some = <X>(r: Random, l: X[], p = 0.5) => l.filter(() => r.rnd() < p)
const TIP = [[], ['Map is occupied by The Purifier'], [{ description: 'a' }]]
const TYPES: Array<[string, number]> = [['Divine Orb', 5], ['Orb of Fusing', 5], ['The Doctor', 6], ['Ambush Scarab', 5], ['Leather Belt', 3], ['Prismatic Jewel', 3], ['Leather Belt', 9], ['Fireball', 4], ['Empower Support', 4], ['Strand Map', 0], ['Strand Map', 2], ['Map (Tier 16)', 1], ['Blighted Strand Map', 2], ['Sapphire Ring', 2], ['Vaal Regalia', 0], ['Stygian Vise', 1], ['Ancient Wombgift', 0]]
const thing = (r: Random, id: string, at: number): any => {
  const [typeLine, frameType] = r.one(TYPES)
  const name = frameType === 3 || frameType === 9 ? r.one(['Mageblood', 'Headhunter', "Watcher's Eye", 'Foulborn Mageblood', 'Bated Breath']) : frameType === 2 ? r.one(['Doom Loop', 'Foul Trap']) : ''
  return { id, at, name, typeLine: frameType === 2 && r.rnd() < 0.2 ? `Superior ${typeLine}` : typeLine, baseType: r.rnd() < 0.05 ? '' : typeLine.replace('Blighted ', ''), frameType, icon: 'i.png', stack: r.one([1, 1, 1, 5, 20]),
    ...(r.rnd() < 0.4 ? { ilvl: 1 + r.upto(86) } : {}), ...(r.rnd() < 0.2 ? { corrupted: true } : {}), ...(frameType === 4 ? { gemLevel: r.upto(22), quality: r.upto(21) } : {}), ...(typeLine.includes('Map') && r.rnd() < 0.7 ? { mapTier: r.one([14, 16]) } : {}), ...(r.rnd() < 0.15 ? { links: 5 + r.upto(2) } : {}),
    price: { amount: r.one([1, 5, 12.5, 100, 0.5]), currency: r.one(['chaos', 'chaos', 'divine', 'divine', 'exalted', 'zzz']) }, ...(frameType === 2 || frameType === 1 ? { tip: { implicitMods: r.one(TIP) } } : {}), ...(r.rnd() < 0.5 ? { tab: { name: '~price', ...(r.rnd() < 0.7 ? { x: 1, y: 2 } : {}) } } : {}) }
}
const KEYS: Array<[string, string, string]> = [['Divine Orb', 'Divine Orb', 'currency'], ['Chaos Orb', 'Chaos Orb', 'currency'], ['Exalted Orb', 'Exalted Orb', 'currency'], ['Mirror of Kalandra', 'Mirror of Kalandra', 'currency'], ['Ambush Scarab', 'Ambush Scarab', 'fragments'], ['Map (Tier 16)|T16', 'Map (Tier 16) (T16)', 'other'], ['R:Map (Tier 16)|T16', 'Map (Tier 16) (T16, rare)', 'other'], ['R:Drox Map (Tier 16)', 'Drox Map (Tier 16) (rare)', 'other'], ['Strand Map', 'Strand Map', 'other'], ['Mageblood Leather Belt', 'Mageblood', 'gear'], ['Mageblood Leather Belt|4 Flasks', 'Mageblood (4 Flasks)', 'gear'], ['Mageblood Leather Belt|5 Flasks', 'Mageblood (5 Flasks)', 'gear'], ['Headhunter Leather Belt', 'Headhunter', 'gear'], ['The Doctor', 'The Doctor', 'cards'], ['R:Doom Loop Sapphire Ring', 'Doom Loop Sapphire Ring', 'gear'], ['Ángel', 'Ángel', 'other'], ['Nightmare Map', 'Nightmare Map', 'other'], ['Oil Extractor', 'Oil Extractor', 'other']]
const changes = (r: Random, n: number, chaos: number) => some(r, KEYS, n).map(([key, name, cat]) => ({ key, name, icon: `${key}.png`, count: 1 + r.upto(r.one([1, 3, 40])), chaos: r.rnd() * r.one([0.3, 5, chaos]), ...(r.rnd() < 0.85 ? { cat } : {}) }))
const diffOf = (r: Random, at: number): any => ({ at, added: changes(r, 0.3, 900), removed: changes(r, 0.2, 400), netChaos: (r.rnd() - 0.3) * 900, ...(r.rnd() < 0.3 ? { unpricedIn: changes(r, 0.15, 0), unpricedOut: changes(r, 0.1, 0) } : {}) })
const plain = { chaos: 1, divine: 190, exalted: 12 }

it('writes listings, runs and the dock', async () => {
  const out: any[] = []
  const r = random(77)
  Data.useGameData('poe1')
  // ---- listings ----
  for (let n = 0; n < 120; n++) {
    const now = Date.UTC(2026, 9, 1 + r.upto(40), r.upto(24), r.upto(60))
    const rates: any = { ...plain, [DIVINE_ON]: divineOnFrom({ a: { at: now - DAY, divine: 170 } } as any) }
    let doc: any = null
    const reads: any[] = []
    for (let k = 0; k < 4; k++) {
      const at = now - (4 - k) * 7 * HOUR + (r.rnd() < 0.15 ? -9 * DAY : 0)
      const read: any = { at, listings: Array.from({ length: r.upto(14) }, () => { const i = r.upto(20); return thing(r, `l${i}`, at - r.upto(9 * DAY)) }).filter((l, i, a) => a.findIndex(x => x.id === l.id) === i), ...(r.rnd() < 0.4 ? { more: true } : {}) }
      doc = P.mergeRead(doc, 'L', read)
      reads.push({ read: copy(read), doc: copy(doc) })
    }
    const sales = Array.from({ length: r.upto(9) }, () => thing(r, `l${r.upto(22)}`, now - r.upto(8 * DAY)))
    const ninja: any = Object.fromEntries(doc.listings.map((l: any) => [l.id, r.one([null, { chaos: 0 }, { chaos: 5 }, { chaos: 90 }, { chaos: 190, thin: true }, { chaos: 1000 }])]))
    const stale = r.one([0, 1, 3, 7])
    const rows = P.pendingRows(doc, sales, rates, l => ninja[l.id], now, stale)
    const times = Array.from({ length: 9 }, () => now - r.upto(12 * DAY))
    const glance = P.glanceOfPending(doc)
    if (r.rnd() < 0.2) glance.items = glance.items.map(i => [i[0], i[1]])
    const worth = { league: r.one(['L', 'L', 'X']), at: now, items: some(r, doc.listings as any[], 0.6).map(l => [l.id, r.rnd() * 500]) as any }
    const outIds = some(r, doc.listings as any[], 0.15).map(l => l.id)
    let ch: any = null
    const checks: any[] = []
    for (const l of doc.listings) {
      const asked = Array.from({ length: r.upto(11) }, () => ({ chaosEach: r.one([null, 0, 4, 4.99, 5, 5.01, 90, 191]), mine: r.rnd() < 0.2 }))
      const mine = r.one([5, 90, 190])
      const c = C.summarize(l, mine, asked, r.one([3, 11, 400]), r.rnd() < 0.4, now - r.upto(DAY))
      const gem = r.rnd() < 0.3 ? { option: 'Fireball', discriminator: 'alt_x' } : null
      checks.push({ l, mine, asked, total: null, c, can: C.canCheck(l), rough: C.isRough(l), text: C.rankText(c), gem, q: C.cheapestQuery(l, gem) })
      checks.at(-1).total = c.total
      ch = C.withCheck(ch, r.rnd() < 0.05 ? 'X' : 'L', l.id, c)
      if (r.rnd() < 0.5) ch = C.withTarget(ch, 'L', l.id, r.rnd() < 0.2 ? null : { amount: 5, currency: 'chaos', at: now - r.upto(99) })
    }
    out.push({ k: 'listed', now, reads, sales, plain, days: [now - DAY, 170], ninja, stale, rows: copy(rows.map(x => [x.item.id, x.firstAt, x.ageMs, x.stale, x.chaos, x.ninja, x.vs, x.confidence, !!x.thin, P.rowWorth(x), P.ageText(x.ageMs)])), totals: P.pendingTotals(rows), sorted: P.sortPending(rows).map(x => x.item.id),
      times, at: P.listedAt(doc, sales, rates, l => (l.stack * 3), times), glance: copy(glance), worth, outIds, staleN: PG.staleIds(glance, sales, now, stale, new Set(outIds)).length, total: PG.listedTotal(glance, worth as any, sales, r.one([190]), new Set(outIds)), checks, ch: copy(ch) })
  }
  out.push({ k: 'words', ordinals: Array.from({ length: 130 }, (_, i) => C.ordinal(i)), own: F.listingsQuery('A#1'),
    sent: Array.from({ length: 200 }, () => {
      const it = { ...(r.rnd() < 0.8 ? { id: 'item' } : {}), name: r.one(['', 'Mageblood']), typeLine: 'T', ...(r.rnd() < 0.7 ? { baseType: 'B' } : {}), frameType: r.one([0, 3, 4, 5]), icon: 'i', ...(r.rnd() < 0.5 ? { ilvl: 80 } : {}), ...(r.rnd() < 0.3 ? { corrupted: true } : {}), ...(r.rnd() < 0.3 ? { stackSize: 7 } : {}),
        ...(r.rnd() < 0.7 ? { properties: [{ name: 'Level', values: [['20 (Max)', 0]] }, { name: 'Quality', values: [['+20%', 1]] }, ...(r.rnd() < 0.5 ? [{ name: 'Map Tier', values: [[16, 0]] }] : []), { name: 'Odd' }] } : {}), ...(r.rnd() < 0.5 ? { sockets: Array.from({ length: 6 }, () => ({ group: r.one([0, 0, 0, 0, 0, 1]) })) } : {}) }
      const f: any = { id: 'listing', ...(r.rnd() < 0.95 ? { indexedAt: r.one(['2026-10-05T04:03:02Z', '2026-10-05T04:03:02Z', 'x']) } : {}), hasFee: r.rnd() < 0.9, priceAmount: r.one([0, 5, 1.5]), priceCurrency: r.one(['chaos', 'divine', 'no price']), ...(r.rnd() < 0.3 ? { stackSize: 3 } : {}), ...(r.rnd() < 0.5 ? { stash: { name: 'S', x: 1, y: 0 } } : {}), listedItem: it }
      return { f, l: copy(F.toListing(f)) }
    }) })
  // ---- runs ----
  const done: any[] = []
  for (let n = 0; n < 160; n++) {
    const start = Date.UTC(2026, 9, 1 + r.upto(30), r.upto(24), r.upto(60))
    const craft = r.rnd() < 0.2
    let run: any = { ...R.emptyRun(`r${n}`, 'L', r.one(['Strand', 'Strand', ' Boss ', '']), start), ...(craft ? { kind: 'craft' } : {}) }
    const empty = copy(run)
    const points: any[] = []
    const diffs: any[] = []
    let at = start - 3 * HOUR
    for (let k = 0; k < 14; k++) {
      at += 5 * MIN + r.upto(HOUR)
      const d = r.rnd() < 0.1 ? null : diffOf(r, at)
      points.push({ at, chaos: 1000, divine: 190, byCategory: {}, netChaos: d ? d.netChaos : null, ...(r.rnd() < 0.1 ? { counted: 3 } : {}) })
      if (d) diffs.push(d)
    }
    run = R.tallyFrom(run, diffs)
    if (r.rnd() < 0.5) run = R.addToTally(run, diffOf(r, r.one([at - HOUR, at + HOUR])))
    const costs = some(r, KEYS, 0.12).map(([key, name], i) => ({ id: `c${i}`, key: r.rnd() < 0.8 ? key : null, name: r.one([name, 'Kit']), qty: r.one([1, 4, -1]), unitChaos: r.rnd() * 9, ...(r.rnd() < 0.3 ? { bought: 60 } : {}), ...(r.rnd() < 0.5 ? { live: true } : {}) }))
    run.costs = costs
    run.once = r.rnd() < 0.3 ? [{ id: 'o', name: 'Kirac', chaos: r.one([50, -3]) }] : []
    const sales = Array.from({ length: r.upto(16) }, (_, i) => thing(r, `s${i}`, start - 3 * HOUR + r.upto(14 * HOUR)))
    if (r.rnd() < 0.8) run.faustus = { at, listings: Array.from({ length: r.upto(10) }, (_, i) => thing(r, r.one([`s${i}`, `f${i}`]), start - HOUR + r.upto(9 * HOUR))) }
    const ids = [...sales, ...(run.faustus?.listings ?? [])].map((x: any) => x.id)
    if (r.rnd() < 0.5) run.startListings = some(r, ids, 0.2)
    if (r.rnd() < 0.5) run.carriedSales = some(r, ids, 0.2)
    if (r.rnd() < 0.3) run.saleMarks = Object.fromEntries(some(r, ids, 0.3).map(i => [i, r.one([{ before: true }, { before: false }, { collected: true }])]))
    const held = (i: number) => { const t = thing(r, 'h', 0); const [key] = r.one(KEYS); return { id: `h${i}`, key, name: t.name || t.typeLine, icon: '', count: 1 + r.upto(4), unitChaos: r.one([0, 5, 300]), at: start + r.upto(5 * HOUR), tallyAdded: r.upto(3), ...(t.typeLine.includes('Map') && r.rnd() < 0.7 ? { base: r.one(['Strand Map', 'Map (Tier 16)', 'The Purifier Map (Tier 16)', 'Blighted Strand Map']), mapTier: 16 } : {}) } }
    if (r.rnd() < 0.7) run.held = Array.from({ length: r.upto(6) }, (_, i) => held(i))
    if (r.rnd() < 0.4) run.carried = Array.from({ length: r.upto(4) }, (_, i) => held(10 + i))
    if (r.rnd() < 0.3) run.manual = [{ id: 'm', name: 'Thing', count: 2, each: r.one([0.1, 700]), side: r.one(['in', 'out']) }]
    const keys = [...Object.keys(run.tally).map(F.rowKey.tally), ...ids.map(F.rowKey.item), ...(run.held ?? []).map((h: any) => F.rowKey.held(h.id))]
    for (const key of some(r, keys, 0.15)) run = F.setEdit(run, key, r.one([{ out: true }, { count: 2 }, { each: 7.5 }, { count: 0, each: 3 }, { out: true, each: 9 }] as any[]))
    if (r.rnd() < 0.1 && keys.length) run = F.setEdit(run, keys[0], null)
    const stopped = r.rnd() < 0.75
    const now = at + 2 * HOUR
    if (stopped) run.stoppedAt = start + 30 * MIN + r.upto(9 * HOUR)
    const kit: any = Object.fromEntries(KEYS.map(k => [k[1], r.one([null, 0, 4, 11.5])]))
    const relived = R.relive(run, (_k, name) => kit[name] ?? null)
    const rates: any = { ...plain }
    const o = F.outsideTotals(run, sales, rates)
    const maps = r.upto(40)
    const fights = r.one([0, 0, 3])
    const also = r.one([[], ['The Doctor']])
    const t = R.runTotals(run, points, { maps, fights }, now, new Set(also), F.outsideSums(o))
    const old = r.rnd() < 0.3 ? points.slice(8) : points
    const time = r.rnd() < 0.7 ? { map: r.upto(3 * HOUR), play: r.upto(HOUR), hub: r.upto(3 * HOUR), off: r.upto(HOUR) } : undefined
    const row = (x: any) => [x.item.id, x.chaos, x.before, x.collected, x.leftOut, x.edited]
    if (stopped) run.final = { profitChaos: t.profitChaos, maps, ...(fights ? { fights } : {}), perMapChaos: t.perMapChaos, perHourChaos: t.perHourChaos, stashChaos: t.stashChaos, ...(time ? { time } : {}), ...(t.faustusChaos ? { faustusChaos: t.faustusChaos } : {}) }
    const seen = Object.fromEntries(ids.map((i: string) => [i, start - HOUR + r.upto(2 * HOUR)]))
    const rows = R.tallyRows(run)
    const mapRuns = Array.from({ length: r.upto(16) }, (_, i) => ({ key: `m:${i}`, name: r.one(['Strand Map', 'Dunes Map', 'Lair']), areaLevel: 83, enteredAt: start + i * 5 * MIN, leftAt: start + i * 5 * MIN + 4 * MIN, mapMs: r.one([0, 2, 3, 3, 3, 9]) * MIN * (0.7 + r.rnd() * 0.4) | 0, deaths: r.one([0, 0, 1, 2]), npcs: some(r, ['Einhar', 'Niko', 'Einhar'], 0.4) }))
    const fmt = (c: number) => `${Math.round(c)}c`
    const rateTime = r.one(['play', 'hub', 'all'] as const)
    const s = U.summarize({ run, done, maps: mapRuns as any, profitChaos: t.profitChaos, perMapChaos: t.perMapChaos, perHourChaos: t.perHourChaos, costPerMapChaos: t.costPerMapChaos, runs: t.runs, time: time ?? null, rateTime, mapCostKeys: new Set(also), fmt })
    const row2 = (x: any) => x.map((y: any) => [y.key, y.netChaos, y.net])
    out.push({ k: 'run', empty, diffs: copy(diffs), run: copy(run), points, sales, plain, kit, relived: copy(relived.costs), now, maps, fights, also, old: old.length,
      outside: copy({ listed: o.listed.map(row), sold: o.sold.map(row), held: o.held.map(h => [h.item.id, h.left, h.read, h.chaos, h.carried, h.leftOut, h.edited]), sums: [o.heldChaos, o.listedChaos, o.waitingChaos, o.beforeChaos, o.leftOutChaos, o.leftOutCollectedChaos, o.unpriced, o.faustusChaos] }), byKey: [...F.preRunByKey(o)].map(([k, v]) => [k, v.n, v.chaos]),
      totals: copy(t), stash: R.runStash(run, old), top: R.topDrop(run), rows: { used: row2(rows.used), came: row2(rows.came), made: row2(rows.made) }, worth: Object.entries(run.tally as any).map(([k, x]) => R.tallyValue(x as any, run.edits?.[F.rowKey.tally(k)])), left: run.costs.map((c: any) => R.leftOf(c, maps + fights)),
      seen, startIds: F.startListingIds(run.faustus?.listings ?? [], seen, start), over: copy(F.leftOver(run, sales, rates)), gap: T ? copy(T.withGap(run, diffs, at)) : null, rateTime, mapRuns, rated: R.runPerHour(t.profitChaos, t.ms, time, rateTime, craft), time: time ?? null,
      summary: copy({ usual: s.usual, drops: s.drops, avg: s.avgMapMs, med: s.medianMapMs, deaths: s.deaths, spent: s.spentChaos, ret: s.returnPerChaos, on: s.spentOn, tips: s.tips }), shown: [R.shownMaps(run, 5), R.shownFights(run, { fights: 1 })], doneN: done.length })
    if (stopped) done.unshift(copy(run))
  }
  const cmp = (['play', 'hub', 'all'] as const).flatMap(t => [false, true].map(by => ({ t, by, rows: R.compareRows(done, t, by), sorts: (['new', 'maps', 'profit', 'perMap', 'perHour', 'cost', 'noTop'] as const).map(b => R.sortCompare(R.compareRows(done, t, by), b).map(x => x.id)) })))
  out.push({ k: 'past', done: copy(done), cmp: copy(cmp), clean: copy(R.cleanDoc({ live: { id: 1 }, done: [...done, { id: 'x' }] })).done.length, special: ['Map', 'Map (Tier 16)', 'Map (Tier 16) (T16, rare)', 'Map (T16)', 'Blighted Map (Tier 3) (magic)', 'Nightmare Map', 'Valdo Map', 'Drox Map (Tier 16) (rare)', 'Mapmaker', 'Strand Map (x)', 'Treasure Maps'].map(x => [x, R.isSpecialMap(x), R.isMapCostItem(x, undefined)]),
    labels: [[0, 0], [1, 0], [4, 2], [0, 1], [1, 1]].map(([m, f]) => [m, f, R.countLabel(m, f), R.unitOf(m, f)]) })
  // ---- the dock ----
  for (let n = 0; n < 300; n++) {
    const at = Date.UTC(2026, r.upto(12), 1 + r.upto(28), r.upto(24))
    const day = (d: number) => { const x = new Date(at - d * DAY); return `${x.getFullYear()}-${String(x.getMonth() + 1).padStart(2, '0')}-${String(x.getDate()).padStart(2, '0')}` }
    const from = r.one([undefined, null, 'x', '', day(0), day(1), day(2), day(3), day(6), day(7), day(40)])
    const num = () => r.one([null, 0, 0.04, -0.3, 35, -35.4, 189.9, 190, 1000.5, -4000])
    const g: any = { league: 'L', at, chaos: num() ?? 0, netChaos: num(), divine: r.one([null, 0, 190]), perHourChaos: num(), todayChaos: num(), ...(from != null ? { todayFrom: from } : {}) }
    const now = at + r.one([0, 5 * HOUR, 30 * HOUR])
    out.push({ k: 'dock', g, now, since: G.sinceLabel(from, at), shown: G.GLANCE_SHOWS.map(s => [G.glanceText(g, s, now), G.glanceLabel(g, s, now), G.nextShows(s, 1), G.nextShows(s, -1)]) })
  }
  save('runs', out)
})
