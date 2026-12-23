// The Jewel searcher's Rare jewels tab (WOKEPOET-1066), PoE 1 side: the mod
// list from public/data/jewel-mods.json, tags, the trade search, and a real
// Cobalt Jewel's lines mapping to the trade ids the price check uses.
// PoE 2: poe2/rare-jewels.test.ts.
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it } from 'vitest'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'
import { POOLS, mergeTiers, rareMods, searchWords, shownMods, textMatches, wording } from '@/web/woke/megalo/rare/pool'
import type { JewelModFile } from '@/web/woke/megalo/rare/pool'
import { tagsFromBuild, tagsOf } from '@/web/woke/megalo/rare/tags'
import { bestTotal, noJewelFits, onlyJewel, rareQuery, searchBase } from '@/web/woke/megalo/rare/query'
import { rareStat, rareStatId } from '@/web/woke/megalo/rare/trade'
import { initMegaloWidget, jewelTabs } from '@/web/woke/megalo/widget'

const file = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/jewel-mods.json'), 'utf8')) as JewelModFile
const jewels = rareMods(file, POOLS.poe1.jewels)
const abyss = rareMods(file, POOLS.poe1.alt)
const find = (list: typeof jewels, words: string) => list.find(m => wording(m.text) === words)!

beforeAll(loadGameData)

describe('Rare jewels tab, PoE 1', () => {
  it('is the third tab in both games, starting on plain jewels with Weight', () => {
    expect(jewelTabs(false)).toEqual(['megalo', 'forbidden', 'rare', 'timeless'])
    expect(jewelTabs(true)).toEqual(['megalo', 'pale', 'rare'])
    const w = initMegaloWidget(1)
    expect(w.rare.poe1).toEqual({ pool: 'jewels', tags: null, picks: {}, mode: 'weight', need: 2, minWeight: null, maxDiv: null })
    expect(w.rare.saved).toEqual({})
  })

  it('lists every base: Crimson, Viridian, Cobalt; the Abyss pool the four Eyes', () => {
    for (const c of [...POOLS.poe1.jewels.cols, ...POOLS.poe1.alt.cols]) expect(file.classes[c.kind]?.mods.length, c.kind).toBeGreaterThan(50)
    expect(jewels.length).toBeGreaterThan(100)
    expect(abyss.length).toBeGreaterThan(80)
  })

  it('a mod is one row with the jewels that roll it', () => {
    const spell = find(jewels, '#% increased Spell Damage')
    expect(spell.text).toBe('(10-12)% increased Spell Damage')
    expect(spell.kinds).toEqual(['Cobalt_Jewel'])
    expect(spell.gen).toBe('suffix')
    expect(spell.tags).toEqual(['Caster'])
    const life = find(jewels, '#% increased maximum Life')
    expect(life.kinds).toEqual(['Crimson_Jewel', 'Viridian_Jewel', 'Cobalt_Jewel'])
    // Abyss mods stay on Abyss jewels.
    expect(jewels.some(m => wording(m.text) === '# to maximum Life')).toBe(false)
  })

  it("merges an Abyss mod's tiers into one range", () => {
    const life = find(abyss, '# to maximum Life')
    expect(life.text).toBe('+(21-40) to maximum Life')
    expect([life.lo, life.hi]).toEqual([21, 40])
    // The site's value for "Adds # to #" is the average of the two numbers.
    const phys = find(abyss, 'Adds # to # Physical Damage to Attacks')
    expect([phys.lo, phys.hi]).toEqual([2, 6])
    expect(find(abyss, 'Adds # to # Physical Damage to Attacks').text).toBe('Adds (1-5) to (3-7) Physical Damage to Attacks')
    expect(mergeTiers(['+2% Chance', '+(3-4)% Chance'])).toBe('+(2-4)% Chance')
  })

  it('the search finds every word in any order, case ignored, across all tags', () => {
    const hits = (q: string) => jewels.filter(m => textMatches(m.text, searchWords(q))).map(m => wording(m.text))
    expect(hits('crit multi')).toContain('#% to Global Critical Strike Multiplier')
    expect(hits('SPELL damage staff')).toContain('#% increased Spell Damage while wielding a Staff')
    expect(hits('SPELL damage staff').every(w => /staff/i.test(w))).toBe(true)
    expect(hits('  ')).toHaveLength(jewels.length)
    expect(hits('nonsense words')).toEqual([])
  })

  it('tags by what the line names, with Energy Shield never read as a shield', () => {
    expect(tagsOf('(6-8)% increased maximum Energy Shield')).toEqual(['Defence'])
    expect(tagsOf('+(2-3)% Chance to Block Spell Damage while holding a Shield')).toEqual(['Attack', 'Caster', 'Defence'])
    expect(tagsOf('(10-14)% increased Fire Damage')).toEqual(['Fire'])
    expect(tagsOf('Damage Penetrates 5% Cold Resistance')).toEqual(['Cold'])
    expect(tagsOf('Minions have (8-12)% increased maximum Life')).toContain('Minion')
    expect(tagsFromBuild(['Spells', 'Fire', 'Crit'])).toEqual(['Caster', 'Fire', 'Critical'])
    expect(shownMods(jewels, ['Caster']).every(m => m.tags.includes('Caster'))).toBe(true)
  })

  it("a real Cobalt Jewel's lines are rows Cobalt rolls, with the parser's trade ids", () => {
    const item = parseItem(fixture('items/rare-jewel-cobalt.txt'))
    const lines = item.statsByType.map(s => ({ ref: s.stat.ref, id: s.stat.trade.ids.explicit?.[0] }))
    expect(lines.length).toBe(4)
    for (const l of lines) {
      const row = jewels.find(m => wording(m.text) === l.ref.replace(/[+-]?#/g, '#'))
      expect(row, l.ref).toBeTruthy()
      expect(row!.kinds).toContain('Cobalt_Jewel')
      expect(rareStatId(row!.text), l.ref).toBe(l.id)
    }
  })

  it('a "reduced" line the site stores as negative "increased" is searched the other way round', () => {
    const bleed = jewels.find(m => /reduced Bleed Duration on you$/.test(m.text))!
    expect(rareStat(bleed.text)).toEqual({ id: expect.stringMatching(/^explicit\./), flip: true })
    expect(rareStat(find(jewels, '#% increased Spell Damage').text)!.flip).toBe(false)
    const q = rareQuery([{ statId: 'explicit.bleed', flip: true, min: 30, weight: 2, must: false }], { mode: 'weight', need: 1, minWeight: null, maxDiv: null, category: 'jewel.base' })
    expect(q.stats).toEqual([{ type: 'weight2', filters: [{ id: 'explicit.bleed', value: { max: -30, weight: -2 }, disabled: false }] }])
  })

  it('searches with Must as a hard filter, raw weights and each Min', () => {
    const q = rareQuery([
      { statId: 'explicit.spell', min: 11, weight: 1, must: true },
      { statId: 'explicit.cast', min: null, weight: 5, must: false }
    ], { mode: 'weight', need: 2, minWeight: 20, maxDiv: 3, category: 'jewel.base', type: 'Cobalt Jewel' })
    expect(q.type).toBe('Cobalt Jewel')
    expect(q.stats).toEqual([
      { type: 'and', filters: [{ id: 'explicit.spell', value: { min: 11 }, disabled: false }] },
      { type: 'weight', value: { min: 20 }, filters: [{ id: 'explicit.spell', value: { min: 11, weight: 1 }, disabled: false }, { id: 'explicit.cast', value: { weight: 5 }, disabled: false }] }
    ])
    expect(q.filters).toEqual({
      type_filters: { filters: { category: { option: 'jewel.base' }, rarity: { option: 'nonunique' } } },
      trade_filters: { filters: { price: { max: 3, option: 'divine' } } }
    })
    const count = rareQuery([{ statId: 'a', min: 5, weight: 1, must: false }, { statId: 'b', min: null, weight: 1, must: false }], { mode: 'count', need: 1, minWeight: null, maxDiv: null, category: 'jewel.abyss' })
    expect(count.stats).toEqual([{ type: 'count', value: { min: 1 }, filters: [{ id: 'a', value: { min: 5 }, disabled: false }, { id: 'b', disabled: false }] }])
    expect(count.type).toBeUndefined()
  })

  it('names the one jewel that rolls every tick, and says when none does', () => {
    const spell = find(jewels, '#% increased Spell Damage')
    const life = find(jewels, '#% increased maximum Life')
    expect(onlyJewel([spell, life], POOLS.poe1.jewels)?.base).toBe('Cobalt Jewel')
    expect(onlyJewel([life], POOLS.poe1.jewels)).toBeUndefined()
    const strOnly = jewels.find(m => m.kinds.length === 1 && m.kinds[0] === 'Crimson_Jewel')!
    expect(noJewelFits([spell, strOnly], POOLS.poe1.jewels)).toBe(true)
    expect(searchBase([spell], POOLS.poe1.jewels)).toBe('Cobalt Jewel')
    expect(bestTotal([{ hi: 12, weight: 1 }, { hi: 4, weight: 5 }])).toBe(32)
  })
})
