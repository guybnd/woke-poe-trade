// The Jewel searcher's Rare jewels tab (WOKEPOET-1066), PoE 2 side: Ruby,
// Emerald and Sapphire from poe2/mod-tiers.json (Diamond rolls all three),
// the Time-Lost pool, and a real Ruby's lines mapping to trade2's ids.
// PoE 1: ../rare-jewels.test.ts.
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'
import { POOLS, rareMods, wording } from '@/web/woke/megalo/rare/pool'
import type { JewelModFile } from '@/web/woke/megalo/rare/pool'
import { onlyJewel, rareQuery, searchBase } from '@/web/woke/megalo/rare/query'
import { rareStatId } from '@/web/woke/megalo/rare/trade'

const file = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../public/data/poe2/mod-tiers.json'), 'utf8')) as JewelModFile
const jewels = rareMods(file, POOLS.poe2.jewels)
const timeLost = rareMods(file, POOLS.poe2.alt)
const byWords = (list: typeof jewels, w: string) => list.find(m => wording(m.text) === w)

beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en') })

describe('Rare jewels tab, PoE 2', () => {
  it('reads Ruby, Emerald and Sapphire; Diamond rolls the three pools together', () => {
    for (const c of [...POOLS.poe2.jewels.cols, ...POOLS.poe2.alt.cols]) expect(file.classes[c.kind]?.mods.length, c.kind).toBeGreaterThan(40)
    const diamond = new Set(file.classes.Diamond.mods.map(m => `${m[0]}|${wording(file.texts[m[3]])}`))
    expect(jewels.every(m => diamond.has(m.key.replace(/^prefix/, '1').replace(/^suffix/, '2')))).toBe(true)
    expect(jewels.length).toBeGreaterThan(80)
  })

  it('the Time-Lost pool is the radius mods', () => {
    expect(timeLost.length).toBeGreaterThan(40)
    expect(timeLost.some(m => /in Radius/.test(m.text))).toBe(true)
    expect(jewels.some(m => /in Radius/.test(m.text))).toBe(false)
  })

  it("a real Ruby's four lines are rows Ruby rolls, with trade2's ids, tagged", () => {
    const item = parseItem(fixture('poe2/RareRubyJewel.txt'))
    const lines = item.statsByType.map(s => ({ ref: s.stat.ref, id: s.stat.trade.ids.explicit?.[0] }))
    expect(lines.length).toBe(4)
    for (const l of lines) {
      const row = byWords(jewels, l.ref.replace(/[+-]?#/g, '#'))
      expect(row, l.ref).toBeTruthy()
      expect(row!.kinds).toContain('Ruby')
      expect(rareStatId(row!.text), l.ref).toBe(l.id)
    }
    expect(byWords(jewels, '#% increased Attack Damage')!.tags).toContain('Attack')
    expect(byWords(jewels, '#% increased Critical Damage Bonus')!.tags).toContain('Critical')
    expect(byWords(jewels, '#% increased Bleeding Duration')!.tags).toEqual(['Physical', 'Ailment'])
  })

  it('searches the jewel category with no base: Diamond rolls what one jewel does', () => {
    const attack = byWords(jewels, '#% increased Attack Damage')!
    const rubyOnly = jewels.find(m => m.kinds.length === 1 && m.kinds[0] === 'Ruby')!
    expect(onlyJewel([rubyOnly], POOLS.poe2.jewels)?.base).toBe('Ruby')
    expect(searchBase([rubyOnly], POOLS.poe2.jewels)).toBeUndefined()
    const q = rareQuery([{ statId: rareStatId(attack.text)!, min: 10, weight: 1, must: false }], { mode: 'count', need: 1, minWeight: null, maxDiv: null, category: 'jewel', type: searchBase([attack], POOLS.poe2.jewels) })
    expect(q.type).toBeUndefined()
    expect(q.filters.type_filters.filters.category.option).toBe('jewel')
    expect(q.stats[0].filters[0]).toEqual({ id: rareStatId(attack.text), value: { min: 10 }, disabled: false })
  })
})
