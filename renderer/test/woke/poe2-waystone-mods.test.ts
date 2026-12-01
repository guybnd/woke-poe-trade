// PoE 2 Map mods: matching waystone mods to the poe2db mod list, with real
// copies from testing/fixtures/poe2.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it, vi } from 'vitest'
import { defaultWaystoneRatings, familyKey, matchMods, modLines, modTemplate, rateLines, verdictOf } from '@/web/woke/map-mods/poe2/waystone-rules'
import type { WaystoneData } from '@/web/woke/map-mods/poe2/waystone-rules'
import type { LookupContext } from '@/web/woke/search/lookups/types'

vi.mock('@/web/Config', () => ({ AppConfig: () => ({ widgets: [], woke: { off: [] } }), pushHostConfig: () => {} }))

const ROOT = join(__dirname, '../../..')
const data: WaystoneData = JSON.parse(readFileSync(join(ROOT, 'renderer/public/data/poe2/waystone-mods.json'), 'utf8'))
const fixture = (name: string) => readFileSync(join(ROOT, 'testing/fixtures/poe2', name), 'utf8')

describe('modTemplate', () => {
  it('drops the roll range and turns numbers into #', () => {
    expect(modTemplate('Monsters deal 18(15-19)% of Damage as Extra Lightning')).toBe('Monsters deal #% of Damage as Extra Lightning')
    expect(modTemplate('+31(30-34)% Monster Elemental Resistances')).toBe('#% Monster Elemental Resistances')
    expect(modTemplate('Area has patches of Shocked Ground — Unscalable Value')).toBe('Area has patches of Shocked Ground')
    expect(modTemplate('-8(-8--6)% maximum Player Resistances')).toBe('#% maximum Player Resistances')
  })
})

describe('waystone mods', () => {
  it('matches every mod of a T15 rare waystone', () => {
    const lines = modLines(fixture('RareWaystoneT15Corrupted.txt'))
    expect(lines).toHaveLength(8)
    const m = matchMods(lines, data.waystone)
    expect(m.filter(x => !x.mod).map(x => x.line)).toEqual([])
    const fire = m.find(x => x.line.includes('Extra Lightning'))!
    expect(fire.mod!.rewards).toEqual({ pack: 8, waystones: 15 })
  })

  it('shows a two-line mod once', () => {
    const m = matchMods(modLines(fixture('RareMap.txt')), data.waystone)
    const crit = m.filter(x => x.mod && familyKey(x.mod).includes('Critical Hit Chance'))
    expect(crit).toHaveLength(1)
    expect(m.filter(x => !x.mod).map(x => x.line)).toEqual([])
    expect(crit[0].line).toContain('Critical Damage Bonus')
  })

  it('cares about less recovery on a fresh profile', () => {
    const rated = rateLines(matchMods(modLines(fixture('RareWaystoneT15Corrupted.txt')), data.waystone), defaultWaystoneRatings())
    expect(rated.filter(r => r.rating === 'warn').map(r => r.line)).toEqual(['Players have 40(40-36)% less Recovery Rate of Life and Energy Shield'])
    expect(verdictOf(rated)).toBe('careful')
    expect(verdictOf(rateLines(matchMods(modLines(fixture('RareWaystoneT15Corrupted.txt')), data.waystone), { '#% more Monster Life': 'deadly' }))).toBe('skip')
  })

  it('has rewards on every regular waystone mod and both default ratings exist', () => {
    const regular = data.waystone.filter(f => f.source === 'waystone' && f.rewards.waystones)
    expect(regular.length).toBeGreaterThan(30)
    const keys = new Set(data.waystone.map(familyKey))
    for (const k of Object.keys(defaultWaystoneRatings())) expect(keys.has(k)).toBe(true)
  })
})

describe('tablet mods', () => {
  it('knows shared and per-type mods', () => {
    const pack = data.tablet.find(t => t.lines[0] === '#% increased Pack Size in Map')!
    expect(pack.tablets).toBeNull()
    const hive = data.tablet.find(t => t.lines[0].includes('Hiveblood'))!
    expect(hive.tablets).toEqual(['Breach'])
  })
})

describe('waystone check', () => {
  it('reads the numbers and holds them to the minimums', async () => {
    const { checkPoe2Item } = await import('@/web/woke/map-mods/poe2/check')
    const { defaultPoe2State } = await import('@/web/woke/map-mods/poe2/state')
    const s = defaultPoe2State()
    s.waystone.mins = { rarity: 50, pack: 20 }
    const r = checkPoe2Item(fixture('RareWaystoneT15Corrupted.txt'), data, s)!
    expect(r.tab).toBe('waystone')
    expect(r.name).toBe('Ghost Progression')
    expect(r.base).toBe('Waystone (Tier 15)')
    expect(r.corrupted).toBe(true)
    expect(r.numbers).toEqual({ rarity: 56, pack: 15, waystones: 125, revives: 0 })
    expect(r.mins.map(m => [m.key, m.met])).toEqual([['rarity', true], ['pack', false]])
    expect(r.verdict).toBe('careful')
    // Waystones to skip: the search leaves the minimums out, and so does the card.
    s.waystone.highlight = 'bad'
    const skip = checkPoe2Item(fixture('RareWaystoneT15Corrupted.txt'), data, s)!
    expect(skip.mins).toEqual([])
    expect(skip.numbers).toEqual(r.numbers)
    expect(skip.verdict).toBe(r.verdict)
  })

  it('is not for other items', async () => {
    const { checkPoe2Item } = await import('@/web/woke/map-mods/poe2/check')
    const { defaultPoe2State } = await import('@/web/woke/map-mods/poe2/state')
    expect(checkPoe2Item(fixture('RareItem.txt'), data, defaultPoe2State())).toBeNull()
  })
})

describe('waystone stash search', () => {
  it('leaves out Bad mods and adds minimums', async () => {
    const { waystoneSearch } = await import('@/web/woke/map-mods/poe2/waystone-regex')
    const universe = data.waystone.map(f => f.lines.join('\n'))
    const res = waystoneSearch({
      ratings: { '#% maximum Player Resistances': 'deadly' },
      universe,
      highlight: 'good',
      mins: { rarity: 50, revives: 1 }
    })
    expect(res.missing).toEqual([])
    expect(res.text.startsWith('"!')).toBe(true)
    expect(res.text).toContain('"em rarity: \\+([5-9][0-9]|[1-9][0-9][0-9])%"')
    expect(res.text).toContain('"ives available: ([1-9]|[1-9][0-9]|[1-9][0-9][0-9])"')
    // The token matches the mod and no other waystone mod.
    const tok = new RegExp(res.tokens['#% maximum Player Resistances'], 'i')
    expect(tok.test('-8(-8--6)% maximum Player Resistances'.replace(/\(.*?\)/, ''))).toBe(true)
    for (const f of data.waystone) {
      if (f.lines[0] === '#% maximum Player Resistances') continue
      expect(f.lines.some(l => tok.test(l.replace(/#/g, '10')))).toBe(false)
    }
  })
})

describe('Ctrl+Space', () => {
  const ctx = { price: () => null, items: [], tools: new Set(['woke-map-mods']), divine: null, now: 0, league: null } as unknown as LookupContext
  it('answers waystone and tablet mod questions', async () => {
    const { waystoneLookup } = await import('@/web/woke/map-mods/poe2/search')
    const look = waystoneLookup(data)
    const rarity = look('waystone mods more rarity', ctx)
    expect(rarity[0].name).toBe('Waystone mods with more Item Rarity')
    expect(rarity[0].sections[0].table!.rows.length).toBeGreaterThan(5)
    const fire = look('extra fire waystone mod', ctx)
    expect(fire[0].sections[0].text).toContain('Adds 16% more Monster Effectiveness, 15% more Waystones found')
    const breach = look('breach tablet mods', ctx)
    expect(breach[0].name).toBe('Breach Tablet mods')
    expect(breach[0].sections[0].text!.join(' ')).toContain('Breach Tablet only')
    expect(look("collector's", ctx)[0].name).toBe("Tablet mod: Collector's")
    expect(look('desecrated waystone mods', ctx)[0].sections.length).toBeGreaterThan(10)
    // The Planner: its mods for a reward, with the stash search to copy.
    const plan = look('waystone planner pack', ctx)
    expect(plan[0].name).toBe('Waystone planner: Pack Size')
    expect(plan[0].sub).toMatch(/^At least 2 of \d+ ticked mods$/)
    expect(plan[0].actions[0]).toMatchObject({ label: 'Copy stash search' })
    expect(look('waystone planner', ctx)[0].name).toBe('Waystone planner: Item Rarity')
    expect(look('waystone planner monster rarity', ctx)[0].name).toBe('Waystone planner: Monster Rarity')
    // Waystone Drop Chance has 20+ mods: the default ticks still give a stash search.
    expect(look('waystone planner waystones', ctx)[0].actions[0]).toMatchObject({ label: 'Copy stash search' })
    // Plain searches stay clean.
    expect(look('chaos orb', ctx)).toEqual([])
    expect(look('fire', ctx)).toEqual([])
  })
})

describe('review fixes', () => {
  it('reads a tablet without its implicit, uses or note', () => {
    const lines = modLines(fixture('TwoLineOneImplicitItem.txt'))
    expect(lines).toHaveLength(4)
    expect(lines.some(l => /uses remaining|Mirror of Delirium|Note:/.test(l))).toBe(false)
  })

  it('trims to fit with the minimums counted', async () => {
    const { waystoneSearch } = await import('@/web/woke/map-mods/poe2/waystone-regex')
    const universe = data.waystone.map(f => f.lines.join('\n'))
    const ratings = Object.fromEntries(data.waystone.map(f => [f.lines.join('\n'), 'deadly' as const]))
    const res = waystoneSearch({ ratings, universe, highlight: 'good', autoTrim: true, mins: { rarity: 50, pack: 20, waystones: 100, revives: 1 } })
    expect(res.length).toBeLessThanOrEqual(250)
    expect(res.dropped.length).toBeGreaterThan(0)
    expect(res.text).toContain('"op chance: \\+(')
  })

  it('counts a three-line desecrated mod once', () => {
    const lines = ['Area is overrun by the Abyssal', '3 additional Rare Monsters are spawned from Abysses', 'Area contains 16(14-18) additional Abysses']
    const m = matchMods(lines, data.waystone)
    expect(m).toHaveLength(1)
    expect(m[0].mod!.lines).toHaveLength(3)
  })

  it('never calls an unidentified waystone Safe', async () => {
    const { checkPoe2Item } = await import('@/web/woke/map-mods/poe2/check')
    const { defaultPoe2State } = await import('@/web/woke/map-mods/poe2/state')
    const text = [
      'Item Class: Waystones', 'Rarity: Rare', 'Waystone (Tier 15)', '--------', 'Item Level: 81', '--------',
      'Unidentified', '--------', 'Can be used in a Map Device, allowing you to enter a Map. Waystones can only be used once.'
    ].join('\n')
    expect(checkPoe2Item(text, data, defaultPoe2State())!.verdict).toBe('careful')
  })
})

describe('bug hunt fixes', () => {
  // A stash search term, as the stash box reads it: every quoted term must
  // match (or, with !, not match) the item's text.
  const stashMatch = (search: string, text: string) => [...search.matchAll(/"([^"]*)"|(\S+)/g)].map(m => m[1] ?? m[2]).every(t => {
    const not = t.startsWith('!')
    const hit = new RegExp(not ? t.slice(1) : t, 'i').test(text)
    return not ? !hit : hit
  })

  it('never picks a tablet token that matches a magic tablet\'s affix names', async () => {
    const { waystoneSearch } = await import('@/web/woke/map-mods/poe2/waystone-regex')
    const universe = data.tablet.map(m => m.lines.join('\n'))
    const names = data.tablet.map(m => m.name)
    for (const m of data.tablet) {
      const key = m.lines.join('\n')
      const res = waystoneSearch({ ratings: { [key]: 'deadly' }, universe, names, highlight: 'bad' })
      for (const o of data.tablet) if (o !== m && o.name) expect(stashMatch(res.text, o.name), `${key} -> ${o.name}`).toBe(false)
    }
    // The real magic tablet ("Elevated Expedition Tablet of Treasure"), as the
    // stash sees it: a skip search for any mod it doesn't have leaves it dark.
    const shown = fixture('TabletMagic.txt').replace(/\r/g, '').split('\n').filter(l => !l.startsWith('{'))
      .map(l => l.replace(/(\d)\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)/g, '$1')).join('\n')
    const own = new Set(matchMods(modLines(fixture('TabletMagic.txt')), data.tablet).map(x => x.mod && familyKey(x.mod)))
    expect(own.size).toBe(2)
    for (const m of data.tablet) {
      if (own.has(familyKey(m))) continue
      const res = waystoneSearch({ ratings: { [m.lines.join('\n')]: 'deadly' }, universe, names, highlight: 'bad' })
      expect(stashMatch(res.text, shown), `${m.lines.join(' / ')}: ${res.text}`).toBe(false)
    }
  })

  // WOKEPOET-869 (tablet-names pick A): a short token sat inside a rare
  // tablet's name. With 4-letter tokens a Bad mod's "inte" lit up the real rare
  // "Interdimensional Directive", which doesn't have that mod.
  it('tablet tokens are long enough to miss a real rare tablet name', async () => {
    const { waystoneSearch, TABLET_MIN_TOKEN } = await import('@/web/woke/map-mods/poe2/waystone-regex')
    const universe = data.tablet.map(m => m.lines.join('\n'))
    const names = data.tablet.map(m => m.name)
    const name = 'Interdimensional Directive'
    const short = data.tablet.filter(m => stashMatch(waystoneSearch({ ratings: { [m.lines.join('\n')]: 'deadly' }, universe, names, highlight: 'bad' }).text, name))
    expect(short.length).toBeGreaterThan(0)
    // Every tablet mod alone: none lights up the real rare's name, nor the
    // real rare tablet when it hasn't that mod.
    const shown = fixture('TabletRareRemnant.txt').replace(/\r/g, '').split('\n').filter(l => !l.startsWith('{'))
      .map(l => l.replace(/(\d)\((-?\d+(?:\.\d+)?)-(-?\d+(?:\.\d+)?)\)/g, '$1')).join('\n')
    const own = new Set(matchMods(modLines(fixture('TabletRareRemnant.txt')), data.tablet).map(x => x.mod && familyKey(x.mod)))
    expect(own.size).toBeGreaterThan(0)
    for (const m of data.tablet) {
      const key = m.lines.join('\n')
      const r = waystoneSearch({ ratings: { [key]: 'deadly' }, universe, names, highlight: 'bad', minToken: TABLET_MIN_TOKEN })
      expect(r.text, key).not.toBe('')
      expect(stashMatch(r.text, name), `${key}: ${r.text}`).toBe(false)
      if (!own.has(familyKey(m))) expect(stashMatch(r.text, shown), `${key}: ${r.text}`).toBe(false)
    }
  })

  it('gives Temple tablet mods no name rather than poe2db\'s internal id', async () => {
    const { tabletTip } = await import('@/web/woke/map-mods/poe2/mod-tips')
    const { waystoneLookup } = await import('@/web/woke/map-mods/poe2/search')
    expect(data.tablet.filter(m => /[a-z][A-Z]/.test(m.name) && !/\s/.test(m.name)).map(m => m.name)).toEqual([])
    const beacon = data.tablet.find(m => m.lines[0] === '#% increased Pack Size for Monsters around Vaal Beacons in Map')!
    expect(beacon.name).toBe('')
    expect(tabletTip(beacon).head).toBe('Tablet suffix')
    expect(tabletTip(data.tablet.find(m => m.name === 'Collector\'s')!).head).toBe('Tablet prefix "Collector\'s"')
    // Ctrl+Space: the mod's own section, with no empty name before its kind.
    const ctx = { price: () => null, items: [], tools: new Set(['woke-map-mods']), divine: null, now: 0, league: null } as unknown as LookupContext
    const temple = waystoneLookup(data)('temple tablet mods', ctx)
    const labels = temple[0].sections.map(s => s.label)
    expect(labels).toContain('Suffix')
    expect(labels.every(l => l && !l.startsWith(' '))).toBe(true)
  })

  it('holds Waystone Drop Chance to a four-digit minimum exactly', async () => {
    const { atLeastAny, waystoneSearch } = await import('@/web/woke/map-mods/poe2/waystone-regex')
    for (const n of [1, 50, 100, 125, 999, 1000, 1001, 1500, 1990, 2000, 9999]) {
      const re = new RegExp(`^${atLeastAny(n)}$`)
      for (let k = 1; k <= 9999; k++) if (re.test(String(k)) !== k >= n) throw new Error(`atLeastAny(${n}) on ${k}`)
    }
    // The real T15 waystone has +125% Waystone Drop Chance; a 1500% minimum
    // stays within the stash search's 250 characters.
    const t15 = fixture('RareWaystoneT15Corrupted.txt').replace(/\r/g, '')
    expect(t15).toContain('Waystone Drop Chance: +125%')
    const universe = data.waystone.map(f => f.lines.join('\n'))
    const term = (v: number) => new RegExp(waystoneSearch({ ratings: {}, universe, highlight: 'good', mins: { waystones: v } }).text.replace(/^"|"$/g, ''), 'i')
    expect(term(125).test(t15)).toBe(true)
    expect(term(126).test(t15)).toBe(false)
    expect(term(1500).test(t15.replace('+125%', '+1250%'))).toBe(false)
    expect(term(1500).test(t15.replace('+125%', '+1500%'))).toBe(true)
  })
})
