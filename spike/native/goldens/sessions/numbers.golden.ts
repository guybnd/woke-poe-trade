// What Sessions' window works out from what is saved: made-up reads, maps,
// deaths, sales and old Farming sessions.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { vi } from 'vitest'
import { random } from './made'

vi.mock('@/web/Config', () => ({ beforeQuitSave: new Set(), AppConfig: () => ({}) }))
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: async () => null }))

import { incomeRows, interleave } from '@/web/woke/session-story/income'
import { mapPace, openIndex, withDays } from '@/web/woke/session-story/history-days'
import { nightTiles } from '@/web/woke/session-story/night-tiles'
import { nightRateMs } from '@/web/woke/session-story/night-rate'
import { bestDrop, farmingProfit, outOfMapsRows } from '@/web/woke/session-story/story'
import { gainsBetween } from '@/web/woke/shared/stash-gain'
import { classify } from '@/web/woke/shared/spend'
import { isSkippedArea } from '@/web/woke/shared/skip-areas'
import { exportRows, filterSessions, isBigDrop, mapTileRows, perHour, sessionTotals, sessionUnits, setLootPrice } from '@/web/woke/analytics/stats'
import { leagueMaps, nightWindow, salesProfit, salesRows } from '@/web/woke/analytics/poe2/sales-income'

process.env.TZ = 'Australia/Melbourne'
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))
const MIN = 60_000

it('writes the numbers golden', () => {
  const r = random(11)
  const out: string[] = []
  const money = () => r.one([0, 1, 12.5, 150, 1500, 3333.3, 9000]) * (r.rnd() < 0.5 ? 1 : r.rnd())
  for (let i = 0; i < 500; i++) {
    // Over the days the clocks change on.
    const start = Date.UTC(2026, 9, 2) + r.upto(5 * 86_400) * 1000
    let t = start
    const maps: any[] = []
    for (let k = r.upto(25); k > 0; k--) {
      t += r.upto(r.one([5, 30, 900])) * MIN
      const mapMs = r.upto(r.one([1, 10, 40]) * MIN)
      maps.unshift({
        key: `Map${k}:${k}`, name: r.one(['Strand', 'Dunes', "Zealot's Vault"]), areaLevel: 80, enteredAt: t, leftAt: t + mapMs, mapMs, deaths: 0, npcs: [],
        char: r.one(['Zed', 'Zed', 'Mule', null]), className: r.one(['Slayer', null]), charLevel: r.one([90, null]), levelsGained: r.upto(2), ...(r.rnd() < 0.8 ? { league: r.one(['A', 'B']) } : {})
      })
    }
    t = start
    const gains: any[] = []
    for (let k = r.upto(14); k > 0; k--) {
      const before = t
      t += (1 + r.upto(r.one([4, 60, 600]))) * MIN
      const big = r.rnd() < 0.3
      const netChaos = big ? r.one([-1, 1]) * r.one([5000, 7500, 6200]) : money() * r.one([-1, 1, 1])
      const cashChaos = r.rnd() < 0.8 ? netChaos * r.one([1, 0.9, 0.5, -0.1]) : undefined
      const divine = r.one([150, 150, 200, null])
      gains.push({
        at: t, since: r.rnd() < 0.9 ? before : null, netChaos, netDivine: divine ? netChaos / divine : null, added: Math.max(0, netChaos), removed: Math.max(0, -netChaos), cashChaos,
        ...classify({ netChaos, cashChaos }, divine), ...(r.rnd() < 0.15 ? { mark: r.one(['spend', 'counted']) } : {}), ...(r.rnd() < 0.1 ? { markChaos: r.upto(6000) } : {}), ...(r.rnd() < 0.5 ? { topAddChaos: Math.abs(netChaos) * r.rnd() } : {})
      })
    }
    const deaths = Array.from({ length: r.upto(5) }, (_, k) => ({ id: `${k}`, at: start + r.upto(5 * 86_400) * 1000 + k, character: 'Zed', areaId: 'x', key: 'x:1', runKey: null, name: 'The Coast', level: 3, nth: 1, sinceEnterMs: 5, returned: false, voice: null }))
    const income = incomeRows(copy(gains), maps)
    const items = interleave(maps, income, deaths as any)
    const shown = r.one([3, 10, 200])
    const plain = withDays(items, shown, isSkippedArea)
    const folded = new Set(plain.lines.filter(l => l.kind === 'day' && r.rnd() < 0.3).map((l: any) => l.at as number))
    const some = items.filter(() => r.rnd() < 0.6)
    const name = (l: any) => l.kind === 'day' ? l : l.kind === 'char' ? { kind: 'char', char: l.char, className: l.className, level: l.level } : { kind: l.kind, at: l.at }
    const days = withDays(some, shown, isSkippedArea, folded, items)
    const find = some.length ? r.one(some) : null

    const span = (1 + r.upto(300)) * MIN
    const night: any = {
      id: 'n', startedAt: start, endedAt: start + span, maps: maps.slice(0, r.upto(6)).map(m => ({ key: m.key, name: m.name, ms: m.mapMs })), mapMs: r.upto(span), strip: [], deathsAt: [start, start].slice(0, r.upto(3)),
      otherMs: r.upto(span), profitChaos: null, divine: null, best: null, ...(r.rnd() < 0.7 ? { hubMs: r.upto(40) * MIN, afkMs: r.upto(5 * MIN), longestBreakMs: r.upto(5 * MIN) } : {})
    }
    const profit = r.one([null, 0, 500, -40.5])
    const next = r.one([null, start + r.upto(span)])
    const farmed = Array.from({ length: r.upto(4) }, () => { const a = start - span + r.upto(3 * span); return { startedAt: a, endedAt: a + r.upto(span), profit: money() } })
    const diffs = Array.from({ length: r.upto(5) }, () => ({ at: start + r.upto(2 * span), added: Array.from({ length: r.upto(4) }, () => ({ name: r.one(['Mageblood', 'Divine Orb', 'Chaos Orb']), count: 1 + r.upto(3), chaos: money(), ...(r.rnd() < 0.3 ? { tip: 'Mageblood|x' } : {}) })) }))
    const sold = Array.from({ length: r.upto(12) }, () => ({ at: start - 1e6 + r.upto(5 * 86_400) * 1000, chaos: r.rnd() < 0.8 ? money() : null }))
    const win = nightWindow(night, next, i % 3 === 0)

    const loot = () => Array.from({ length: r.upto(4) }, () => ({ type: 'Currency', name: r.one(['Divine Orb', 'Exalted Orb', 'Voll']), variant: r.one(['', '6L']), qty: 1 + r.upto(4), chaos: r.rnd() < 0.8 ? Math.round(money() * 100) / 100 : null, ...(r.rnd() < 0.1 ? { out: true } : {}) }))
    const sessions = Array.from({ length: r.upto(5) }, (_, k) => {
      const at = start + k * 7_200_000 + r.upto(1000)
      const runs = Array.from({ length: r.upto(8) }, (_, j) => ({ areaId: 'x', name: r.one(['Strand', 'Dunes', '']), level: 83, enteredAt: at + j * 400_000, mapMs: r.upto(400_000), otherMs: r.upto(200_000), loot: loot(), ...(r.rnd() < 0.1 ? { excluded: true } : {}) }))
      return {
        id: `s${k}`, league: r.one(['A', 'B']), strategy: 'Strand', startedAt: at, endedAt: at + 3_600_000, durationMs: r.upto(3_600_000), maps: runs.length + r.upto(2), costPerMapChaos: r.one([0, 12.5]), loot: loot(), extraChaos: r.one([0, 7]),
        divine: r.one([null, 150, 180.5]), runs, ...(r.rnd() < 0.1 ? { imported: { costChaos: 5, lootChaos: 900 } } : {})
      }
    }) as any[]
    const unit = r.one(['div', 'chaos'] as const)
    const now = r.one([null, 160])
    const time = r.one(['play', 'hub', 'all'] as const)
    const priced = copy(sessions)
    const price = r.one([null, 5, 80])
    for (const s of priced) for (const u of s.runs) if (u.loot[0]) { setLootPrice(u.loot[0], 33); setLootPrice(u.loot[0], price) }
    const at = start + 8 * 86_400_000 + r.upto(86_400) * 1000
    out.push(JSON.stringify({
      maps, gains, deaths, income, shown, folded: [...folded], some: some.map(s => items.indexOf(s)), days: { lines: days.lines.map(name), more: days.more }, find: find ? some.indexOf(find) : -1, foundAt: find ? openIndex(some, folded, x => x === find) : -1,
      between: [start, start + 86_400_000], sum: gainsBetween(copy(gains), start, start + 86_400_000),
      night, profit, time, tiles: nightTiles(night, profit, nightRateMs(night, time) / 3_600_000), outs: outOfMapsRows(night), farmed, next, farming: farmingProfit(night, next, farmed), diffs, best: bestDrop(diffs, start, start + span),
      sold, live: i % 3 === 0, window: win, sales: salesProfit(sold, ...win), rows: salesRows(sold, maps), leagueRows: salesRows(sold, leagueMaps(maps, 'A')),
      pace: maps.map(m => mapPace(m.mapMs, 300_000)), sessions, unit, now, at,
      totals: sessions.map(s => sessionTotals(s)), rates: sessions.map(s => perHour(sessionUnits(s, unit, now, time, true))), tileRows: mapTileRows(sessions, unit, now, time), big: sessions.map(s => s.runs.map((u: any) => isBigDrop(u, s))),
      view: (['7d', 'league', 'all'] as const).map(g => filterSessions(sessions, g, 'A', at).map(s => s.id)), csv: exportRows(sessions), price, priced
    }))
  }
  fs.writeFileSync(path.join(__dirname, 'numbers.ndjson.gz'), gzipSync(out.join('\n') + '\n', { level: 9 }))
})
