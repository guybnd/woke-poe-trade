// Times and "ago" texts read the same on every screen, in both games
// (ui/format.ts): a time of day is 24 hour whatever the PC's locale.
import { describe, expect, it, vi } from 'vitest'
import { stubPage } from '../helpers/inside-component'
import type { UpdateInfo } from '@ipc/types'

stubPage()
vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], language: 'en' }), saveConfig: () => {}, saveConfigQuietly: () => {} }))

const { hostLine } = await import('@/web/woke/settings/update-check')
const { readAgo } = await import('@/web/woke/pob-builds/character')
const { clockOf } = await import('@/web/woke/net-worth/run-summary')

const MIN = 60_000
const AGO: Array<[number, string]> = [
  [-MIN, 'just now'], [20_000, 'just now'], [4 * MIN, '4 min ago'], [59 * MIN, '59 min ago'],
  [60 * MIN, '1 h ago'], [23 * 60 * MIN, '23 h ago'], [24 * 60 * MIN, '1 d ago'], [70 * 60 * MIN, '3 d ago']
]

describe('how long ago, written out', () => {
  it('the character read (PoE 1 and PoE 2 tabs) and the update check agree', () => {
    const now = 1_766_000_000_000
    for (const [ms, text] of AGO) {
      expect(readAgo(now - ms, now)).toBe(text)
      expect(hostLine({ state: 'update-not-available', checkedAt: now - ms } as UpdateInfo, now)?.text).toBe(`Up to date · checked ${text}`)
    }
  })
})

describe('map times in the run summary', () => {
  it('under an hour: minutes and seconds, to the nearest second', () => {
    expect([0, 59_600, 245_000, 59 * MIN].map(clockOf)).toEqual(['0:00', '1:00', '4:05', '59:00'])
  })
})
