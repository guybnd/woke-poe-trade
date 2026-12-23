// A tier you turned on and then moved the last item out of: the move comments
// it out, but "turn on" ran after it and wrote it live with an empty BaseType,
// which the game refuses.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { applyEdits, blocksOf } from '@/web/woke/loot-filter/edits'
import type { FilterEdit } from '@/web/woke/loot-filter/edits'
import { parseFilter, serializeFilter } from '@/web/woke/loot-filter/parse'
import { matchItem } from '@/web/woke/loot-filter/match'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import { FIXTURES } from '../helpers/game-data'
import { neverSink } from '../helpers/neversink'
import { facts } from '../helpers/filter-guard'

const POE1 = neverSink('3-STRICT')
const POE2 = zlib.gunzipSync(fs.readFileSync(path.join(FIXTURES, 'filters/neversink2/3-STRICT.filter.gz'))).toString('utf8')
const turnOn = (type: string, tier: string): FilterEdit => ({ id: 1, kind: 'visibility', type, tier, visibility: 'Show', on: true })
const move = (id: number, type: string, base: string, from: string, to: string): FilterEdit => ({ id, kind: 'move', type, base, from, to })
const edited = (text: string, edits: FilterEdit[]) => {
  const doc = parseFilter(text)
  const results = applyEdits(doc, edits)
  return { doc, results }
}
// A live line with nothing after BaseType.
const EMPTY = /^\s*BaseType\s*=*\s*$/m
const map = (baseType: string, mapTier: number) => facts({ itemClass: 'Maps', baseType, mapTier })

describe('a turned-on tier whose last item was moved out', () => {
  it('PoE 1: the Nightmare Map tier stays commented out, and the map follows its new tier', () => {
    const NIGHTMARE = 'maps->nightmare'
    const { doc, results } = edited(POE1, [turnOn(NIGHTMARE, 'nightmaremaps'), move(2, NIGHTMARE, 'Nightmare Map', 'nightmaremaps', 'valdomaps')])
    expect(results.map(r => r.ok)).toEqual([true, true])
    expect(blocksOf(doc, NIGHTMARE, 'nightmaremaps').map(b => b.disabled)).toEqual([true])
    expect(serializeFilter(doc)).not.toMatch(EMPTY)
    expect(validateFilter(doc)).toEqual([])
    expect(matchItem(doc, map('Nightmare Map', 17)).final?.block.tier).toBe('valdomaps')
    // No other map falls to the emptied tier.
    const plain = parseFilter(POE1)
    for (const m of [map('Map (Tier 16)', 16), map('Map (Tier 1)', 1), map('Vaal Temple Map', 16)]) {
      expect(matchItem(doc, m).final?.block.tier).toBe(matchItem(plain, m).final?.block.tier)
    }
  })

  it('PoE 2: the same for a one-essence tier', () => {
    const ESSENCE = 'currency->essence'
    const { doc } = edited(POE2, [turnOn(ESSENCE, 's'), move(2, ESSENCE, 'Essence of Hysteria', 's', 'a')])
    expect(blocksOf(doc, ESSENCE, 's').map(b => b.disabled)).toEqual([true])
    expect(serializeFilter(doc)).not.toMatch(EMPTY)
  })

  it('an item moved in keeps the tier on', () => {
    const NIGHTMARE = 'maps->nightmare'
    const { doc } = edited(POE1, [turnOn(NIGHTMARE, 'nightmaremaps'), move(2, NIGHTMARE, 'Nightmare Map', 'nightmaremaps', 'valdomaps'), move(3, NIGHTMARE, 'Shaper Guardian Map', 'shaperguardianmaps', 'nightmaremaps')])
    const [b] = blocksOf(doc, NIGHTMARE, 'nightmaremaps')
    expect(b.disabled).toBe(false)
    expect(b.conditions.find(c => c.key === 'BaseType')?.values).toEqual(['Shaper Guardian Map'])
  })

  it.each([
    ['PoE 1', POE1, 'chancing', 't2'],
    ['PoE 2', POE2, 'chancing', 'chanceany']
  ])('%s: a tier the file ships off still turns on', (_game, text, type, tier) => {
    expect(blocksOf(parseFilter(text), type, tier).map(b => b.disabled)).toEqual([true])
    const { doc } = edited(text, [turnOn(type, tier)])
    expect(blocksOf(doc, type, tier).map(b => b.disabled)).toEqual([false])
  })
})
