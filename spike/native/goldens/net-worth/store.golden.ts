// Every file today's Net worth saves, read after read, with your own prices,
// marks on purchases and a run going on in between: for the feature
// (crates/net-worth/src/feature.rs), which has to leave the same files.
import { ref } from 'vue'
import { vi } from 'vitest'
import * as Data from '@/assets/data'
import { download, next, random, save } from './made'

process.env.TZ = 'Australia/Melbourne'
let prices: any = []
let leagueId = ''
let unids: Record<string, number> = {}
const world = vi.hoisted(() => ({ updatedAt: null as any, rate: null as any, app: { leagueId: '', woke: {}, widgets: [] } as any }))
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({
  updatedAt: world.updatedAt, xchgRate: world.rate, queuePricesFetch: () => {},
  findPriceByQuery: (q: any) => { const f = blob.findRow(prices, q); return f && { ...f.info, slug: f.slug, url: `https://poe.ninja/poe1/economy/l/${f.slug}/x` } },
  findPricesByName: (ns: string, name: string) => blob.findVariants(prices, ns, name)
}) }))
vi.mock('@/web/background/IPC', () => ({ MainProcess: { onEvent: () => ({ abort () {} }) }, Host: { isElectron: true, sendEvent () {} } }))
vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), AppConfig: () => world.app }))
vi.mock('@/web/woke/ui/layer', () => ({ toast: (t: string) => { throw new Error(t) } }))
vi.mock('@/web/woke/market/hook', () => ({ lastWokePrices: () => ({ leagueId, chunks: prices, at: 1 }) }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => (n: string) => n in unids ? { chaos: unids[n], listings: 5 } : null }))
const copy = <X>(v: X): X => JSON.parse(JSON.stringify(v ?? null))
let docs: Record<string, any> = {}
let stash: any = null
let days: any = null
let sales: any[] = []
let log: Array<[number, string]> = []
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async (op: string, a: any) => {
  if (op === 'doc-get' || op === 'doc-get-strict') return copy(docs[`${a.collection}/${a.key}`])
  if (op === 'doc-put') { writes++; docs[`${a.collection}/${a.key}`] = copy(a.value); return true }
  if (op === 'stash-cache') return copy(stash)
  if (op === 'market-daily-prices') return days
  if (op === 'trade-history') return { league: a.league, readAt: 1, sales: copy(sales), error: null }
  if (op === 'game-log-range') return { path: 'Client.txt', lines: log.filter(l => l[0] >= a.from && l[0] <= a.to).map(l => l[1]) }
  throw new Error(`nobody asked for ${op}`)
} }))
world.updatedAt = ref(null)
world.rate = ref(undefined)
const blob = await import('@/web/background/price-blob')
const S = await import('@/web/woke/net-worth/store')
const RS = await import('@/web/woke/net-worth/run-store')
const { VARIABLE_ITEMS } = await import('@/web/woke/shared/unid-prices')

const MIN = 60_000
const HOUR = 60 * MIN
const two = (n: number) => String(n).padStart(2, '0')
const written = (at: number) => { const d = new Date(at); return `${d.getFullYear()}/${two(d.getMonth() + 1)}/${two(d.getDate())} ${two(d.getHours())}:${two(d.getMinutes())}:${two(d.getSeconds())}` }
const AREAS = ['MapWorldsStrand', 'MapWorldsDunes', 'HideoutFelled', 'MapWorldsCemetery', '1_1_town', 'MavenBoss']
// Until nothing was written for a while: the run's number comes after the read.
let writes = 0
const settle = async () => { for (let was = -1; was !== writes;) { was = writes; for (let i = 0; i < 30; i++) await new Promise(resolve => setTimeout(resolve, 1)) } }

it('writes what a league of reads leaves', async () => {
  Data.useGameData('poe1')
  await Data.init()
  const r = random(41)
  const out: unknown[] = []
  for (let n = 0; n < 25; n++) {
    const league = `L${n}`
    leagueId = league
    world.app.leagueId = league
    world.app.woke = { rateTime: r.one([undefined, 'play', 'hub', 'all']), inflation: r.rnd() < 0.5 }
    let now = Date.UTC(2026, 11, 3 + r.upto(15), r.upto(24), r.upto(60))
    const begun = now
    docs = {}
    log = []
    let tabs: any = null
    const old = r.rnd() < 0.3
    // From before the chart, the marks and the tabs were kept.
    if (old) docs[`net-worth/${league}`] = { days: { '2026-12-01': { at: Date.UTC(2026, 11, 1, 3), chaos: 5000, divine: 150, byCategory: { currency: 5000, fragments: 0, cards: 0, gear: 0, other: 0 } } }, today: { day: '2026-12-01', points: [{ at: Date.UTC(2026, 11, 1, 3), chaos: 5000 }] }, countedReadAt: Date.UTC(2026, 11, 1, 3), lastDiff: null }
    if (r.rnd() < 0.6) docs[`net-worth/${league}-runs`] = { live: { id: 'a1', league, name: 'Strand', startAt: now - 5 * MIN, tally: {}, tallyAt: now - 5 * MIN, costs: [{ id: 'c', key: 'Ambush Scarab', name: 'Ambush Scarab', qty: 2, unitChaos: 3, live: true }, { id: 'd', name: 'Divine Orb', qty: 0.1, unitChaos: 1, live: true }], once: [{ id: 'o', name: 'Setup', chaos: 40 }] }, done: [] }
    sales = r.rnd() < 0.5 ? [{ id: 's1', at: now + 40 * MIN, name: '', typeLine: 'Divine Orb', baseType: 'Divine Orb', frameType: 5, icon: '', stack: 1, price: { amount: 90, currency: 'chaos' } }] : []
    const first = copy(docs)
    const usual = new Map<string, number>()
    const age = r.one([1, 2, 3, 7, 7, 7])
    const steps: unknown[] = []
    vi.useFakeTimers({ toFake: ['Date'], now })
    let seed = 1
    let heard = 0
    for (let k = 0; k < 7; k++) {
      now += r.one([3, 20, 45, 90, 400, 1500]) * MIN
      // What you did meanwhile.
      let at = log.length ? Math.max(log.at(-1)![0], heard) : now - 8 * HOUR
      // An hour later it's another map: a portal doesn't stay up.
      for (;;) {
        const wait = r.one([2, 7, 15, 60, 300])
        if ((at += wait * MIN) >= now) break
        const s = Math.floor(at / 1000) * 1000
        log.push([s, `${written(s)} 1 a [INFO Client 1] Generating level 83 area "${r.one(AREAS)}" with seed ${seed += r.upto(3) + (wait >= 60 ? 1 : 0)}`])
      }
      heard = now
      vi.setSystemTime(now)
      tabs = next(r, false, tabs).map((t: any) => ({ ...t, readAt: now }))
      if (k > 0 && r.rnd() < 0.15) tabs = tabs.length > 1 ? tabs.slice(1) : [...tabs, { id: `n${k}`, name: 'New', type: 'QuadStash', colour: null, readAt: now, items: [] }]
      const never = r.rnd() < 0.08
      stash = { league, account: 'a', skipped: 1, tabs: tabs.map((t: any, i: number) => never && i === 0 ? { ...t, readAt: null } : t) }
      const text = download(r, false, age, usual)
      prices = blob.splitJsonBlob(text)
      const d = blob.findRow(prices, { ns: 'ITEM', name: 'Divine Orb', variant: undefined })?.info.chaos
      unids = Object.fromEntries([...VARIABLE_ITEMS].filter(() => r.rnd() < 0.5).map(x => [x, Math.round(r.rnd() * 900)]))
      const date = (ago: number) => new Date(now - ago * 24 * HOUR).toISOString().slice(0, 10)
      const dates = Array.from({ length: 1 + r.upto(9) }, (_, i) => date(1 + i)).reverse()
      const rows: any = {}
      for (const [id, was] of usual) if (r.rnd() < 0.5) rows[id.split('|').join('\u0000')] = dates.map(() => r.rnd() < 0.2 ? null : was * (0.9 + r.rnd() / 5))
      // One day's answer stays the same: it is only asked for once.
      if (days?.dates.at(-1) !== dates.at(-1) || k === 0) days = { dates, rows }
      world.rate.value = d != null && d >= 1 ? d : undefined
      // The download's own time: another one is another price for the same rows.
      world.updatedAt.value = now
      S.setLeague(league)
      S.onStatus({ running: false, progress: null, league, account: 'a', lastReadAt: now, waiting: 0, error: null })
      // (vitest's own wait would move the clock.)
      for (let i = 0; RS.runReadSeen.value < now; i++) { if (i > 9000) throw new Error('not counted'); await new Promise(resolve => setTimeout(resolve, 1)) }
      await settle()
      const after = copy(docs)
      // Then something you do.
      let act: any = null
      const v = S.valuation.value
      const reads = S.gainsNow.value
      const what = r.upto(5)
      if (what === 0 && v?.lines.length) { const l = r.one(v.lines); act = { price: [l.key, r.one([1, 33.5, null])] }; S.setMyPrice(act.price[0], act.price[1]) }
      else if (what === 1 && v?.lines.length) { const l = r.one(v.lines); act = { ignore: [l.key, true] }; S.setIgnored(l.key, true) }
      else if (what === 2 && reads.length) { act = { spend: [r.one(reads).at, r.one(['spend', 'counted', null]), r.one([null, 40, 2000])] }; S.setSpendMark(act.spend[0], act.spend[1], act.spend[2] ?? undefined) }
      await settle()
      steps.push({ now, text, unids, days, stash: copy(stash), docs: after, act, acted: act && copy(docs) })
    }
    vi.useRealTimers()
    out.push({ league, begun, settings: copy(world.app), first, sales, log: log.map(l => l[1]), steps })
  }
  save('store', out)
})
