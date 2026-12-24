// Ctrl+Space's affix names on a base (lookups/affix-names.ts, poe2/affix-names.ts), with each game's real data.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { ITEMS_ITERATOR, STATS_ITERATOR, STAT_BY_REF_V2, init, useGameData } from '@/assets/data'
import { entriesByText, idsForItem, sharedAddIndex, statKey } from '@/web/woke/price-insight/add-mod-search'
import { setGearData } from '@/web/woke/search/lookups/gear-data'
import { lineTradeIds, lowRoll, nameTest, poe1AffixNames } from '@/web/woke/search/lookups/affix-names'
import { poe2AffixNames } from '@/web/woke/search/poe2/affix-names'
import type { Lookup, LookupContext } from '@/web/woke/search/lookups/types'

vi.mock('@/web/price-check/trade/common', () => ({ getTradeEndpoint: () => 'www.pathofexile.com' }))

const read = (f: string) => JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data', f), 'utf8'))
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(), divine: 100, now: 0, league: { name: 'Standard', startedAt: null } }
const load = (game: 'poe1' | 'poe2') => async () => {
  useGameData(game)
  await init('en')
  setGearData({ game, mods: read(game === 'poe1' ? 'craft-mods.json' : 'poe2/mod-tiers.json'), stats: () => null as never, uniqueLevel: () => undefined, baseLevel: () => undefined })
}
const show = (look: Lookup, q: string) => look(q, ctx).map(c => `${c.name} | ${c.sub}`)
const queryOf = (look: Lookup, q: string) => JSON.parse(new URL((look(q, ctx)[0].actions![0] as { url: string }).url).searchParams.get('q')!).query
afterAll(async () => { setGearData(null); useGameData('poe1'); await init('en') })

const min = (id: number, v: number) => ({ id: `explicit.stat_${id}`, value: { min: v } })
const nothing = (look: Lookup, qs: string[]) => { for (const q of qs) expect({ q, found: show(look, q) }).toEqual({ q, found: [] }) }

describe('PoE 1', () => {
  let look: Lookup
  beforeAll(async () => { await load('poe1')(); look = poe1AffixNames() })
  const DICTATOR = '(75-79)% increased Physical Damage · +(175-200) to Accuracy Rating'

  it('"Dictator\'s Siege Axe" searches that axe with at least that tier', () => {
    expect(show(look, "Dictator's Siege Axe")).toEqual([`Dictator's Siege Axe | ${DICTATOR}`])
    expect(queryOf(look, "Dictator's Siege Axe")).toMatchObject({
      type: 'Siege Axe',
      filters: { type_filters: { filters: { rarity: { option: 'nonunique' } } } },
      stats: [{ type: 'and', filters: [min(1509134228, 75), min(691932474, 175)] }]
    })
  })
  it.each(['dictator longsword', 'dictators longsword', 'dictater longsword', 'dictator long sword', 'dictator longswrod', 'trade dictator longsword'])('"%s" finds the Longsword', (q) => {
    expect(show(look, q)).toEqual([`Dictator's Longsword | ${DICTATOR}`])
  })
  it('a class: one search per hand', () => {
    expect(look('dictator axe', ctx).map(c => c.name)).toEqual(["Dictator's one-handed axes", "Dictator's two-handed axes"])
    expect(queryOf(look, 'dictator axe').filters.type_filters.filters.category).toEqual({ option: 'weapon.oneaxe' })
  })
  it('a suffix after the base, and a prefix with it', () => {
    expect(show(look, 'sapphire ring of tzteosh')).toEqual(['Sapphire Ring of Tzteosh | +(46-48)% to Fire Resistance'])
    const [both] = look('hale sapphire ring of tzteosh', ctx)
    expect(both.name).toBe('Hale Sapphire Ring of Tzteosh')
    expect(both.sections.filter(s => s.label).map(s => s.label)).toEqual([expect.stringMatching(/^Prefix "Hale", tier/), expect.stringMatching(/^Suffix "of Tzteosh", tier 1 of/)])
  })
  it('the name alone searches any gear', () => {
    expect(show(look, 'dictator')).toEqual([`Dictator's gear | ${DICTATOR}`])
    expect(queryOf(look, 'dictator').type).toBeUndefined()
  })
  it('a max level goes on the search, and its box writes it into the words', () => {
    const [card] = look('dictator siege axe max level 60', ctx)
    expect(queryOf(look, 'dictator siege axe max level 60').filters.req_filters).toEqual({ filters: { lvl: { max: 60 } } })
    const field = card.sections[0].fields![0]
    expect(field).toMatchObject({ label: 'Max level', value: 60 })
    expect(field.search(40)).toBe('dictator siege axe max level 40')
    expect(field.search(null)).toBe('dictator siege axe')
    expect(look('dictator siege axe max level 40', ctx)[0].id).toBe(card.id)
  })
  it('a class is the class, not the base named just "Ring", and its own tiers', () => {
    const [ring] = look('virile ring of the titan', ctx)
    expect(ring.name).toBe('Virile rings of the Titan')
    expect(queryOf(look, 'virile ring of the titan')).toMatchObject({ filters: { type_filters: { filters: { category: { option: 'accessory.ring' } } } } })
    expect(queryOf(look, 'hale ring').type).toBeUndefined()
    expect(ring.sections.map(s => s.label)).toContain('Prefix "Virile", tier 1 of 8')
  })
  it('the name of a base, a gem or a card is that thing, one letter off too', () => {
    nothing(look, ['Sapphire Ring', 'Cerulean Ring', 'Glorious Plate', 'Golden Plate', 'Reaver Axe', 'Precision', 'Anger', 'Frost Blades', 'precision level 20', 'Gadiator Helmet'])
  })
  it('nothing for a base alone, an affix the base never rolls, or other searches', () => {
    nothing(look, ['siege axe', 'longsword', 'ring', 'life', 'dictator ring', 'headhunter', 'divine orb', 'boss drops', 'ring 70 life', 'mageblood price'])
  })
})

describe('PoE 2', () => {
  let look: Lookup
  beforeAll(async () => { await load('poe2')(); look = poe2AffixNames() })

  it('a base, a class, a typo', () => {
    expect(show(look, 'merciless siege crossbow')).toEqual(['Merciless Siege Crossbow | (170-179)% increased Physical Damage'])
    expect(show(look, 'mercilles siege crossbow')).toEqual(show(look, 'merciless siege crossbow'))
    expect(queryOf(look, 'merciless crossbow')).toMatchObject({
      filters: { type_filters: { filters: { category: { option: 'weapon.crossbow' }, rarity: { option: 'nonunique' } } } },
      stats: [{ type: 'and', filters: [min(1509134228, 170)] }]
    })
  })
  it('a suffix, and a boots prefix', () => {
    expect(show(look, 'sapphire ring of the magma')).toEqual(['Sapphire Ring of Magma | +(36-40)% to Fire Resistance'])
    expect(show(look, 'hellion boots')).toEqual(["Hellion's boots | 35% increased Movement Speed"])
  })
  it('nothing for other searches', () => {
    nothing(look, ['siege crossbow', 'crossbow', 'divine orb', 'breach tablet', 'Heavy Bow', 'Elegant Plate', 'Cultist Focus', 'Cultst Focus', 'Lightning Conduit', 'Rising Tempest'])
  })
  it('a ring with a suffix is a ring, not a Ring Flail', () => {
    nothing(look, ['ring of light']) // no ring rolls it
    expect(queryOf(look, 'virile ring').type).toBeUndefined()
    expect(look('virile ring', ctx)[0].sections.map(s => s.label)).toContain('Prefix "Virile", tier 1 of 8')
  })
})

// Only the stats and items that can match are read: the same answers as from all of them.
describe.each(['poe1', 'poe2'] as const)('%s: reading part of the data', (game) => {
  beforeAll(load(game))
  it('every mod line has the trade ids the index of every stat gives it', () => {
    const all = entriesByText(sharedAddIndex(STATS_ITERATOR))
    const { classes, texts } = read(game === 'poe1' ? 'craft-mods.json' : 'poe2/mod-tiers.json') as { classes: Record<string, { mods: number[][] }>, texts: string[] }
    const lines = new Map([...new Set(Object.values(classes).flatMap(c => c.mods.map(m => m[3])))].flatMap(t => texts[t].split('\n')).map(l => [statKey(l), l]))
    const wrong: unknown[] = []
    let found = 0
    for (const [key, line] of lines) {
      const entry = all.get(key)
      for (const cls of [undefined, 'Ring', 'Body Armour', 'One-Handed Axe'] as Array<Parameters<typeof lineTradeIds>[1]>) {
        const group = entry && STAT_BY_REF_V2(entry.ref)
        const stats = !group ? [] : 'stats' in group ? group.stats : [group]
        const want = !entry ? [] : cls ? idsForItem(entry, 'explicit', group, cls) : [...new Set([...entry.ids.explicit!, ...stats.filter(s => s.ref === entry.ref).flatMap(s => s.trade.ids.explicit ?? [])])]
        const got = lineTradeIds(line, cls)
        if (want.length) found++
        if (got.join() !== want.join()) wrong.push({ line, cls, got, want })
      }
    }
    expect(wrong).toEqual([])
    expect(found).toBeGreaterThan(500)
  })
  it('every item name is known as one, and only those', () => {
    const letters = (s: string) => s.toLowerCase().normalize('NFD').replace(/\p{M}/gu, '').replace(/[^\p{L}\p{N}]+/gu, '')
    const isName = nameTest()
    // "[DNT] Not Shown To Players": the game's own placeholders, never typed.
    const names = [...ITEMS_ITERATOR('"namespace":"')].flatMap(i => [i.name, i.refName]).filter(n => !n.startsWith('['))
    expect(names.length).toBeGreaterThan(2000)
    expect(names.filter(n => !isName(letters(n)))).toEqual([])
    expect(['dictator', 'merciless', 'heavyb', 'zzzzz'].filter(isName)).toEqual([])
  })
})

describe('the lowest number of a tier', () => {
  it.each([
    ['+(130-144) to maximum Life', 130], ['30% increased Movement Speed', 30], ['Adds (10-14) to (20-25) Fire Damage', 15],
    ['Adds 1 to (14-15) Lightning Damage', 7.5], ['(1.5-2)% of Damage Leeched as Life', 1.5], ['-(10-5)% to Fire Resistance', null], ['Cannot be Frozen', null]
  ])('%s: %s', (line, n) => { expect(lowRoll(line)).toBe(n) })
})
