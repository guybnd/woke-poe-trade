// Guy 2026-12-24: Breach Rings and every exotic base show at every Strictness,
// in every rarity, in both games: they only drop where you went looking for them.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { matchItem } from '@/web/woke/loot-filter/match'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import type { ItemFacts } from '@/web/woke/loot-filter/item-facts'
import { baseRankTable } from '@/web/woke/loot-filter/base-ranks'
import { baseFacts } from '@/web/woke/loot-filter/base-facts'
import { baseInfo } from '@/web/woke/loot-filter/gear-bases'
import { loadOwnTables } from '@/web/woke/loot-filter/own-lists'
import { facts2 } from '@/web/woke/loot-filter/item-lists2'
import { defaultWeights, normalizeWeights } from '@/web/woke/loot-filter/weight-settings'
import type { TuningId } from '@/web/woke/loot-filter/tuning'
import { loadGameData } from '../../helpers/game-data'
import { ownFilter } from '../../helpers/own-filter'
import { poe2Filter, setupPoe2Filter, teardownPoe2Filter } from '../../helpers/poe2/poe2-filter'

const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const TUNINGS: TuningId[] = ['std', 'woke']
const STATES: Array<[string, Partial<ItemFacts>]> = [
  ['plain', {}],
  ['corrupted', { corrupted: true }],
  ['mirrored', { mirrored: true }],
  ['identified', { identified: true }]
]

// Every exotic base, as it drops: rarity by area by state. The lowest map area
// scores least, so higher ones show it too.
function drops (areas: number[]): Array<{ label: string, facts: ItemFacts }> {
  const t = baseRankTable()
  const out: Array<{ label: string, facts: ItemFacts }> = []
  for (const base of [...t.x1, ...t.x2]) {
    const { cls, dropLevel } = baseInfo(base)
    const [, width, height] = baseFacts(base) ?? [1, 1, 1]
    for (const area of areas) {
      // A base never drops under its own level.
      if ((dropLevel ?? 0) > area) continue
      for (const rarity of ['Normal', 'Magic', 'Rare'] as const) {
        for (const [state, more] of STATES) {
          out.push({
            label: `${base} (${cls}) ${rarity} ${state} area ${area}`,
            facts: { ...facts2({ name: base, baseType: base, itemClass: cls ?? undefined, rarity, itemLevel: area, identified: rarity === 'Normal', corrupted: false, mirrored: false, unidentifiedItemTier: rarity === 'Normal' ? 0 : 1, quality: 0, socketCount: 0, width, height }), areaLevel: area, ...more } as ItemFacts
          })
        }
      }
    }
  }
  return out
}
const hidden = (doc: FilterDoc, items: ReturnType<typeof drops>) => items.filter(x => matchItem(doc, x.facts, { brief: true }).visibility !== 'Show').map(x => x.label)

describe('exotic bases always show', () => {
  it('PoE 1: every one, Breach Ring too, at every level', async () => {
    await loadGameData(); await loadOwnTables()
    expect(baseRankTable().x2).toContain('Breach Ring')
    const items = drops([45, 60, 68])
    expect(items.length).toBeGreaterThan(2500)
    for (const tuning of TUNINGS) for (const l of LEVELS) expect(hidden(ownFilter(l, undefined, {}, tuning), items), `${tuning} ${l}`).toEqual([])
  }, 120_000)

  describe('PoE 2', () => {
    beforeAll(setupPoe2Filter, 60_000)
    afterAll(teardownPoe2Filter)
    it('every one, Breach Ring too, at every level', () => {
      expect(baseRankTable().x2).toContain('Breach Ring')
      const items = drops([45, 60, 65])
      expect(items.length).toBeGreaterThan(700)
      for (const tuning of TUNINGS) for (const l of LEVELS) expect(hidden(poe2Filter(l, p => { p.currency.tuning = tuning }), items), `${tuning} ${l}`).toEqual([])
    }, 120_000)
  })

  it('a saved filter takes it once; unpinned after that stays unpinned', () => {
    const old = { ...defaultWeights(), v: 12, always: ['xsock' as const] }
    expect(normalizeWeights(old).always).toEqual(['xsock', 'x1', 'x2'])
    expect(normalizeWeights({ ...old, always: [] }).always).toEqual(['x1', 'x2'])
    expect(normalizeWeights({ ...defaultWeights(), always: [] }).always).toEqual([])
    expect(normalizeWeights(old, { restored: true }).always).toEqual(['xsock'])
  })
})
