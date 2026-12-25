// Today's Market with made-up prices of now and before, watchlists, alerts and
// picks of both games: its own window's setup, asked for everything it shows.
import { vi } from 'vitest'
import { reactive, ref, shallowRef } from 'vue'
import { mountSetup, settle, stubPage } from '../../../../renderer/test/helpers/mount-setup'
import { download, NAMES, random, save } from './made'

let league = 'L'
let now: any = null
let snaps: any[] = []
let days: any[] = []
const told: Array<[string, string]> = []
stubPage()
vi.stubGlobal('Element', class {})
vi.stubGlobal('Notification', class { static permission = 'granted'; onclick = null; constructor (title: string, o: { body: string }) { told.push([title, o.body]) } })
vi.mock('@/web/background/IPC', () => ({ MainProcess: { sendEvent () {}, onEvent: () => ({ abort () {} }) }, Host: new Proxy({}, { get: () => () => ({ abort () {}, catch () {}, then: undefined }) }) }))
vi.mock('@/web/woke/shared/game-log', () => ({ onGameLog: () => () => {}, followGameLog: () => {} }))
vi.mock('@/web/background/Leagues', () => ({ useLeagues: () => ({ selectedId: ref(league) }) }))
vi.mock('@/web/woke/market/collector', () => ({ useMarketCollector: () => ({ revision: shallowRef(0), lastError: shallowRef(null) }) }))
vi.mock('@/web/woke/market/db', () => ({
  latestSnapshots: async () => [now],
  snapshotAtOrBefore: async (_l: string, ts: number) => [...snaps].sort((a, b) => b.ts - a.ts).find(s => s.ts <= ts) ?? null,
  dailyRowsForDate: async (_l: string, date: string) => days.filter(r => r.date === date),
  dailyHistory: async (_l: string, i: any) => days.filter(r => r.name === i.name && r.type === i.type && r.variant === i.variant)
}))
const Data = await import('@/assets/data')
const { default: Tracker } = await import('@/web/woke/market/WidgetMarketTracker.vue')
const { priceUnit } = await import('@/web/woke/ui/small-unit')
const { splitJsonBlob } = await import('@/web/background/price-blob')
const { parseDenseChunks, findDivinePrice, countedPrices } = await import('@/web/woke/market/parse')
const { priceText, typedNumber } = await import('@/web/woke/ui/small-unit')

const HOUR = 3_600_000
const date = (ts: number) => new Date(ts).toISOString().slice(0, 10)
const snapOf = (text: string, ts: number) => {
  const items = parseDenseChunks(splitJsonBlob(text).filter(c => !c.lookupOnly) as any)
  return { league: 'L', ts, divine: findDivinePrice(items), items }
}
// As main keeps a day: its last snapshot, an item a row, without d1 and d7.
const rowsOf = (s: any) => s.items.map(({ d1, d7, ...i }: any) => ({ league: 'L', date: date(s.ts), divine: s.divine, ts: s.ts, ...i }))

for (const game of ['poe1', 'poe2'] as const) {
  it(`writes ${game}'s market`, async () => {
    Data.useGameData(game)
    const poe2 = game === 'poe2'
    const r = random(poe2 ? 12 : 11)
    const all = Object.entries(NAMES[game]).filter(([t]) => t !== 'BaseType' && t !== 'ValdoMap')
    const lines: unknown[] = []
    for (let n = 0; n < 40; n++) {
      const at = Date.UTC(2026, 11, 3 + r.upto(20), r.upto(24), r.upto(60))
      const made = download(r, poe2, r.one([1, 3, 7, 7, 7]))
      now = snapOf(made.text, at)
      const past = (back: number) => snapOf(download(r, poe2, 7, { divine: made.divine * (0.6 + r.rnd()), exalt: made.exalt * (0.6 + r.rnd()) }).text, at - back)
      snaps = [6 * HOUR + r.upto(3 * HOUR), 24 * HOUR + r.upto(12 * HOUR), 3 * 24 * HOUR].filter(() => r.rnd() < 0.75).map(past)
      days = [now, ...Array.from({ length: 16 }, (_, i) => i + 1).filter(() => r.rnd() < 0.8).map(i => past(i * 24 * HOUR))].reverse().flatMap(rowsOf)
      const some = () => r.rnd() < 0.9 && now.items.length ? r.one(now.items as any[]) : { type: r.one(all)[0], name: 'Gone Now', variant: '' }
      const seen = new Set<string>()
      const watchlist = [{ type: 'Currency', name: 'Divine Orb', variant: '' }, { type: 'Currency', name: 'Exalted Orb', variant: '' }, ...Array.from({ length: r.upto(6) }, some)].flatMap(({ type, name, variant }) => {
        const key = [type, name, variant].join()
        if (seen.has(key) || r.rnd() < 0.2) return []
        seen.add(key)
        const chaos = now.items.find((i: any) => i.type === type && i.name === name && i.variant === variant)?.chaos ?? 10
        const div = (name === 'Divine Orb' ? chaos : chaos / (now.divine ?? 100)) * r.one([0.5, 0.99, 1, 1.01, 2])
        const old = (name === 'Exalted Orb' || !poe2 ? chaos : chaos / made.exalt) * r.one([0.5, 1.2])
        const w: any = { type, name, variant }
        const k = r.upto(6)
        if (k === 0) w.aboveDiv = div
        if (k === 1) { w.aboveDiv = null; w.belowDiv = div }
        if (k === 2) { w.aboveDiv = div; w.belowDiv = div / 3 }
        if (k === 3) { w.above = old; if (r.rnd() < 0.5) w.below = old / 4 }
        if (k === 4) { w.above = old; w.aboveDiv = div }
        if (k < 5) { const s = r.one([undefined, null, 'above', 'below']); if (s !== undefined) w.alertState = s }
        return [w]
      })
      const own: any = { watchlist, minChaos: 5, typeFilter: r.rnd() < 0.25 ? r.one(all)[0] : '' }
      const min = r.one([undefined, 0, 0.03, 0.5])
      if (min !== undefined) own.minDiv = min
      const picks = { view: r.one(['movers', 'watchlist']), period: r.one(['6h', '24h', '7d']), ...(r.rnd() < 0.6 ? { showThin: r.rnd() < 0.7 } : {}), ...(r.rnd() < 0.4 ? { corrupted: r.one(['any', 'only', 'hide']) } : {}) }
      const tool: any = { wmId: 1, wmType: 'woke-market-tracker', wmTitle: 'Market', wmFlags: [], wmWants: 'hide', anchor: {}, ...picks, ...(poe2 ? { minChaos: 5, typeFilter: '', watchlist: [], poe2: own } : own) }
      const unit = r.one(poe2 ? ['ex', 'chaos', 'div'] as const : ['chaos', 'div'] as const)
      priceUnit.value = unit
      const before = JSON.parse(JSON.stringify(tool))
      told.length = 0
      league = 'L'
      const config = reactive(tool)
      const m = mountSetup(Tracker, { config }, { wm: { active: ref(true), show () {}, hide () {}, size: ref({ width: 1920, height: 1080 }) } })
      await settle(12)
      const s = m.state
      const typed = r.one([0, 3, 0.25, 1200.5, -1])
      const query = r.one(['orb', 'rune', 'heart', 'the', "kaom's", 'sup min', 'zzz'])
      s.query = query
      await settle(3)
      const change = (v: any) => s.searchChange(v)
      const out: any = {
        at, unit, text: made.text, items: now.items, counted: countedPrices(now.items).map((i: any) => [i.type, i.name, i.variant, i.chaos]), snaps, days, tool: before, told: told.slice(), after: JSON.parse(JSON.stringify(config)),
        movers: s.movers.map((x: any) => [x.type, x.name, x.variant, x.now, x.then, x.change]), note: s.moversNote, divine: s.divMove,
        watch: s.watchRows.map((w: any) => [w.item.name, w.now, w.change, w.history, w.times]),
        words: s.state.watchlist.map((w: any) => [s.alertTitle(w), s.alertUnitOf(w), s.alertShown(w, 'aboveDiv'), s.alertShown(w, 'belowDiv'), s.alertLevels({ item: w }).map((l: any) => l.value)]),
        query, found: s.searchGroups.map((g: any) => [g.type, g.name, g.variants.map((v: any) => [v.variant, v.chaos, s.searchThen(v), change(v)])]),
        unseen: s.unseenAlerts
      }
      if (s.state.watchlist.length) {
        const w = s.state.watchlist[0]
        s.setAlert(w, 'aboveDiv', typed)
        out.set = [typed, JSON.parse(JSON.stringify(w)), s.alertTitle(w)]
      }
      m.unmount()
      lines.push(out)
    }
    if (!poe2) lines.push({ text: [0.12345, 1, 7.8637, 99.999, 123.456, 455220.7, 0.00001234, 1e7, 999.96].map(v => [v, priceText(v), typedNumber(v)]) })
    save(`market-${game}`, lines)
  })
}
