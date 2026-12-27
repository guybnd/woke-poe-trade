// Every file today's Net worth leaves in PoE 2, sync after sync, with your own
// prices, left-out items, sales, listings and left-out kinds in between: for
// the feature (crates/net-worth/src/feature/two.rs). The chart's file goes
// through main's own code; some leagues begin with one from an older version.
import { nextTick, reactive, ref } from 'vue'
import { vi } from 'vitest'
import * as Data from '@/assets/data'
import { addPoint, cleanPoint, readHistory } from '../../../../main/src/woke/personal/poe2-stash-history'
import { download, next, random, save } from './made'

process.env.TZ = 'Australia/Melbourne'
const copy = <X>(v: X): X => JSON.parse(JSON.stringify(v ?? null))
const world = vi.hoisted(() => ({ updatedAt: null as any, rate: null as any, app: { leagueId: '', woke: {}, widgets: [] } as any, hear: [] as Array<(e: any) => void> }))
let prices: any = []
let docs: Record<string, any> = {}
let history: string | null = null
let reply: any = null
let sales: any[] = []
let asked = 0
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({
  updatedAt: world.updatedAt, xchgRate: world.rate, queuePricesFetch: () => {},
  findPriceByQuery: (q: any) => { const f = blob.findRow(prices, q); return f && { ...f.info, slug: f.slug, url: `https://poe.ninja/poe2/economy/l/${f.slug}/x` } },
  findPricesByName: (ns: string, name: string) => blob.findVariants(prices, ns, name)
}) }))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { onEvent: (_: string, f: any) => { world.hear.push(f); return { abort () {} } } }, Host: { isElectron: true, sendEvent () {} } }))
vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), AppConfig: () => world.app }))
vi.mock('@/web/woke/ui/layer', () => ({ toast: (t: string) => { throw new Error(t) } }))
vi.mock('@/web/woke/market/hook', () => ({ lastWokePrices: () => ({ leagueId: world.app.leagueId, chunks: prices, at: 1 }) }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => () => null }))
// As main answers: the kinds left out are dropped from what a sync read.
const shown = () => ({ ...copy(reply), items: reply.items.filter((i: any) => !reply.excluded.includes(i.category)) })
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async (op: string, a: any) => {
  asked++
  if (op === 'doc-get' || op === 'doc-get-strict') return copy(docs[`${a.collection}/${a.key}`])
  if (op === 'doc-put') { docs[`${a.collection}/${a.key}`] = copy(a.value); return true }
  if (op === 'poe2-stash') return shown()
  if (op === 'poe2-sync-exclusions') { if (a.exclude) reply.excluded = a.exclude; return { excluded: reply.excluded, options: [] } }
  if (op === 'poe2-stash-history') {
    const h = readHistory(history && JSON.parse(history), a.league)
    const p = a.point === undefined ? null : cleanPoint(copy(a.point))
    if (!p) return h
    history = JSON.stringify(addPoint(h, p))
    return JSON.parse(history)
  }
  if (op === 'trade-history') return { league: a.league, readAt: 1, sales: copy(sales), error: null }
  if (op === 'game-log-range') return { path: 'Client.txt', lines: [] }
  throw new Error(`nobody asked for ${op}`)
} }))
world.updatedAt = ref(null)
world.rate = ref(undefined)
const { activeGame } = await import('@/web/woke/game')
const blob = await import('@/web/background/price-blob')
const U = await import('@/web/woke/ui/small-unit')
const T = await import('@/web/woke/net-worth/poe2-stash-store')
const L = await import('@/web/woke/net-worth/poe2-ledger-store')
const S = await import('@/web/woke/net-worth/sales-store')
const P = await import('@/web/woke/net-worth/pending-store')
const { pendingRows, pendingTotals } = await import('@/web/woke/net-worth/pending')
const { totals } = await import('@/web/woke/net-worth/sales')
const O = await import('@/web/woke/net-worth/line-out-store')

const MIN = 60_000
const settle = async () => { for (let was = -1; was !== asked;) { was = asked; for (let i = 0; i < 20; i++) { await nextTick(); await new Promise(resolve => setTimeout(resolve, 1)) } } }
const KINDS = ['currency', 'gem', 'jewel', 'map', 'accessory']

it('writes what leagues of syncs leave', async () => {
  Data.useGameData('poe2')
  activeGame.value = 'poe2'
  await Data.init()
  await S.loadPoe2SaleTags()
  const r = random(97)
  const out: unknown[] = []
  for (let n = 0; n < 20; n++) {
    const league = `T${n}`
    let now = Date.UTC(2026, 11, 3 + r.upto(15), r.upto(24), r.upto(60))
    const begun = now
    const config: any = reactive({ wmType: 'woke-net-worth', wmId: 1, ...(r.rnd() < 0.3 ? { poe2Prices: { Old: { x: 5 } }, poe2Ignored: { Old: ['y'] } } : {}) })
    world.app = { leagueId: league, woke: { game: 'poe2' }, widgets: [config] }
    const settings = copy(world.app)
    docs = {}
    history = null
    // Three kinds of league that aren't new: a file from the first version, a long one with odd points, and listings kept from before.
    const old = n % 4
    if (old === 1) history = JSON.stringify({ version: 1, league, points: [5, 3, 1].map(h => ({ at: now - h * 60 * MIN, chaos: 900 + h, byKind: { Currency: 900 + h }, ...(h < 5 ? { counts: { 'Divine Orb': h } } : {}) })) })
    if (old === 2) history = JSON.stringify({ version: 1, league, points: [{ at: 'x' }, null, { at: now - 50 * MIN, chaos: -1, byKind: {} }, ...Array.from({ length: 1502 }, (_, i) => ({ at: now - (1600 - i) * 60 * MIN, chaos: 100 + i, divine: 15, byKind: { Currency: 100 + i, bad: 'x' }, gain: i ? 1 : null, held: i % 3 ? { was: 5, now: 6 } : null, scope: '' }))] })
    if (old === 3) {
      docs[`net-worth-poe2/${league}-pending`] = { league, readAt: now - 90 * MIN, firstSeen: { i1: now - 9000 * MIN, gone: 5 }, listings: [{ id: 'gone', at: 5, name: '', typeLine: 'Divine Orb', baseType: 'Divine Orb', frameType: 5, icon: '', stack: 1, price: { amount: 1, currency: 'exalted' } }] }
      // Left out in PoE 1's folder, where PoE 2's were until 1.330.26.
      docs[`net-worth/line-out:${league}`] = { league, sale: ['s0'], listed: ['i2'] }
    }
    const first = { docs: copy(docs), history: history && JSON.parse(history) }
    const usual = new Map<string, number>()
    let tabs: any = null
    let ids = 0
    reply = null
    sales = []
    world.updatedAt.value = null
    vi.useFakeTimers({ toFake: ['Date'], now })
    const id = ref<string | null>(league)
    const ledger = L.usePoe2Ledger(config, id, ref(true))
    const steps: unknown[] = []
    for (let k = 0; k < 6; k++) {
      now += r.one([15, 61, 90, 400, 1500]) * MIN
      vi.setSystemTime(now)
      tabs = next(r, true, tabs)
      const keep: any[] = []
      tabs.forEach((t: any) => t.items.forEach((i: any, at: number) => {
        i.id ??= `i${ids++}`
        i.category ??= r.one(KINDS)
        if (i.ask === undefined || r.rnd() < 0.15) i.ask = r.rnd() < 0.4 ? { amount: r.one([1, 3, 40]), currency: r.one(['exalted', 'divine', 'chaos', 'regal', 'annul', 'unheard-of']) } : null
        i.indexed ??= r.rnd() < 0.8 ? now - r.upto(9000) * MIN : 0
        const { frame, ...rest } = i
        keep.push({ ...rest, frameType: frame, tab: t.name, x: at % 12, y: Math.floor(at / 12), readAt: now })
      }))
      // What was listed and went, sold.
      const before: any[] = reply?.items ?? []
      for (const i of before) if (i.ask && !keep.some(x => x.id === i.id) && r.rnd() < 0.7) sales.unshift({ id: `s${sales.length}`, at: now - r.upto(10) * MIN, name: i.name, typeLine: i.typeLine, baseType: i.baseType, frameType: i.frameType, icon: i.icon, stack: i.stack, price: i.ask })
      const excluded = reply?.excluded ?? []
      const waiting = r.rnd() < 0.2 ? 3 : 0
      reply = { league, items: keep, listedAt: now, listed: keep.length, readAt: now, running: false, phase: null, progress: null, waiting, unseen: 0, error: null, excluded, nextSyncAt: null, resumeAt: null, ...(r.rnd() < 0.85 ? { readOnce: waiting ? null : [...excluded] } : {}) }
      // Always with a price for a divine: without one no orb has one in the native app (`Worth`), on purpose.
      let text = ''
      while (!/"Divine Orb","chaos":[1-9]/.test(text)) text = download(r, true, r.one([3, 7]), usual)
      prices = blob.splitJsonBlob(text)
      const rate = (name: string) => blob.findRow(prices, { ns: 'ITEM', name, variant: undefined })?.info.chaos
      const d = rate('Divine Orb')
      world.rate.value = d != null && d >= 1 ? d : undefined
      U.setExaltRate(rate('Exalted Orb'))
      world.updatedAt.value = now
      if (k === 0) await Promise.all([T.loadPoe2Stash(league), S.loadSales(league), P.loadPending(league), O.loadLineOut(league)])
      else {
        for (const f of world.hear) { f({ topic: 'trade-history', data: { league, readAt: now, sales: copy(sales), error: null } }); f({ topic: 'poe2-stash', data: shown() }) }
      }
      await settle()
      const sees = () => {
        const l = ledger.ledger.value
        const rows = pendingRows(P.pendingDoc.value, S.sales.value, S.rates.value, S.ninjaPriced, now)
        const gone = O.outIdsOf(O.lineOutDoc.value, league, 'listed')
        const sold = O.outIdsOf(O.lineOutDoc.value, league, 'sale')
        const { divine, exalted, chaos, regal, annul } = S.rates.value as any
        return { chaos: l.chaos, unpriced: l.unpriced, ignored: l.ignored, lines: l.lines.map((x: any) => [x.key, x.count, x.chaos]), rows: rows.map(x => [x.item.id, x.firstAt, x.chaos, x.stale]), listed: pendingTotals(rows.filter(x => !gone.has(x.item.id))), sold: totals(S.sales.value.filter(s => !sold.has(s.id)), S.rates.value), rates: { divine, exalted, chaos, regal, annul } }
      }
      const files = () => ({ docs: copy(docs), history: history && JSON.parse(history), config: copy({ poe2Prices: config.poe2Prices, poe2Ignored: config.poe2Ignored }), sees: copy(sees()) })
      const after = files()
      let act: any = null
      const l = ledger.ledger.value.lines
      const up = P.pendingDoc.value?.listings ?? []
      const what = r.upto(7)
      if (what === 0 && l.length) { act = { price: [r.one(l).key, r.one([1, 33.5, null])] }; ledger.setPrice(act.price[0], act.price[1]) }
      else if (what === 1 && l.length) { act = { ignore: [r.one(l).key, r.rnd() < 0.8] }; ledger.setIgnored(act.ignore[0], act.ignore[1]) }
      else if (what === 2 && up.length) { act = { listed: [r.one([...up]).id, r.rnd() < 0.8] }; await O.setLineOut(league, 'listed', act.listed[0], act.listed[1]) }
      else if (what === 3 && sales.length) { act = { sale: [r.one(sales).id, r.rnd() < 0.8] }; await O.setLineOut(league, 'sale', act.sale[0], act.sale[1]) }
      else if (what === 4) { act = { exclude: [[], ['gem'], ['jewel', 'gem']][r.upto(3)] }; await T.setPoe2Exclusions(act.exclude) }
      await settle()
      steps.push({ now, text, reply: { ...copy(reply), excluded }, sales: copy(sales), ...after, act, acted: act && files() })
    }
    ledger.stop()
    id.value = null
    vi.useRealTimers()
    await settle()
    out.push({ league, begun, settings, first, steps })
  }
  save('store-poe2', out)
})
