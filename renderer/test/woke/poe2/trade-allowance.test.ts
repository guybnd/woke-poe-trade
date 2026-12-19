// The trade allowance card in PoE 2 (WOKEPOET-942): real PoE 2 items give the
// price check's item types, and with the stash sync on, its categories show
// with Exclude, the advice names it, and the lockout's why offers the pause.
import { beforeAll, describe, expect, it, vi } from 'vitest'
import * as Data from '@/assets/data'
import type { WokeTradeAllowance } from '@ipc/woke-ops'
import { fixture, parseItem } from '../../helpers/game-data'

vi.mock('@/web/background/IPC', () => ({ MainProcess: { onEvent: () => {}, sendEvent: () => {}, connected: true }, Host: {} }))

/* eslint-disable import-x/first */
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { tradeTypeLabel } from '@/web/woke/trade-allowance/type-label'
import { cardFor, lockWhy } from '@/web/woke/trade-allowance/allowance'
/* eslint-enable import-x/first */

const NOW = Date.UTC(2026, 11, 8, 7)
const calls = (searches: number, fetches: number) => ({ searches, fetches })
const LABELS = { gem: 'Gems', currency: 'Currency', weapon: 'Weapons', map: 'Waystones' }

function poe2Allowance (): WokeTradeAllowance {
  const w = (rule: string, max: number, period: number, hits: number) => ({ rule, max, period, penalty: 60, hits, share: hits / max })
  const fetchW = [w('Ip', 12, 4, 2), w('Ip', 100, 300, 64)]
  const searchW = [w('Ip', 15, 60, 16), w('Ip', 60, 300, 20)]
  return {
    at: NOW,
    search: { policy: 'trade-search-request-limit', readAt: NOW - 2000, windows: searchW, fullest: searchW[0], blockedUntil: NOW + 58_000 },
    fetch: { policy: 'trade-fetch-request-limit', readAt: NOW - 20_000, windows: fetchW, fullest: fetchW[1], blockedUntil: null },
    usage: [
      { period: 60, bySource: { 'overlay': calls(12, 0), 'stash-sync': calls(4, 0) }, byCategory: {}, byTool: { 'price-check': calls(11, 0), 'stash-sync': calls(4, 0), 'other': calls(1, 0) }, byType: [] },
      {
        period: 300,
        bySource: { 'overlay': calls(16, 26), 'stash-sync': calls(4, 30) },
        byCategory: { gem: calls(0, 18), currency: calls(0, 8) },
        byTool: { 'price-check': calls(4, 26), 'stash-sync': calls(4, 30), 'other': calls(0, 4) },
        byType: [
          { tool: 'stash-sync', key: 'gem', searches: 0, fetches: 18 },
          { tool: 'price-check', key: 'Rare flails', searches: 4, fetches: 16 },
          { tool: 'stash-sync', key: 'currency', searches: 0, fetches: 8 },
          { tool: 'price-check', key: '=The Eternal Spark', searches: 1, fetches: 4 }
        ]
      }
    ]
  }
}

describe('trade allowance, PoE 2', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })

  it('names real PoE 2 items', () => {
    expect(tradeTypeLabel(parseItem(fixture('poe2/RareFlail.txt')))).toBe('Rare flails')
    expect(tradeTypeLabel(parseItem(fixture('poe2/LineageSupportGem.txt')))).toBe('Skill gems')
    expect(tradeTypeLabel(parseItem(fixture('poe2/UniqueItem.txt')))).toBe('=The Eternal Spark')
    expect(tradeTypeLabel(parseItem(fixture('poe2/RareFocus.txt')))).toBe('Rare foci')
  })

  it('shows the sync beside price checks, with Exclude on its types only', () => {
    const c = cardFor(poe2Allowance(), 'fetch', LABELS, NOW, true)!
    expect(c.tools.map(t => `${t.label} ${t.n}`)).toEqual(['Price check 26', 'Stash sync 30', 'Other tools 4'])
    expect(c.types.map(t => `${t.label} ${t.n} ${t.canExclude ? 'Exclude' : '-'}`)).toEqual([
      'Gems 18 Exclude', 'Rare flails 16 -', 'Currency 8 Exclude', 'The Eternal Spark 4 -'
    ])
    expect(c.advice[0]).toBe('Stash sync used 30 of these 64, most on gems (18). Exclude a type below, or pause the sync.')
    // Its chip names the sync and its top type, with Exclude for that type.
    expect(c.tips[0]).toMatchObject({ kind: 'sync', short: 'sync 30 · gems 18', exclude: { key: 'gem', label: 'Gems' } })
    expect(c.syncShare).toBeCloseTo(30 / 60)
  })

  it('with the sync off, its row stays only if it made calls', () => {
    const a = poe2Allowance()
    a.usage[1].byTool['stash-sync'] = calls(0, 0)
    const c = cardFor(a, 'fetch', LABELS, NOW, false)!
    expect(c.tools.map(t => t.tool)).toEqual(['price-check', 'other'])
  })

  it('a lockout names the limit and the stash sync share', () => {
    expect(lockWhy(poe2Allowance())).toEqual({ line: '16 searches in 1 min (limit 15): 11 price checks, 4 stash sync, 1 other.', sync: 4 })
  })
})
