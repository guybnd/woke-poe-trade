// The Jewel searcher's Rare jewels tab (WOKEPOET-1066), PoE 2 side: Ruby,
// Emerald and Sapphire from poe2/mod-tiers.json (Diamond rolls all three),
// the Time-Lost pool, and a real Ruby's lines mapping to trade2's ids.
// PoE 1: ../rare-jewels.test.ts.
import fs from 'fs'
import path from 'path'
import { beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { FIXTURES, fixture, parseItem } from '../../helpers/game-data'
import { POOLS, rareMods, shownMods, wording } from '@/web/woke/megalo/rare/pool'
import type { RareSource, JewelEmotionFile, JewelModFile } from '@/web/woke/megalo/rare/pool'
import { bestTotal, mustMatch, noJewelFits, onlyJewel, rareQuery, searchBase } from '@/web/woke/megalo/rare/query'
import { rareStatId as statId } from '@/web/woke/megalo/rare/trade'
import { explicitPool, type ExplicitPoolsFile } from '@/web/woke/price-insight/explicit-pools'
import { ItemCategory } from '@/parser'

const file = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../public/data/poe2/mod-tiers.json'), 'utf8')) as JewelModFile
const jewelIds = explicitPool(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../public/data/poe2/explicit-pools.json'), 'utf8')) as ExplicitPoolsFile, ItemCategory.Jewel)!
const rareStatId = (text: string, source?: RareSource) => statId(text, source, jewelIds)
const jewels = rareMods(file, POOLS.poe2.jewels)
const timeLost = rareMods(file, POOLS.poe2.alt)
const byWords = (list: typeof jewels, w: string) => list.find(m => wording(m.text) === w)

beforeAll(async () => { Data.useGameData('poe2'); await Data.init('en') })

describe('Rare jewels tab, PoE 2', () => {
  it('reads Ruby, Emerald and Sapphire; Diamond rolls the three pools together', () => {
    for (const c of [...POOLS.poe2.jewels.cols, ...POOLS.poe2.alt.cols]) expect(file.classes[c.kind]?.mods.length, c.kind).toBeGreaterThan(40)
    const diamond = new Set(file.classes.Diamond.mods.map(m => `${m[0]}|${wording(file.texts[m[3]])}`))
    expect(jewels.filter(m => m.source === 'roll').every(m => diamond.has(m.key.replace(/^prefix/, '1').replace(/^suffix/, '2')))).toBe(true)
    expect(jewels.length).toBeGreaterThan(80)
  })

  it('the Time-Lost pool is the radius mods', () => {
    expect(timeLost.length).toBeGreaterThan(40)
    expect(timeLost.some(m => /in Radius/.test(m.text))).toBe(true)
    expect(jewels.some(m => /in Radius/.test(m.text))).toBe(false)
  })

  it('Time-Lost lines about the radius itself show whatever tags are lit, and search', () => {
    const effects = timeLost.filter(m => /^\(\d+-\d+\)% increased Effect of (Small|Notable) Passive Skills in Radius$/.test(m.text) && m.source === 'roll')
    expect(effects.length).toBe(2)
    const shown = shownMods(timeLost, ['Physical'])
    for (const m of effects) {
      expect(m.tags, m.text).toEqual(['Meta'])
      expect(shown, m.text).toContain(m)
      expect(rareStatId(m.text, m.source), m.text).toMatch(/^explicit\.stat_(1060572482|4234573345)$/)
    }
    // A line that grants Area of Effect is still Area, and still hides with Physical lit.
    const area = timeLost.find(m => /also grant .*Area of Effect/.test(m.text))!
    expect(area.tags).toContain('Area')
    expect(shown).not.toContain(area)
  })

  it("a real Ruby's four lines are rows Ruby rolls, with trade2's ids, tagged", () => {
    const item = parseItem(fixture('poe2/RareRubyJewel.txt'))
    const lines = item.statsByType.map(s => ({ ref: s.stat.ref, ids: s.stat.trade.ids.explicit }))
    expect(lines.length).toBe(4)
    for (const l of lines) {
      const row = byWords(jewels, l.ref.replace(/[+-]?#/g, '#'))
      expect(row, l.ref).toBeTruthy()
      expect(row!.kinds).toContain('Ruby')
      expect(l.ids, l.ref).toContain(rareStatId(row!.text))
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

// A player's Ruby (20 Dec): a Liquid Emotion's crafted "Delirious" prefix and a
// desecrated "of the Abyss" suffix, neither of which the tab listed.
describe('Rare jewels tab, PoE 2: desecrated and instilled mods', () => {
  const emotions = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../public/data/poe2/emotions.json'), 'utf8')) as JewelEmotionFile
  const all = rareMods(file, POOLS.poe2.jewels, emotions)
  const allTimeLost = rareMods(file, POOLS.poe2.alt, emotions)
  const row = (list: typeof all, source: string, w: string) => list.find(m => m.source === source && wording(m.text) === w)

  it("a real Ruby's crafted and desecrated lines are rows, searched by their own trade ids", () => {
    const item = parseItem(fixture('poe2/RareRubyInstilled.txt'))
    expect(item.statsByType.map(s => s.stat.ref)).toEqual(expect.arrayContaining(['#% increased Effect of Suffixes', '#% increased Strength']))
    const delirious = row(all, 'instilled', '#% increased Effect of Suffixes')!
    expect(delirious.gen).toBe('prefix')
    expect(delirious.text).toBe('(40-60)% increased Effect of Suffixes')
    expect(delirious.kinds).toEqual(['Ruby', 'Emerald', 'Sapphire'])
    expect(delirious.emotions).toContain('Potent Liquid Ferocity')
    expect(rareStatId(delirious.text, delirious.source)).toBe('crafted.stat_2475221757')
    const str = row(all, 'desecrated', '#% increased Strength')!
    expect(str.gen).toBe('suffix')
    expect(str.kinds).toContain('Ruby')
    expect(rareStatId(str.text, str.source)).toBe('desecrated.stat_734614379')
    // The two normal rolls still search as explicit.
    expect(rareStatId(byWords(all, '#% increased Melee Damage')!.text)).toMatch(/^explicit\./)
  })

  it('Liquid Emotion lines that change the jewel itself are Meta and always show', () => {
    for (const w of ['increased Effect of Suffixes', 'increased Effect of Prefixes', '+1 Suffix Modifier allowed', '+1 Prefix Modifier allowed']) {
      const m = all.find(x => x.source === 'instilled' && x.text.endsWith(w))
      expect(m, w).toBeTruthy()
      expect(m!.tags, w).toEqual(['Meta'])
      expect(shownMods(all, ['Caster']), w).toContain(m)
    }
    // Nothing a build wants by its words is Meta.
    expect(all.filter(m => m.tags.includes('Meta')).every(m => /Effect of|allowed/.test(m.text))).toBe(true)
  })

  it('keeps normal rolls apart from the same wording instilled, and keys normal rows as before', () => {
    for (const m of all.filter(m => m.source === 'roll')) expect(m.key).toBe(`${m.gen}|${wording(m.text)}`)
    expect(all.filter(m => m.source === 'roll').length).toBeGreaterThan(80)
    const armour = all.filter(m => wording(m.text) === '#% increased Armour')
    expect(new Set(armour.map(m => m.key)).size).toBe(armour.length)
    expect(all.find(m => m.source === 'instilled' && /Armour/.test(m.text))!.key).toMatch(/\|instilled$/)
  })

  it('Time-Lost jewels take the Ancient emotions and their own desecrated radius mods', () => {
    const tl = allTimeLost.filter(m => m.source === 'instilled')
    expect(tl.length).toBeGreaterThan(5)
    expect(tl.filter(m => /in Radius/.test(m.text)).length).toBeGreaterThan(tl.length - 3)
    expect(tl.every(m => m.emotions!.every(e => e.startsWith('Ancient')))).toBe(true)
    expect(allTimeLost.some(m => m.source === 'desecrated' && /in Radius/.test(m.text))).toBe(true)
    expect(all.filter(m => m.source !== 'roll').some(m => /in Radius/.test(m.text))).toBe(false)
  })

  it('every instilled row, and every plain jewel desecrated row, finds a trade stat', () => {
    // Two wrapped "transformed to apply to" stats match on their whole text.
    expect(allTimeLost.filter(m => m.source === 'instilled' && m.text.includes('\n') && /transformed/.test(m.text)).every(m => rareStatId(m.text, m.source))).toBe(true)
    const missing = [...all, ...allTimeLost.filter(m => m.source === 'instilled')].filter(m => m.source !== 'roll' && !rareStatId(m.text, m.source)).map(m => m.text)
    expect(missing).toEqual([])
  })

  it('every row searches a stat jewels can have, never a local one', () => {
    const labels = new Map((JSON.parse(fs.readFileSync(path.join(FIXTURES, 'poe2-trade2/stats.json'), 'utf8')) as Array<[string, string]>))
    // Trade stats with the same words, "(Local)" ones among them.
    const words = (id: string) => `${id.split('.')[0]} ${labels.get(id)?.replace(/ \((Local|Jewel|Global)\)$/, '')}`
    const twins = new Map<string, number>()
    for (const id of labels.keys()) twins.set(words(id), (twins.get(words(id)) ?? 0) + 1)
    const rows = [...all, ...allTimeLost]
    const wrong = rows.flatMap(m => {
      const id = rareStatId(m.text, m.source)
      const label = id && labels.get(id)
      // The game files' jewel pool has it; what the pool lists otherwise
      // (Time-Lost's "in Radius also grant", instilled) has words of its own.
      const ok = id && !label?.endsWith('(Local)') && (jewelIds.has(Number(id.split('_')[1])) || (label && twins.get(words(id)) === 1))
      return ok ? [] : [`${m.source} ${m.text}: ${id} ${label}`]
    })
    expect(rows.length).toBeGreaterThan(400)
    expect(wrong).toEqual([])
  })

  it.each([
    ['#% increased Attack Speed', '3(2-4)% increased Attack Speed', '681332047'],
    ['#% increased Armour', '15(12-18)% increased Armour', '2866361420'],
    ['#% increased Evasion Rating', '15(12-18)% increased Evasion Rating', '2106365538']
  ])('%s searches the global stat, one of those the price check reads off a real Ruby', (words, line, global) => {
    const text = fixture('poe2/RareRubyJewel.txt').split('\n')
    text[text.findIndex(l => /increased Attack Damage/.test(l))] = line
    const stat = parseItem(text.join('\n')).statsByType.find(s => s.stat.ref === words)!
    expect(stat.stat.trade.ids.explicit).toContain(`explicit.stat_${global}`)
    expect(rareStatId(byWords(jewels, words)!.text)).toBe(`explicit.stat_${global}`)
  })

  it('a Ruby mod with a Sapphire mod fits a Diamond, which rolls every pool', () => {
    const ruby = jewels.find(m => m.gen === 'prefix' && m.kinds.join() === 'Ruby')!
    const sapphire = jewels.find(m => m.gen === 'suffix' && m.kinds.join() === 'Sapphire')!
    expect(noJewelFits([ruby, sapphire], POOLS.poe2.jewels)).toBe(false)
    // Time-Lost jewels have no Diamond: only a search that needs both finds none.
    const [a, b] = ['Time-Lost_Ruby', 'Time-Lost_Sapphire'].map(k => ({ ...timeLost.find(m => m.kinds.join() === k)!, must: false }))
    expect(noJewelFits(mustMatch([a, b], 'count', 2), POOLS.poe2.alt)).toBe(true)
    expect(noJewelFits(mustMatch([a, b], 'count', 1), POOLS.poe2.alt)).toBe(false)
    expect(noJewelFits(mustMatch([a, b], 'weight', 2), POOLS.poe2.alt)).toBe(false)
    expect(bestTotal([{ ...ruby, hi: 10, weight: 1 }, { ...sapphire, hi: 12, weight: 1 }], POOLS.poe2.jewels)).toBe(22)
  })
})
