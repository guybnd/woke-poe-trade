// Times and "ago" texts read the same on every screen, in both games
// (ui/format.ts): a time of day is 24 hour whatever the PC's locale.
import fs from 'fs'
import path from 'path'
import { describe, expect, it, vi } from 'vitest'
import { inside, stubPage } from '../helpers/inside-component'
import type { UpdateInfo } from '@ipc/types'

stubPage()
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], language: 'en' }), saveConfig: () => {}, saveConfigQuietly: () => {} }))

const { hostLine } = await import('@/web/woke/settings/update-check')
const { agoLong } = await import('@/web/woke/ui/format')
const { clockOf } = await import('@/web/woke/net-worth/run-summary')
const { heldTitle } = await import('@/web/woke/loot-filter/step-hold')
const { default: LedgerChart } = await import('@/web/woke/net-worth/LedgerChart.vue')
const { default: HistoryList } = await import('@/web/woke/loot-filter/HistoryList.vue')
const { default: WidgetChallenges } = await import('@/web/woke/challenges/WidgetChallenges.vue')

const MIN = 60_000
const AGO: Array<[number, string]> = [
  [-MIN, 'just now'], [20_000, 'just now'], [4 * MIN, '4 min ago'], [59 * MIN, '59 min ago'],
  [60 * MIN, '1 h ago'], [23 * 60 * MIN, '23 h ago'], [24 * 60 * MIN, '1 d ago'], [70 * 60 * MIN, '3 d ago']
]

describe('how long ago, written out', () => {
  it('the character read (PoE 1 and PoE 2 tabs) and the update check agree', () => {
    const now = 1_766_000_000_000
    for (const [ms, text] of AGO) {
      expect(agoLong(now - ms, now)).toBe(text)
      expect(hostLine({ state: 'update-not-available', checkedAt: now - ms } as UpdateInfo, now)?.text).toBe(`Up to date · checked ${text}`)
    }
  })
})

describe('map times in the run summary', () => {
  it('under an hour: minutes and seconds, to the nearest second', () => {
    expect([0, 59_600, 245_000, 59 * MIN].map(clockOf)).toEqual(['0:00', '1:00', '4:05', '59:00'])
  })
  it('from an hour up: with the hour, as every other clock', () => {
    expect([60 * MIN, 65 * MIN].map(clockOf)).toEqual(['1:00:00', '1:05:00'])
  })
})

describe('a time of day is 24 hour', () => {
  const at = new Date(2026, 11, 22, 19, 5).getTime()
  it('the hover on a held price', () => {
    const now = new Date(at - 60 * MIN)
    expect(heldTitle({ live: 100, since: at }, now)).toContain("Past the step's line since 19:05: it moves tomorrow at 19:05")
    expect(heldTitle({ live: 100, snoozed: at }, now)).toContain('It asks again on the Prices tab at 19:05.')
  })
  it('the Net worth chart, the filter History and the Challenges sync', async () => {
    const day = new Date(2026, 11, 22).getTime()
    const series = [18, 19, 20].map(h => ({ at: day + h * 60 * MIN, div: h }))
    const chart = await inside(LedgerChart, { series, mode: 'total', goalDiv: null })
    const ticks = chart.xTicks.value.map((t: { text: string }) => t.text)
    expect(ticks.length).toBeGreaterThan(0)
    for (const t of ticks) expect(t).toMatch(/^\d\d:\d\d$/)
    const list = await inside(HistoryList, { store: { timeline: { value: { steps: [], at: 0 } } } })
    expect(list.timeTitle({ count: 2, firstTs: at - 10 * MIN, ts: at })).toMatch(/ 18:55 to 19:05$/)
    const wc = await inside(WidgetChallenges, { config: { wmId: 1, wmFlags: [], lastSynced: at, challenges: [], done: {} } })
    expect(wc.syncTitle.value).toBe('Sync from your profile (last 19:05)')
  })
  // One formatter (formatTimeOfDay): a screen with its own drifts by locale.
  it('no screen writes a time of day itself', () => {
    const root = path.resolve(__dirname, '../../src/web/woke')
    const own = (fs.readdirSync(root, { recursive: true }) as string[])
      .filter(f => /\.(ts|vue)$/.test(f) && /\.toLocaleTimeString\(|toLocaleString\('en-US', \{[^}]*hour/.test(fs.readFileSync(path.join(root, f), 'utf8')))
    expect(own).toEqual([])
  }, 60_000)
})
