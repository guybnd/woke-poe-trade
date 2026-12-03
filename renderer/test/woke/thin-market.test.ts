// One thin-market rule and one wording for the price check and the Market
// (WOKEPOET-906): shared/thin-market.ts. PoE 1 reads poe.ninja's missing days,
// PoE 2 its traded volume (real exchange rows from testing/fixtures/poe2-ninja).
import { afterAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { fixture } from '../helpers/game-data'
import { thinMark, thinText, thinTip, skipThinTitle, THIN_GAPS, THIN_VOLUME_DIV } from '@/web/woke/shared/thin-market'
import { ninjaDoubt } from '@/web/woke/shared/price-trust'
import { doubtText } from '@/web/woke/price-insight/ninja-trust'
import { thinTitle, isThin } from '@/web/woke/market/types'
import { parseDenseChunks } from '@/web/woke/market/parse'
import { parseCategory } from '@/web/woke/market/browser'
import { computeMovers } from '@/web/woke/market/analysis'

describe('thin-market rule', () => {
  afterAll(() => Data.useGameData('poe1'))

  it('PoE 1: 3 or more of 7 days without a price', () => {
    expect(THIN_GAPS).toBe(3)
    expect(thinMark({ gaps: 2 }, false)).toBeNull()
    expect(thinMark({ gaps: 3 }, false)).toEqual({ gaps: 3 })
    // A volume means nothing in PoE 1.
    expect(thinMark({ gaps: 0, vol: 0.001 }, false)).toBeNull()
  })

  it('PoE 2: under 0.05 div traded; no volume is never thin', () => {
    expect(THIN_VOLUME_DIV).toBe(0.05)
    expect(thinMark({ vol: 0.0312 }, true)).toEqual({ gaps: 0, vol: 0.0312 })
    expect(thinMark({ vol: 0.05 }, true)).toBeNull()
    expect(thinMark({ gaps: 7 }, true)).toBeNull()
  })

  it('one wording everywhere: the price check doubt, the Market hover', () => {
    expect(thinText({ gaps: 4 })).toBe('Thin market: poe.ninja had no price on 4 of the last 7 days, so one listing can set it.')
    expect(thinTitle({ gaps: 4 })).toBe(thinText({ gaps: 4 }))
    expect(doubtText({ kind: 'thin', gaps: 4 }, String)).toBe(thinText({ gaps: 4 }))
    expect(doubtText({ kind: 'thin', gaps: 0, vol: 0.0312 }, String)).toBe(thinText({ gaps: 0, vol: 0.0312 }))
    Data.useGameData('poe1')
    expect(thinTip({ gaps: 5 })).toBe(thinText({ gaps: 5 }))
    expect(thinTip({ gaps: 1 })).toBe(false)
    expect(skipThinTitle(false)).toContain('3 or more of the last 7 days')
    expect(skipThinTitle(true)).toContain('0.05 div traded')
  })

  it('the price check doubt and the Market agree on PoE 1', () => {
    Data.useGameData('poe1')
    // Priced on 3 of the last 7 days (4 gaps), steady: thin in both.
    const graph = [null, 0, null, null, 0, null, 0]
    const d = ninjaDoubt({ chaos: 10, graph, days: 7 })
    expect(d).toEqual({ kind: 'thin', gaps: 4 })
    expect(thinMark({ gaps: d!.kind === 'thin' ? d!.gaps : 0 }, false)).toEqual({ gaps: 4 })
    expect(isThin({ gaps: 4 })).toBe(true)
  })
})

describe('PoE 2 Market rows carry the volume (real poe.ninja exchange rows)', () => {
  afterAll(() => Data.useGameData('poe1'))

  it('Prices tab rows and snapshot items keep vol; thin ones are marked, not by gaps', async () => {
    Data.useGameData('poe2')
    const { exchangeBlock } = await import('@/web/background/poe2/ninja')
    const reply = JSON.parse(fixture('poe2-ninja/Currency.json'))
    const block = exchangeBlock('Currency', reply)!
    const chunk = { ns: 'ITEM', url: 'currency', lines: block }
    const rows = parseCategory('Currency', chunk, 7)
    const items = parseDenseChunks([chunk])
    expect(rows.length).toBeGreaterThan(5)
    const withVol = rows.filter(r => r.vol != null)
    expect(withVol.length).toBeGreaterThan(0)
    // The fixture has thin rows (two traded under 0.05 div).
    expect(withVol.filter(r => r.vol! < THIN_VOLUME_DIV).length).toBe(2)
    for (const r of withVol) {
      const item = items.find(i => i.name === r.name && i.variant === r.variant)!
      expect(item.vol).toBe(r.vol)
      expect(thinMark(r) != null).toBe(r.vol! < THIN_VOLUME_DIV)
      expect(thinMark(item) != null).toBe(r.vol! < THIN_VOLUME_DIV)
    }
    // Movers carry it too, and "Skip low confidence" reads the same rule.
    const then = items.map(i => ({ ...i, chaos: i.chaos * 2 }))
    const all = computeMovers(items, then, { minChaos: 0, limit: 10_000 })
    const kept = computeMovers(items, then, { minChaos: 0, limit: 10_000, hideThin: true })
    expect(kept.length).toBe(all.filter(m => !thinMark(m)).length)
  })
})
