// Ctrl+Space's trade search from words (lookups/trade-words.ts, poe2/trade-words.ts), with each game's real stat and item data.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { init, useGameData } from '@/assets/data'
import { WEAPON } from '@/parser/meta'
import type { ItemCategory } from '@/parser/meta'
import { template } from '@/web/woke/craft/pool'
import type { CraftModFile } from '@/web/woke/craft/pool'
import { kindsOf } from '@/web/woke/search/lookups/gear-lists'
import { CLASS_WORDS, parseClass } from '@/web/woke/search/lookups/unique-lists'
import { forgetNames, namedItem, readTradeWords, STAT_WORDS, statTradeIds, takeMaxLevel, takeUses, tradeQueryOf, tradeWordsLookup } from '@/web/woke/search/lookups/trade-words'
import type { ExplicitPoolsFile } from '@/web/woke/price-insight/explicit-pools'
import type { LookupContext } from '@/web/woke/search/lookups/types'

// The trade site's address, which reads the app's settings.
vi.mock('@/web/price-check/trade/common', () => ({ getTradeEndpoint: () => 'www.pathofexile.com' }))

const DATA = path.join(__dirname, '../../public/data')
const read = (f: string) => JSON.parse(fs.readFileSync(path.join(DATA, f), 'utf8'))
const id = (n: number) => `explicit.stat_${n}`
const pools = read('poe2/explicit-pools.json') as ExplicitPoolsFile
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 100, now: 0, league: { name: 'Standard', startedAt: null } }
const load = (game: 'poe1' | 'poe2') => async () => { useGameData(game); await init('en'); forgetNames() }
let poe2StatIds: typeof import('@/web/woke/search/poe2/trade-words')['poe2StatIds']
beforeAll(async () => { ({ poe2StatIds } = await import('@/web/woke/search/poe2/trade-words')) })
const ids = (w: ReturnType<typeof readTradeWords>[number]) => w.stats.map(s => s.ids)
afterAll(load('poe1'))

describe('PoE 1', () => {
  beforeAll(load('poe1'))
  const words = (q: string) => readTradeWords(q, statTradeIds, namedItem)

  it('"boots 25 ms 40 cold res", a unique by name, and a base', () => {
    const [w] = words('boots 25 ms 40 cold res')
    expect(w.item?.category).toBe('armour.boots')
    expect(w.stats.map(s => s.label)).toEqual(['Movement Speed', 'Cold Resistance'])
    expect(words('headhunter')[0].item).toMatchObject({ name: 'Headhunter', classes: ['Belt'] })
    expect(words('gold ring 30 life')[0].item).toMatchObject({ type: 'Gold Ring', classes: ['Ring'] })
    expect(words('jack, the axe 100 phys')[0]).toMatchObject({ item: { name: 'Jack, the Axe' }, unknown: [] })
  })
  it.each([
    ['helmet 60 es', 4052037485], ['boots 100 evasion', 53045048], ['boots 100 armour', 3484657501], ['bow 20 as', 210067635],
    ['ring 30 es', 3489782002], ['gloves 10 as', 681332047], ['bow 30 crit', 2375316951], ['amulet 30 crit', 587431675],
    ['vaal regalia 60 es', 4052037485], ['headhunter 30 es', 3489782002]
  ])('"%s" searches the version that item has', (q, n) => {
    const [w] = words(q)
    expect({ ids: ids(w), unknown: w.unknown }).toEqual({ ids: [[id(n)]], unknown: [] })
  })
  it('no item named: either version will do', () => {
    const [w] = words('60 es')
    expect(ids(w)).toEqual([[id(3489782002), id(4052037485)]])
    expect(tradeQueryOf(w).stats).toEqual([
      { type: 'and', filters: [] },
      { type: 'count', value: { min: 1 }, filters: [{ id: id(3489782002), value: { min: 60 } }, { id: id(4052037485), value: { min: 60 } }] }
    ])
  })
  it('a comma between stats keeps every one', () => {
    for (const q of ['ring 30 fire res, 30 cold res', 'ring, 30 fire res,30 cold res', 'ring 30 fire res, and 30 cold res']) {
      const [w] = words(q)
      expect([q, w.stats.map(s => s.label), w.unknown]).toEqual([q, ['Fire Resistance', 'Cold Resistance'], []])
    }
  })
  it('"1,000 armour" is one number', () => {
    const [w] = words('chest 1,000 armour, 100 life')
    expect(w).toMatchObject({ stats: [{ min: 1000, label: 'Armour' }, { min: 100, label: 'maximum Life' }], unknown: [] })
  })
  it('every stat on every slot: the version a rare of that slot rolls', () => {
    // From the game's mod list: the family says which version a mod is.
    const file = read('craft-mods.json') as CraftModFile
    const VERSION: Record<string, (weapon: boolean) => number> = {
      'BaseLocalDefences|# to maximum Energy Shield': () => 4052037485,
      'IncreasedEnergyShield|# to maximum Energy Shield': () => 3489782002,
      'BaseLocalDefences|# to Armour': () => 3484657501,
      'IncreasedPhysicalDamageReductionRating|# to Armour': () => 809229260,
      'BaseLocalDefences|# to Evasion Rating': () => 53045048,
      'IncreasedEvasionRating|# to Evasion Rating': () => 2144192055,
      'IncreasedAttackSpeed|#% increased Attack Speed': weapon => weapon ? 210067635 : 681332047,
      'CriticalStrikeChanceIncrease|#% increased Critical Strike Chance': () => 2375316951,
      'CriticalStrikeChanceIncrease|#% increased Global Critical Strike Chance': () => 587431675
    }
    const wrong: string[] = []
    const seen = new Set<string>()
    let checked = 0
    for (const cls of CLASS_WORDS) {
      const kinds = kindsOf('poe1', cls, file).flatMap(g => g.kinds)
      const weapon = cls.classes.every(c => WEAPON.has(c as ItemCategory))
      const rolled = new Set(kinds.flatMap(k => file.classes[k].mods.map(m => `${file.words[m[1]]}|${template(file.texts[m[3]])}`)))
      for (const stat of STAT_WORDS) {
        const refs = [...stat.refs, stat.weapon ?? ''].map(r => r.replace(/^\+/, ''))
        const want = [...rolled].filter(r => VERSION[r] && refs.includes(r.slice(r.indexOf('|') + 1)))
        if (!want.length) continue
        want.forEach(r => seen.add(r))
        for (const w of words(`${cls.words[0]} 10 ${stat.words[0]}`)) {
          checked++
          const got = w.stats.flatMap(s => s.ids)
          const right = [...new Set(want.map(r => id(VERSION[r](weapon))))]
          if (got.join() !== right.join()) wrong.push(`${cls.label} ${stat.label}: ${got.join()} not ${right.join()}`)
        }
      }
    }
    expect(wrong).toEqual([])
    expect([...seen].sort()).toEqual(Object.keys(VERSION).sort())
    expect(checked).toBeGreaterThan(50)
  })
})

describe('PoE 2', () => {
  beforeAll(load('poe2'))
  const words = (q: string, file: ExplicitPoolsFile | null = pools) => readTradeWords(q, poe2StatIds(() => file), namedItem)

  it('"ring 70 life 30 fire res" is a ring search with two stat minimums', () => {
    const [w] = words('ring 70 life 30 fire res')
    expect(w.item).toMatchObject({ category: 'accessory.ring', label: 'Rings' })
    expect(w.stats).toEqual([
      { ids: [id(3299347043)], min: 70, label: 'maximum Life' },
      { ids: [id(3372524247)], min: 30, label: 'Fire Resistance' }
    ])
    expect(w.unknown).toEqual([])
    expect(tradeQueryOf(words('ring 70 life')[0])).toEqual({ filters: { type_filters: { filters: { category: { option: 'accessory.ring' } } } }, stats: [{ type: 'and', filters: [{ id: id(3299347043), value: { min: 70 } }] }] })
  })
  it('every stat on every slot: only versions that slot rolls', () => {
    const wrong: string[] = []
    const cantRoll: string[] = []
    let checked = 0
    for (const { words: [word], label } of CLASS_WORDS) {
      const { cls } = parseClass(word)
      const named = cls!.classes.map(c => c.replace(/^(One|Two)-Handed /, '$1 Hand '))
      const kinds = Object.values(pools.kinds).filter(k => named.includes(k.cls))
      if (!kinds.length) continue
      const rolls = new Set(kinds.flatMap(k => k.ids).map(id))
      for (const stat of STAT_WORDS) {
        const every = statTradeIds(stat, null)
        for (const w of words(`${word} 10 ${stat.words[0]}`)) {
          checked++
          const got = w.stats.flatMap(s => s.ids)
          if (!every.some(i => rolls.has(i))) { cantRoll.push(`${label} ${stat.label}`); expect(got).toEqual(every); continue }
          if (!got.length || got.some(i => !rolls.has(i))) wrong.push(`${label} ${stat.label}: ${got.join()}`)
        }
      }
    }
    expect(wrong).toEqual([])
    expect(checked).toBeGreaterThan(300)
    // Only uniques of the slot could have these: asked for as typed.
    expect(cantRoll).toContain('Rings Movement Speed')
    expect(cantRoll).not.toContain('Helmets maximum Energy Shield')
  })
  it('before the mod pools are read, and for a named item: either version will do', () => {
    expect(ids(words('helmet 60 es', null)[0])).toEqual([[id(3489782002), id(4052037485)]])
    expect(ids(words('headhunter 60 es')[0])[0]).toHaveLength(2)
  })
})

describe.each(['poe1', 'poe2'] as const)('%s', game => {
  beforeAll(load(game))
  const look = (q: string) => tradeWordsLookup(game === 'poe2' ? poe2StatIds(() => pools) : statTradeIds, namedItem, q => `https://x/${JSON.stringify(q)}`)(q, ctx)
  it.each([['mace', 'mace'], ['axe', 'axe'], ['sword', 'sword']])('"trade %s 100 phys" is a search for each hand', (word, option) => {
    const cards = look(`trade ${word} 100 phys`)
    expect(cards.map(c => c.name)).toEqual([`Search trade: One-handed ${word}s`, `Search trade: Two-handed ${word}s`])
    expect(new Set(cards.map(c => c.id)).size).toBe(2)
    cards.forEach((c, i) => {
      const { url } = c.actions[0] as { url: string }
      expect(url).toContain(`"option":"weapon.${['one', 'two'][i]}${option}"`)
      expect(url).toContain(id(1509134228))
      expect(c.sections.some(s => s.text?.[0].startsWith('Not understood'))).toBe(false)
    })
  })
  it('words it can\'t read are named on the card, not guessed', () => {
    const [card] = look('trade ring 70 life 5 zorp')
    expect(card.sections.some(s => s.text?.[0].includes('5 zorp'))).toBe(true)
  })
  it('"max level 30" anywhere, totals and the site\'s own boxes', () => {
    for (const q of ['boots 20 ms max level 30', 'boots max level 30 20 ms', 'max level 30 boots 20 ms', 'boots 20 ms, lvl 30', 'boots 20 ms up to level 30']) {
      const [card] = look(`trade ${q}`)
      expect({ q, sub: card.sub }).toEqual({ q, sub: '1 stat filter · up to level 30' })
      expect((card.actions[0] as { url: string }).url).toContain('"req_filters":{"filters":{"lvl":{"max":30}}}')
    }
    const { url } = look('trade weapon 100 dps')[0].actions[0] as { url: string }
    expect(url).toContain('"weapon_filters":{"filters":{"dps":{"min":100}}}')
    expect((look('trade ring 50 total res')[0].actions[0] as { url: string }).url).toContain('pseudo.pseudo_total_elemental_resistance')
  })
  it('the Max level box writes the level into the words and keeps the card', () => {
    const [card] = look('trade ring 70 life')
    const field = card.sections[0].fields![0]
    expect(field).toMatchObject({ label: 'Max level', value: null })
    expect(field.search(30)).toBe('trade ring 70 life max level 30')
    expect(look(field.search(30))[0].id).toBe(card.id)
    expect(look(field.search(30))[0].sections[0].fields![0].search(null)).toBe('trade ring 70 life')
  })
  it('only "trade ..." searches', () => {
    expect(look('ring 70 life')).toEqual([])
  })
})

it('PoE 1: "4 links" is a box; PoE 2 has no links', async () => {
  await load('poe1')()
  expect(tradeQueryOf(readTradeWords('body armour 4 links', statTradeIds, namedItem)[0]).filters).toMatchObject({ socket_filters: { filters: { links: { min: 4 } } } })
  await load('poe2')()
  expect(readTradeWords('body armour 4 links', statTradeIds, namedItem)[0].unknown).toEqual(['4 links'])
})

it('reads a level and uses out of the words, and leaves others alone', () => {
  expect(takeMaxLevel('ring 70 life')).toEqual({ rest: 'ring 70 life', value: null })
  expect(takeMaxLevel('ring max level 0').value).toBeNull()
  for (const q of ['boots 30 ms item level 82', 'helmet lvl 84', 'boots ilvl 40']) expect(takeMaxLevel(q)).toEqual({ rest: q, value: null })
  expect(takeMaxLevel('helmet max level 84')).toEqual({ rest: 'helmet', value: 84 })
  expect(takeUses('breach tablet 10 uses left')).toEqual({ rest: 'breach tablet', value: 10 })
  expect(takeUses('breach tablet uses 5+')).toEqual({ rest: 'breach tablet', value: 5 })
  expect(takeUses('breach tablet')).toEqual({ rest: 'breach tablet', value: null })
})

describe('tablets', () => {
  const look = (q: string) => tradeWordsLookup(poe2StatIds(() => pools), namedItem, q => JSON.stringify(q))(q, ctx)
  const query = (q: string) => JSON.parse((look(q)[0].actions[0] as { url: string }).url)
  describe('PoE 2', () => {
    beforeAll(load('poe2'))
    it.each(['breach tablet 10 uses', 'breach precursor tablet 10 uses', 'trade breach tablet 10 uses left', 'breach tablets uses 10'])('"%s"', (q) => {
      expect(query(q)).toMatchObject({ type: 'Breach Tablet', stats: [{ filters: [{ id: 'pseudo.pseudo_number_of_uses_remaining', value: { min: 10 } }] }] })
      expect(look(q)[0].sub).toBe('10+ uses left')
    })
    it('any tablet; the box; no uses asked', () => {
      expect(query('any tablet 5 uses').filters.type_filters.filters.category).toEqual({ option: 'map.tablet' })
      const [card] = look('breach tablet')
      expect(card.sub).toBe('any uses left')
      expect(card.sections[0].fields![0].search(10)).toBe('breach tablet 10 uses')
      expect(look('breach tablet 10 uses')[0].id).toBe(card.id)
      expect(look('zorp tablet')).toEqual([])
    })
  })
  it('PoE 1 has none', async () => { await load('poe1')(); expect(look('breach tablet 10 uses')).toEqual([]) })
})
