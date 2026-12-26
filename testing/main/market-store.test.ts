// Price history files (main/src/woke/market-store.ts): a save that changes
// nothing is skipped, and the day's rows are made from the snapshot.
import { describe, it, expect, beforeEach } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { dailyRows, marketHandlers, trimOldSnapshots } from '../../main/src/woke/market-store'

const DAY = 24 * 3600 * 1000
const T0 = Date.UTC(2026, 10, 17, 10)
const item = (name: string, chaos: number) => ({ type: 'currency', name, variant: '', chaos, d1: 1, d7: 2 })
const snap = (league: string, ts: number, chaos = 5) => ({ league, ts, divine: 200, items: [item('Chaos Orb', 1), item('Exalted Orb', chaos)] })
const save = (s: unknown) => marketHandlers['market-save']!({ snapshot: s } as never)
const snapshots = (league: string) => fs.readdirSync(path.join(process.env.WOKE_FAKE_USER_DATA!, 'woke-market', league, 'snapshots'))

describe('price history saves', () => {
  beforeEach(() => {
    process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-market-'))
  })

  it('makes the day rows from the snapshot, without the 1/7 day changes', async () => {
    expect(dailyRows(snap('A', T0))[1]).toEqual({ league: 'A', date: '2026-11-17', divine: 200, ts: T0, type: 'currency', name: 'Exalted Orb', variant: '', chaos: 5 })
    await save(snap('A', T0))
    const rows = await marketHandlers['market-daily-date']!({ league: 'A', date: '2026-11-17' } as never) as unknown[]
    expect(rows).toHaveLength(2)
  })

  const dayFile = (league: string, date = '2026-11-17') => path.join(process.env.WOKE_FAKE_USER_DATA!, 'woke-market', league, 'daily', `${date}.json`)

  it('keeps every snapshot, but leaves the day rows alone when prices repeat', async () => {
    await save(snap('B', T0))
    const written = fs.statSync(dayFile('B')).mtimeMs
    fs.utimesSync(dayFile('B'), 1, 1)
    await save(snap('B', T0 + 60_000))
    expect(snapshots('B')).toHaveLength(2)
    expect(fs.statSync(dayFile('B')).mtimeMs).toBe(1000)
    await save(snap('B', T0 + 120_000, 6))
    expect(snapshots('B')).toHaveLength(3)
    expect(fs.statSync(dayFile('B')).mtimeMs).toBeGreaterThanOrEqual(written)
  })

  it('names its files by a time or a date only', async () => {
    const root = process.env.WOKE_FAKE_USER_DATA!
    await expect(save({ ...snap('N', T0), ts: '../../../other' })).rejects.toThrow('Not a time')
    const odd = { ...dailyRows(snap('N', T0))[0], date: '../../../other' }
    await marketHandlers['market-save']!({ snapshot: snap('N', T0), daily: [odd] } as never)
    await marketHandlers['market-import']!({ snapshots: [{ ...snap('N', T0), ts: '../../../other' }], daily: [odd] } as never)
    expect(fs.existsSync(path.join(root, 'other.json'))).toBe(false)
    expect(snapshots('N')).toEqual([`${T0}.json`])
  })

  it('compares with the newest snapshot on disk when it has none in memory', async () => {
    // As written by an earlier run, whose day rows are already there.
    await marketHandlers['market-save']!({ snapshot: snap('C', T0), daily: dailyRows(snap('C', T0)) } as never)
    fs.utimesSync(dayFile('C'), 1, 1)
    await save(snap('C', T0 + 60_000))
    expect(fs.statSync(dayFile('C')).mtimeMs).toBe(1000)
  })

  it('still saves unchanged prices on a new day, so the day gets its rows', async () => {
    await save(snap('D', T0))
    await save(snap('D', T0 + DAY))
    expect(snapshots('D')).toHaveLength(2)
    const rows = await marketHandlers['market-daily-date']!({ league: 'D', date: '2026-11-18' } as never) as unknown[]
    expect(rows).toHaveLength(2)
  })

  it('trims old snapshots to the day rows, keeping the newest and a day with no rows', async () => {
    const root = path.join(process.env.WOKE_FAKE_USER_DATA!, 'woke-market', 'Old')
    fs.mkdirSync(path.join(root, 'snapshots'), { recursive: true })
    fs.mkdirSync(path.join(root, 'daily'), { recursive: true })
    const H = 3600 * 1000
    // Two days with day rows, one without; four snapshots a day.
    const D0 = Date.UTC(2026, 10, 7)
    const times = [0, 1, 2].flatMap(d => [1, 6, 12, 20].map(h => D0 + d * DAY + h * H))
    for (const ts of times) fs.writeFileSync(path.join(root, 'snapshots', `${ts}.json`), '{}')
    for (const d of [0, 2]) fs.writeFileSync(path.join(root, 'daily', `${new Date(D0 + d * DAY).toISOString().slice(0, 10)}.json`), '[]')
    // A league still played: within the last three days, untouched.
    await save(snap('Live', T0 - 3600_000))
    await save(snap('Live', T0 - 1800_000, 7))
    expect(await trimOldSnapshots(T0)).toBe(times.length - 3)
    const left = fs.readdirSync(path.join(root, 'snapshots')).map(f => Number(f.slice(0, -5))).sort()
    // The newest (day 2, 20:00), what 6 h and 24 h movers compare it with (12:00
    // that day, 20:00 the day before, also the last of a day without rows).
    expect(left).toEqual([times[7], times[10], times[11]])
    expect(snapshots('Live')).toHaveLength(2)
  })
})

describe('daily prices for net worth', () => {
  it('gives the named items\' chaos on the days before a date, oldest first', async () => {
    const { dailyPrices } = await import('../../main/src/woke/market-store')
    const row = (date: string, name: string, chaos: number) => ({ league: 'C', date, type: 'DivinationCard', name, variant: '', chaos })
    const daily = new Map([
      ['2026-11-21', [row('2026-11-21', 'Rain Tempter', 0.11), row('2026-11-21', 'The Doctor', 900)]],
      ['2026-11-22', [row('2026-11-22', 'Rain Tempter', 1)]],
      ['2026-11-23', [row('2026-11-23', 'Rain Tempter', 20140)]],
      ['2026-11-20', [row('2026-11-20', 'The Doctor', 950)]]
    ])
    const out = dailyPrices(daily, ['Rain Tempter'], 14, '2026-11-23')
    expect(out.dates).toEqual(['2026-11-20', '2026-11-21', '2026-11-22'])
    expect(out.rows).toEqual({ 'DivinationCard\u0000Rain Tempter\u0000': [null, 0.11, 1] })
    expect(dailyPrices(daily, ['Rain Tempter'], 1, '2026-11-23').rows).toEqual({ 'DivinationCard\u0000Rain Tempter\u0000': [1] })
  })
})
