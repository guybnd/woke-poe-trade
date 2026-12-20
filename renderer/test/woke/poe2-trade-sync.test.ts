// PoE 2's trade lists and our PoE 2 data (scripts/poe2-trade-sync.mjs): every
// stat id we search by is one the site lists, and every mod the site lists is
// one we read. The lists are the saved snapshot in testing/fixtures/poe2-trade2:
// refresh it with `node scripts/poe2-trade-sync.mjs snapshot`.
import fs from 'node:fs'
import path from 'node:path'
import { describe, it, expect } from 'vitest'
import { GAME_WORDINGS, addGameWordings, apply, applyStatic, compare, compareStatic, compactStatic, keepEmptyGroups, describe as describeReport, matcherText, problemCount, readOptionById, readSnapshot } from '../../../scripts/poe2-trade-sync.mjs'
import { POE2_OPTION_BY_ID } from '@/web/price-check/trade/poe2-trade'

const ROOT = path.join(__dirname, '../../..')
const readNdjson = (file: string) => fs.readFileSync(path.join(ROOT, file), 'utf8').split(/\r?\n/).filter(Boolean).map(l => JSON.parse(l))

const stat = (ref: string, ids: Record<string, string[]>, matchers: Array<{ string: string, value?: number }> = [{ string: ref }], option = false) =>
  ({ ref, better: 1, matchers, trade: option ? { ids, option } : { ids } })

describe('compare', () => {
  const trade = {
    stats: [
      ['explicit.stat_1', '+# to maximum Life'],
      ['fractured.stat_1', '+# to maximum Life'],
      ['explicit.stat_2', '#% increased Armour (Local)'],
      ['explicit.stat_9', 'A new mod'],
      ['explicit.stat_5|1', 'Upgrades Radius to Medium'],
      ['explicit.stat_5|2', 'Upgrades Radius to Large'],
      ['crafted.stat_5|2', 'Upgrades Radius to Large']
    ],
    items: [
      ['accessory', 'New Ring', 'Gold Ring', null], ['map', null, 'Waystone', '123'], ['currency', null, 'Known Orb', null], ['accessory', null, 'Gold Ring', null],
      ['armour', 'Two Bases', 'Vest', null], ['armour', 'Two Bases', 'Runemastered Vest', null], ['currency', null, 'New Orb', null]
    ]
  }
  const statLines = () => [
    stat('# to maximum Life', { explicit: ['explicit.stat_1'] }),
    stat('#% increased Armour', { explicit: ['explicit.stat_2', 'explicit.stat_3'] }),
    stat('Upgrades Radius to #', { explicit: ['explicit.stat_5'], crafted: ['crafted.stat_5'] },
      [{ string: 'Upgrades Radius to Medium', value: 1 }, { string: 'Upgrades Radius to Large', value: 2 }, { string: 'Upgrades Radius to Huge', value: 7 }], true)
  ]
  const itemLines = (): Array<Record<string, unknown>> => [
    { name: 'Known Orb', refName: 'Known Orb', namespace: 'ITEM' },
    { name: 'Gold Ring', refName: 'Gold Ring', namespace: 'ITEM', tags: ['ring'], w: 1, h: 1 },
    { name: 'Two Bases', refName: 'Two Bases', namespace: 'UNIQUE', unique: { base: 'Vest' } },
    // Upstream's nameless line for a unique it has no name for yet.
    { namespace: 'UNIQUE', unique: { base: 'Runemastered Vest' }, icon: '%NOT_FOUND%', tags: ['runeforged'], w: 2, h: 3 }
  ]

  it('finds dead ids, unknown options, missing ids, new stats and items', () => {
    const r = compare(trade, statLines(), itemLines(), ['stat_5'])
    expect(r.deadIds.map((d: { id: string }) => d.id)).toEqual(['explicit.stat_3'])
    // An option stat's base id counts as listed; an option no kind lists doesn't.
    expect(r.deadOptions.map((d: { id: string, value: number }) => `${d.id}|${d.value}`)).toEqual(['explicit.stat_5|7'])
    expect(r.missingIds.map((m: { id: string }) => m.id)).toEqual(['fractured.stat_1'])
    expect(r.newStats).toEqual([{ id: 'explicit.stat_9', text: 'A new mod' }])
    // A waystone variant by internal key isn't an item; a unique's second base is.
    expect(r.missingItems).toEqual([
      { group: 'accessory', name: 'New Ring', base: 'Gold Ring' },
      { group: 'armour', name: 'Two Bases', base: 'Runemastered Vest' },
      { group: 'currency', name: 'New Orb', base: null }
    ])
    expect(problemCount(r)).toBe(7)
    // A search would send crafted.stat_5|1 and |7, which the site lacks: a warning, not a problem.
    expect(r.unlistedOptionIds.map((u: { id: string }) => u.id)).toEqual(['explicit.stat_5|7', 'crafted.stat_5|1', 'crafted.stat_5|7'])
    expect(describeReport(r)).toContain('+ fractured.stat_1  # to maximum Life')
  })

  // The Road Warrior's line searched as "The Immortan" (its old internal name)
  // after trade2 listed it by its shown name; the check said nothing.
  it('finds uniques searched by a name the site does not list', () => {
    const items = [...itemLines(), { name: 'Two Bases', refName: 'Old Name', namespace: 'UNIQUE', unique: { base: 'Vest' } }]
    const r = compare(trade, statLines(), items, ['stat_5'])
    expect(r.staleNames).toEqual([{ name: 'Two Bases', refName: 'Old Name', base: 'Vest' }])
    expect(problemCount(r)).toBe(8)
    expect(describeReport(r)).toContain('- Old Name (Vest): the site lists it as Two Bases')
    // A unique the site lists by neither name is a retired one, not a stale name.
    expect(compare(trade, statLines(), [{ name: 'Gone', refName: 'Older', namespace: 'UNIQUE', unique: { base: 'Vest' } }]).staleNames).toEqual([])
  })

  it('apply adds the ids, stats and items', () => {
    const stats = statLines()
    const items = itemLines()
    const n = apply(compare(trade, stats, items), stats, items)
    expect(n).toEqual({ ids: 1, stats: 1, items: 2 })
    expect(stats[0].trade.ids).toEqual({ explicit: ['explicit.stat_1'], fractured: ['fractured.stat_1'] })
    expect(stats.at(-1)).toEqual({ ref: 'A new mod', better: 1, matchers: [{ string: 'A new mod' }], trade: { ids: { explicit: ['explicit.stat_9'] } } })
    // A new unique takes its base's size and tags; a nameless upstream line gets the name.
    expect(items.at(-1)).toEqual({ name: 'New Ring', refName: 'New Ring', namespace: 'UNIQUE', unique: { base: 'Gold Ring' }, icon: '%NOT_FOUND%', tags: ['ring'], w: 1, h: 1 })
    expect(items[3]).toEqual({ name: 'Two Bases', refName: 'Two Bases', namespace: 'UNIQUE', unique: { base: 'Runemastered Vest' }, icon: '%NOT_FOUND%', tags: ['runeforged'], w: 2, h: 3 })
    // Only the dead ones, and a currency item it can't fill in, are left.
    const again = compare(trade, stats, items)
    expect([again.missingIds.length, again.newStats.length, again.missingItems.map((i: { name: string }) => i.name)]).toEqual([0, 0, ['New Orb']])
  })

  it('finds exchange entries for untagged items, and tags them', () => {
    const entries = compactStatic([
      { id: 'Breach', entries: [{ id: 'sep', text: 'Catalysts' }, { id: 'lavish-wombgift', text: 'Lavish Wombgift' }, { id: 'flesh-catalyst', text: 'Flesh Catalyst' }] },
      { id: 'Waystones', entries: [{ id: 'waystone-15', text: 'Waystone (Tier 15)' }] },
      { id: 'Runes', entries: [{ id: 'lesser-charging-rune', text: 'Lesser Charging Rune' }] }
    ])
    expect(entries).toEqual([['Breach', 'lavish-wombgift', 'Lavish Wombgift'], ['Breach', 'flesh-catalyst', 'Flesh Catalyst'], ['Waystones', 'waystone-15', 'Waystone (Tier 15)'], ['Runes', 'lesser-charging-rune', 'Lesser Charging Rune']])
    const items: Array<Record<string, unknown>> = [
      { name: 'Lavish Wombgift', refName: 'Lavish Wombgift', namespace: 'ITEM' },
      { name: 'Lavish Wombgift', refName: 'Lavish Wombgift', namespace: 'ITEM' },
      { name: 'Flesh Catalyst', refName: 'Flesh Catalyst', namespace: 'ITEM', tradeTag: 'flesh-catalyst' },
      // A waystone is searched as an item: its entry is picked by tier, not tagged.
      { name: 'Waystone (Tier 15)', refName: 'Waystone (Tier 15)', namespace: 'ITEM' }
    ]
    const found = compareStatic(entries, items)
    expect(found.missingTags).toEqual([{ group: 'Breach', tag: 'lavish-wombgift', name: 'Lavish Wombgift' }])
    expect(found.unknownStatic).toEqual([{ group: 'Runes', tag: 'lesser-charging-rune', name: 'Lesser Charging Rune' }])
    expect(applyStatic(found, items)).toBe(2)
    expect(items.map(i => i.tradeTag)).toEqual(['lavish-wombgift', 'lavish-wombgift', 'flesh-catalyst', undefined])
    expect(compareStatic(entries, items).missingTags).toEqual([])
  })

  // 1.0 took lineage supports off the exchange: trade2 refuses their tags, so
  // an untagged one isn't missing a tag, and none ships with one.
  it('tags no lineage support', () => {
    const gem = { name: "Silas' Hunger", refName: "Silas' Hunger", namespace: 'GEM' }
    expect(compareStatic([['LineageSupportGems', 'silas-hunger', "Silas' Hunger"]], [gem])).toEqual({ missingTags: [], unknownStatic: [] })
    const lineage = new Set((readSnapshot().static as string[][]).filter(r => r[0] === 'LineageSupportGems').map(r => r[2]))
    expect(lineage.size).toBeGreaterThan(50)
    const shipped = readNdjson('renderer/public/data/poe2/en/items.ndjson')
    expect(shipped.filter(i => i.namespace === 'GEM' && lineage.has(i.name as string) && i.tradeTag).map(i => i.name)).toEqual([])
  })

  it('reads trade texts as our matchers do', () => {
    expect(matcherText('+#% to Fire Resistance')).toBe('#% to Fire Resistance')
    expect(matcherText('#% increased Armour (Local)')).toBe('#% increased Armour')
    expect(matcherText('#% increased Quantity of Gold Piles found (Gold Piles)')).toBe('#% increased Quantity of Gold Piles found')
  })
})

describe("PoE 2's trade lists and our PoE 2 data", () => {
  const snapshot = readSnapshot()
  const items = readNdjson('renderer/public/data/poe2/en/items.ndjson')
  const report = {
    ...compare(snapshot,
      readNdjson('renderer/public/data/poe2/en/stats.ndjson'),
      items,
      POE2_OPTION_BY_ID),
    ...compareStatic(snapshot.static, items)
  }

  it('agree (else run `node scripts/poe2-trade-sync.mjs apply` and look at what is left)', () => {
    expect(problemCount(report), describeReport(report)).toBe(0)
  })

  it('the probe reads the same option list the search uses', () => {
    const source = fs.readFileSync(path.join(ROOT, 'renderer/src/web/price-check/trade/poe2-trade.ts'), 'utf8')
    expect(readOptionById(source)).toEqual(POE2_OPTION_BY_ID)
    // Each is an option stat of ours.
    const optionIds = readNdjson('renderer/public/data/poe2/en/stats.ndjson')
      .filter(s => s.trade?.option).flatMap(s => Object.values(s.trade.ids as Record<string, string[]>).flat())
    for (const id of POE2_OPTION_BY_ID) expect(optionIds, id).toContain(`explicit.${id}`)
  })
})

describe('game wordings', () => {
  it('ships every wording the game copy uses, and apply adds one once', () => {
    const stats = readNdjson('renderer/public/data/poe2/en/stats.ndjson')
    for (const w of GAME_WORDINGS) {
      const s = stats.find(x => x.ref === w.ref)
      expect(s, w.ref).toBeTruthy()
      expect(s.matchers.map((m: { string: string }) => m.string), w.ref).toContain(w.string)
    }
    const lines = [stat('Monsters have #% Critical Damage Bonus', { explicit: ['explicit.stat_57326096'] })]
    expect(addGameWordings(lines)).toBe(1)
    expect(addGameWordings(lines)).toBe(0)
    expect(lines[0].matchers.map(m => m.string)).toEqual(['Monsters have #% Critical Damage Bonus', '#% to Monster Critical Damage Bonus'])
  })
})

describe('keepEmptyGroups', () => {
  it('keeps the saved entries of a group the site lists empty, and only those', () => {
    const live = [['Currency', 'chaos', 'Chaos Orb']]
    const saved = [['Currency', 'old', 'Old Orb'], ['LineageSupportGems', 'ahns-citadel', "Ahn's Citadel"]]
    const groups = [{ id: 'Currency', entries: [{}] }, { id: 'LineageSupportGems', entries: [] }]
    expect(keepEmptyGroups(live, saved, groups)).toEqual([live[0], saved[1]])
  })
})
