// What a stash is worth in today's app, read after read: each price with the
// guards against fake ones, the rows, the tabs, what came and went, and your own
// prices moving to new keys. Older reads' kept files too.
import { vi } from 'vitest'
import * as Data from '@/assets/data'
import { download, item, next, random, save } from './made'

let prices: any = []
let chunks: any = null
let divine: number | undefined
let unids: Record<string, number> = {}
vi.mock('@/web/background/Prices', () => ({ usePoeninja: () => ({
  updatedAt: { value: 1 }, xchgRate: { value: divine },
  findPriceByQuery: (q: any) => { const f = blob.findRow(prices, q); return f && { ...f.info, slug: f.slug, url: `https://poe.ninja/poe1/economy/l/${f.slug}/x` } },
  findPricesByName: (ns: string, name: string) => blob.findVariants(prices, ns, name)
}) }))
vi.mock('@/web/woke/market/hook', () => ({ lastWokePrices: () => chunks && { leagueId: 'L', chunks, at: 1 } }))
vi.mock('@/web/woke/shared/price', () => ({ useUnidPrice: () => (n: string) => n in unids ? { chaos: unids[n], listings: 5 } : null }))
let days: any = null
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => days }))
const blob = await import('@/web/background/price-blob')
const { ninjaPriceOf } = await import('@/web/woke/net-worth/prices')
const { loadPriceHistory } = await import('@/web/woke/net-worth/history')
const V = await import('@/web/woke/net-worth/valuation')
const { valueByTab } = await import('@/web/woke/net-worth/ledger')
const { VARIABLE_ITEMS } = await import('@/web/woke/shared/unid-prices')
const { kindlessKey, withoutKind } = await import('@/web/woke/shared/unique-mod-variant')

const HOUR = 3_600_000
const line = (l: any) => [l.key, l.name, l.icon, l.category, l.count, l.unitChaos, l.chaos, l.tabIds, l.frame, l.tipName, l.variant ?? null, l.graph ?? null, !!l.mine, l.ninjaChaos ?? null, l.state ?? null, l.heldSince ?? null, l.heldKind ?? null, l.refChaos ?? null, l.releasedSince ?? null]
let loads = 0
async function market (r: any, poe2: boolean, league: number, usual: Map<string, number>, now: number) {
  const text = download(r, poe2, league, usual)
  prices = blob.splitJsonBlob(text)
  chunks = prices
  const d = blob.findRow(prices, { ns: 'ITEM', name: 'Divine Orb', variant: undefined })?.info.chaos
  divine = d != null && d >= 1 ? d : undefined
  unids = Object.fromEntries([...VARIABLE_ITEMS].filter(() => r.rnd() < 0.5).map(n => [n, Math.round(r.rnd() * 900)]))
  const date = (ago: number) => new Date(now - ago * 24 * HOUR).toISOString().slice(0, 10)
  const last = r.one([1, 1, 2, 3])
  const dates = Array.from({ length: 1 + r.upto(9) }, (_, i, ) => date(last + i)).reverse()
  const rows: any = {}
  for (const [id, was] of usual) if (r.rnd() < 0.5) rows[id.split('|').join('\u0000')] = dates.map(() => r.rnd() < 0.2 ? null : was * (r.rnd() < 0.1 ? 30 : 0.9 + r.rnd() / 5))
  days = { dates, rows }
  await loadPriceHistory(`L${++loads}`, ['x'], now)
  return { text, unids, days, now }
}

// The uniques of a base are kept for the game that asked first, so each game has a file (poe2.golden.ts).
const GAME: 'poe1' | 'poe2' = (globalThis as any).netWorthGame ?? 'poe1'

if (GAME === 'poe1') it('writes PoE 1 stashes', async () => {
  Data.useGameData('poe1')
  await Data.init()
  const r = random(11)
  const lines: unknown[] = []
  for (let n = 0; n < 30; n++) {
    let now = Date.UTC(2026, 11, 3 + r.upto(20), r.upto(24))
    const league = r.one([1, 2, 3, 7, 7, 7])
    const usual = new Map<string, number>()
    let tabs: any = null
    let before: any = null
    let prefs: any = r.rnd() < 0.7 ? { prices: {}, ignored: [] } : null
    const reads: unknown[] = []
    for (let k = 0; k < 5; k++) {
      vi.useFakeTimers({ toFake: ['Date'], now })
      tabs = next(r, false, tabs)
      const m = await market(r, false, league, usual, now)
      const priceOf = ninjaPriceOf()
      const items = tabs.flatMap((t: any) => t.items)
      const typed = prefs
      // As the store keeps them (cleanPrefs, moveOldPrefs).
      let own = prefs ?? { prices: {}, ignored: [] }
      own = own.unidKeys ? own : V.unidPrefs(own, items, priceOf.identify)
      own = V.kindPrefs(own, items.map((i: any) => V.stashItem(i, priceOf.identify)))
      const guard = { before: V.kindBaseline(before, items), now }
      const v = V.valueStash(tabs, priceOf, own, guard)
      const base = V.baselineOf(v)
      const at = now
      reads.push({ ...m, tabs, prefs: typed, before, own, chaos: v.chaos, cats: Object.values(v.byCategory), unpriced: v.unpriced, lines: v.lines.map(line), none: v.unpricedLines.map(line), left: v.ignoredLines.map(line),
        tabChaos: valueByTab(tabs, priceOf, own, guard).map(t => t.chaos), base, diff: before && V.diffStash(before, v, at) })
      // Your own prices and left out items: by today's keys or older ones.
      const keys = [...v.lines, ...v.unpricedLines].map(l => l.key)
      const some = (p: number) => keys.filter(() => r.rnd() < p).map(x => r.rnd() < 0.5 ? kindlessKey(x) ?? x : x)
      prefs = JSON.parse(JSON.stringify(own))
      for (const x of some(0.05)) prefs.prices[x] = r.one([0, 1, 55.5, 4000])
      for (const x of some(0.04)) if (!prefs.ignored.includes(x)) prefs.ignored.push(x)
      if (r.rnd() < 0.2) { delete prefs.unidKeys; delete prefs.kindsLeft; delete prefs.giftKeys; const raw = items.find((i: any) => i.frame === 3 && !i.name); if (raw) { prefs.prices[V.itemKey(raw)] = 77; prefs.ignored.push(V.itemKey(raw)) } }
      before = JSON.parse(JSON.stringify(base))
      const old = r.upto(9)
      if (old === 0) for (const m of [V.BASELINE_V2, V.BASELINE_V3, V.BASELINE_V4, V.BASELINE_V5]) delete before[m]
      if (old === 1) { delete before[V.BASELINE_V4]; for (const m of v.unidMoved ?? []) { const b = before[m.to]; if (b) { before[m.from] = { ...b, name: 'Leather Belt', count: m.count }; delete before[m.to] } } }
      if (old === 2) for (const x of Object.keys(before)) { const k = kindlessKey(x); if (k && k !== x) { before[k] = { ...before[x], count: (before[k]?.count ?? 0) + before[x].count }; delete before[x] } }
      if (old === 3) { delete before[V.BASELINE_V5]; before['R:Foul Trap Map (Tier 16)'] = { name: 'x', icon: '', count: 2, unitChaos: 0 }; before['R:Foul Trap Strand Map|T16'] = { name: 'x', icon: '', count: 2, unitChaos: 3 } }
      if (old === 4) before = null
      now += r.one([5 * 60_000, HOUR, 5 * HOUR, 7 * HOUR, 26 * HOUR])
      vi.useRealTimers()
    }
    lines.push(reads)
  }
  save('worth-poe1', lines)
})

for (const game of [GAME]) {
  it(`writes ${game} prices`, async () => {
    Data.useGameData(game)
    await Data.init()
    const poe2 = game === 'poe2'
    const r = random(poe2 ? 13 : 12)
    const lines: unknown[] = []
    for (let n = 0; n < 30; n++) {
      const now = Date.UTC(2026, 11, 3 + r.upto(20), r.upto(24))
      const m = await market(r, poe2, r.one([1, 3, 7, 7]), new Map(), now)
      const priceOf = ninjaPriceOf()
      lines.push({ ...m, items: Array.from({ length: 150 }, () => {
        const i = item(r, poe2)
        const p = priceOf(i)
        const key = V.itemKey(i)
        const label = V.itemLabel(i)
        return [i, key, label, V.historyName(i), priceOf.identify!(i), kindlessKey(key), withoutKind(label), p && [p.chaos, p.category, p.graph ?? null, p.variant ?? null, !!p.thin, !!p.oneDay, p.cap ?? null, p.history ?? null]]
      }) })
    }
    save(`prices-${game}`, lines)
  })
}
