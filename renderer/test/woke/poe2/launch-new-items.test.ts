// PoE 2 1.0's new items, from GGG's own list (scripts/poe2-1.0-filter-notes.json,
// pathofexile2.com/news/1420): our PoE 2 filter shows every new currency,
// augment, pinnacle key and coin at every Strictness while nothing prices
// them, and a new shield class's rare shows in maps.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import { settleDoc } from '@/web/woke/loot-filter/match'
import { LEVEL_IDS } from '@/web/woke/loot-filter/strictness'
import { NAMES, poe2Unpriced, setupPoe2Filter, teardownPoe2Filter, verdict } from '../../helpers/poe2/poe2-filter'

const notes = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../scripts/poe2-1.0-filter-notes.json'), 'utf8')) as { newItems: Record<string, string[]> }

const newCurrency = notes.newItems['Stackable Currency']
// Everything new that stacks or socketed into gear: currency, augments (soul
// cores, legacies), pinnacle keys, coins. Each with the class the game gives it.
const STACKED = ['Stackable Currency', 'Augment', 'Pinnacle Keys', 'Coin']
const newStacked = STACKED.flatMap(cls => (notes.newItems[cls] ?? []).map(name => ({ cls, name })))
const copy = (cls: string, rarity: string, base: string, extra: string[] = []) =>
  [`Item Class: ${cls}`, `Rarity: ${rarity}`, ...(rarity === 'Rare' ? ['Doom Grip'] : []), base, '--------', 'Item Level: 81', ...extra]

let docs: FilterDoc[]
beforeAll(async () => {
  await setupPoe2Filter()
  docs = LEVEL_IDS.map(l => settleDoc(poe2Unpriced(l)))
}, 60_000)
afterAll(teardownPoe2Filter)

describe('PoE 2 1.0 new items on launch day, with no prices', () => {
  it('GGG lists 18 new currencies and 16 other new stackables and augments', () => {
    expect(newCurrency).toHaveLength(18)
    expect(newCurrency).toContain('Crimson Iron')
    expect(newStacked).toHaveLength(34)
    expect(newStacked.map(i => i.name)).toEqual(expect.arrayContaining(['Soul Core of Vizoma', 'Legacy of Greentusk', "Sevira's First Signet", "Prospero's Coin"]))
  })

  it('shows every new currency, augment, key and coin at every Strictness', () => {
    // A name 1.0's game files don't have never drops under it.
    const real = newStacked.filter(i => NAMES.bases.has(i.name))
    expect(real.length).toBeGreaterThan(25)
    docs.forEach((doc, l) => {
      const hidden = real.filter(({ cls, name }) => verdict(doc, copy(cls, 'Currency', name, ['Stack Size: 1/20']), 80).visibility !== 'Show').map(i => i.name)
      expect(hidden, LEVEL_IDS[l]).toEqual([])
    })
  })

  it('a rare of each new shield class shows in maps up to Strict', () => {
    for (const lv of [0, 1, 2, 3]) {
      for (const [cls, base] of [['Tower Shields', 'Tawhoan Tower Shield'], ['Crest Shields', 'Blacksteel Crest Shield'], ['Targes', 'Golden Targe']]) {
        expect(verdict(docs[lv], copy(cls, 'Rare', base), 80).visibility, `${cls} at ${lv}`).toBe('Show')
      }
    }
  })
})
