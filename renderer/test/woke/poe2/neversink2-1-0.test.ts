// NeverSink's PoE 2 filter 1.0.0 (testing/fixtures/filters/neversink2-1.0),
// the file the app downloads from PoE 2's 1.0 launch, beside our own PoE 2
// filter. His file is ideas only: nothing here copies it. These
// pin what 1.0 brought: its new stackables, assassin coins, wombgifts and new
// gear bases must not be hidden by ours where his file shows them.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import zlib from 'zlib'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { matchItem, settleDoc } from '@/web/woke/loot-filter/match'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { NAMES, poe2Unpriced, setupPoe2Filter, teardownPoe2Filter } from '../../helpers/poe2/poe2-filter'

const FIX = path.join(__dirname, '../../../../testing/fixtures')
const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']
const ns10 = LEVELS.map(l => parseFilter(zlib.gunzipSync(fs.readFileSync(path.join(FIX, `filters/neversink2-1.0/${l}.filter.gz`))).toString('utf8')))

// No prices: a brand-new league's first hours, before poe.ninja has any.
let own: FilterDoc[]
beforeAll(async () => {
  await setupPoe2Filter()
  own = LEVELS.map(l => settleDoc(poe2Unpriced(l)))
}, 60_000)
afterAll(teardownPoe2Filter)

const copy = (cls: string, rarity: string, name: string, extra: string[] = []) =>
  ({ ...itemFacts([`Item Class: ${cls}`, `Rarity: ${rarity}`, name, '--------', ...extra, 'Item Level: 82'].join('\n'), null), areaLevel: 80 })
const hides = (doc: FilterDoc, it: ReturnType<typeof copy>) => matchItem(doc, it).visibility === 'Hide'

describe('NeverSink 2 1.0.0 beside our own PoE 2 filter', () => {
  it('reads every level of his 1.0 file, with its new 1.0 rules', () => {
    for (const doc of ns10) {
      expect(doc.blocks.length).toBeGreaterThan(300)
      const types = new Set(doc.blocks.map(b => b.type))
      expect(types.has('specialcurrency->wombgifts')).toBe(true)
      expect(types.has('xenotiering')).toBe(true)
    }
  })

  const NEW_10 = (): Array<[string, ReturnType<typeof copy>]> => [
    ["Prospero's Coin", copy('Coin', 'Normal', "Prospero's Coin")],
    ['Revelatory Wombgift', copy('Wombgifts', 'Normal', 'Revelatory Wombgift')],
    ...['Eternal Gold', 'Bloodvial of Eldra', 'Sovereign Iron', 'Crimson Iron']
      .map(n => [n, copy('Stackable Currency', 'Currency', n, ['Stack Size: 1/20', '--------'])] as [string, ReturnType<typeof copy>])
  ]

  it('never hides a new 1.0 stackable, coin or wombgift his file shows', () => {
    for (let l = 0; l < LEVELS.length; l++) {
      for (const [name, it] of NEW_10()) {
        expect(NAMES.bases.has(name), name).toBe(true)
        if (!hides(ns10[l], it)) expect(hides(own[l], it), `${LEVELS[l]} ${name}`).toBe(false)
      }
    }
  })

  it('shows a rare on a new 1.0 base wherever his file ranks it and shows it', () => {
    const rare = (cls: string, base: string) => copy(cls, 'Rare', `Doom Bane\n${base}`)
    const NEW_BASES: Array<[string, string]> = [
      ['One Hand Swords', 'Ancestral Sword'], ['Daggers', 'Crescent Dagger'], ['Traps', 'Mechanised Trap'],
      ['Two Hand Swords', 'Tyrant Blade'], ['Tower Shields', 'Blacksteel Tower Shield'], ['Targes', 'Grand Targe']
    ]
    for (let l = 0; l < LEVELS.length; l++) {
      for (const [cls, base] of NEW_BASES) {
        const it = rare(cls, base)
        if (!hides(ns10[l], it)) expect(hides(own[l], it), `${LEVELS[l]} ${base}`).toBe(false)
      }
    }
  })
})
