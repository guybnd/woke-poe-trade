// Net worth (personal stash reader): absent without personal.flag, and the
// reusable data layer: valuing, categories, "since last refresh", snapshots.
import { describe, it, expect } from 'vitest'
import { MODULES } from '@/web/woke/modules'
import { personalOn, loadPersonal } from '@/web/woke/personal'
import {
  baselineOf, categoryOfSlug, diffStash, emptyHistory, gemVariant, isRolledMap, isUniqueFrame, itemKey, itemLabel, mapBase, perHourToday, recordRead, sinceYesterday, valueStash
} from '@/web/woke/net-worth/valuation'
import { valueByTab } from '@/web/woke/net-worth/ledger'
import type { PriceOf, StashItemLike } from '@/web/woke/net-worth/valuation'

const item = (typeLine: string, stack = 1, extra: Partial<StashItemLike> = {}): StashItemLike =>
  ({ name: '', typeLine, baseType: typeLine, frame: 5, stack, icon: '', ...extra })

const PRICES: Record<string, { chaos: number, category: 'currency' | 'fragments' | 'cards' | 'gear' | 'other' }> = {
  'Chaos Orb': { chaos: 1, category: 'currency' },
  'Divine Orb': { chaos: 200, category: 'currency' },
  'The Apothecary': { chaos: 1000, category: 'cards' },
  'Sacrifice at Dawn': { chaos: 2, category: 'fragments' }
}
const priceOf: PriceOf = (i) => PRICES[i.typeLine] ?? null

describe('personal gate', () => {
  it('has no net worth module without the flag', async () => {
    await loadPersonal()
    expect(personalOn.value).toBe(false)
    expect(MODULES.some(m => m.id === 'net-worth')).toBe(false)
    expect(MODULES.some(m => m.widgetTypes.includes('woke-net-worth'))).toBe(false)
  })
})

describe('valueStash', () => {
  it('sums by category, across tabs, and counts what has no price', () => {
    const v = valueStash([
      { name: 'Currency', items: [item('Chaos Orb', 300), item('Divine Orb', 2)] },
      { name: 'Dump', items: [item('Divine Orb', 1), item('The Apothecary', 1, { frame: 6 }), item('Doom Shell', 1, { frame: 2 })] }
    ], priceOf)
    expect(v.chaos).toBe(300 + 600 + 1000)
    expect(v.byCategory).toEqual({ currency: 900, fragments: 0, cards: 1000, gear: 0, other: 0 })
    expect(v.unpriced).toBe(1)
    const div = v.lines.find(l => l.name === 'Divine Orb')!
    expect(div.count).toBe(3)
    expect(div.tabs).toEqual(['Currency', 'Dump'])
    expect(v.lines[0].name).toBe('The Apothecary')
  })
})

describe('unpriced items that came or went (crafting runs)', () => {
  it('lists a fresh rare as made, worth nothing, and a sold one as gone', () => {
    const rare = item('Titan Greaves', 1, { frame: 2, name: 'Glyph Spiral' })
    const old = item('Hubris Circlet', 1, { frame: 2, name: 'Doom Crown' })
    const before = baselineOf(valueStash([{ name: 'A', items: [item('Chaos Orb', 50), old] }], priceOf))
    const d = diffStash(before, valueStash([{ name: 'A', items: [item('Chaos Orb', 10), rare] }], priceOf), 1)
    expect(d.netChaos).toBe(-40)
    expect(d.unpricedIn?.map(l => [l.key, l.count, l.chaos])).toEqual([['R:Glyph Spiral Titan Greaves', 1, 0]])
    expect(d.unpricedOut?.map(l => [l.key, l.count])).toEqual([['R:Doom Crown Hubris Circlet', 1]])
  })
  it('has no unpriced lists when nothing unpriced moved', () => {
    const v = valueStash([{ name: 'A', items: [item('Chaos Orb', 5)] }], priceOf)
    const d = diffStash(baselineOf(v), v, 1)
    expect('unpricedIn' in d || 'unpricedOut' in d).toBe(false)
  })
})

describe('since last refresh', () => {
  it('lists what came and went, at current prices', () => {
    const before = baselineOf(valueStash([{ name: 'A', items: [item('Divine Orb', 2), item('Sacrifice at Dawn', 10)] }], priceOf))
    const after = valueStash([{ name: 'B', items: [item('Divine Orb', 3), item('The Apothecary', 1, { frame: 6 })] }], priceOf)
    const d = diffStash(before, after, 123)
    expect(d.added.map(l => [l.name, l.count, l.chaos])).toEqual([['The Apothecary', 1, 1000], ['Divine Orb', 1, 200]])
    expect(d.removed.map(l => [l.name, l.count, l.chaos])).toEqual([['Sacrifice at Dawn', 10, 20]])
    expect(d.netChaos).toBe(1180)
  })

  it('rolled maps priced for the first time are not a gain (a baseline from before kept them by name)', () => {
    const rare = (name: string) => item('Nightmare Map', 1, { name, frame: 2, mapTier: 17 })
    const mapPrice: PriceOf = (i) => i.typeLine === 'Nightmare Map' ? { chaos: 200, category: 'other' } : priceOf(i)
    const before = baselineOf(valueStash([{ name: 'A', items: [rare('Doom Sanctum'), rare('Ghastly Ward')] }], priceOf))
    // As saved before the change: no v3 marker, maps under their own names.
    const oldBase = Object.fromEntries(Object.entries(before).filter(([k]) => k !== '\u0000v3').map(([k, v]) => [k.startsWith('R:') ? `R:x ${k.slice(2)}` : k, v]))
    const after = valueStash([{ name: 'A', items: [rare('Doom Sanctum'), rare('Ghastly Ward')] }], mapPrice)
    expect(diffStash(oldBase, after, 1).netChaos).toBe(0)
    // From then on a new map is new.
    const next = valueStash([{ name: 'A', items: [rare('Doom Sanctum'), rare('Ghastly Ward'), rare('Fell Ward')] }], mapPrice)
    expect(diffStash(baselineOf(after), next, 2).netChaos).toBe(200)
  })

  // As /api/stash sends a map tab's special sections in 3.30: no Map Tier, the
  // guardian or conqueror only in a mod line, Valdo Maps each named.
  const t16 = (mods: string[], name = '') => item('Map (Tier 16)', 1, { name, frame: 2, mods })
  const valdo = (name: string) => item('Valdo Map', 1, { name, frame: 10 })
  const NINJA: Record<string, number> = { 'Map (Tier 16)': 2, 'Drox Map (Tier 16)': 24, 'The Purifier Map (Tier 16)': 5, 'Shaper Guardian Map': 3 }
  const ninjaMaps: PriceOf = (i) => i.frame === 0 && NINJA[i.typeLine] != null ? { chaos: NINJA[i.typeLine], category: 'other' } : null
  // prices.ts's rule: a rolled map is priced as its base.
  const viaBase: PriceOf = (i) => isRolledMap(i) ? ninjaMaps({ ...i, name: '', typeLine: mapBase(i), frame: 0 }) : ninjaMaps(i)

  it('3.30 conqueror and Elder guardian maps are priced by their boss, plain T16 rares by their base', () => {
    const drox = t16(["Map contains Drox's Citadel"])
    const purifier = t16(['Area is influenced by The Elder', 'Map is occupied by The Purifier', "Area is Influenced by the Originator's Memories"], 'Anguish Progression')
    const plain = t16(['Monsters have 70% chance to Avoid Elemental Ailments'], 'Grim Path')
    expect([drox, purifier, plain].map(mapBase)).toEqual(['Drox Map (Tier 16)', 'The Purifier Map (Tier 16)', 'Map (Tier 16)'])
    const read = valueStash([{ name: 'Maps', items: [drox, drox, purifier, plain, item('Shaper Guardian Map', 1, { name: 'Mind Choice', frame: 2 })] }], viaBase)
    expect(read.lines.map(l => [l.key, l.count, l.chaos])).toEqual([
      ['R:Drox Map (Tier 16)', 2, 48], ['R:The Purifier Map (Tier 16)', 1, 5], ['R:Shaper Guardian Map', 1, 3], ['R:Map (Tier 16)', 1, 2]
    ])
    expect(read.unpricedLines).toEqual([])
  })

  it('Valdo Maps are one unpriced row', () => {
    const read = valueStash([{ name: 'Maps', items: [valdo('Brutal Dregs'), valdo('Silent Reach')] }], viaBase)
    expect(read.unpricedLines.map(l => [l.key, l.name, l.count])).toEqual([['Valdo Map', 'Valdo Map', 2]])
  })

  it('3.30 maps priced for the first time are not a gain (a baseline from before kept them by name)', () => {
    const maps = [t16(["Map contains Drox's Citadel"]), t16(['Map is occupied by The Purifier'], 'Anguish Progression'), valdo('Brutal Dregs')]
    // As saved before the change: no v5 marker, maps under their old keys.
    const before = baselineOf(valueStash([], priceOf))
    delete before['\u0000v5']
    for (const k of ['R:Map (Tier 16)', 'R:Anguish Progression Map (Tier 16)', 'Brutal Dregs Valdo Map']) before[k] = { name: k, icon: '', count: 1, unitChaos: 0 }
    const after = valueStash([{ name: 'M', items: maps }], viaBase)
    const d = diffStash(before, after, 1)
    expect(d.netChaos).toBe(0)
    expect(d.unpricedIn).toBeUndefined()
    expect(d.unpricedOut).toBeUndefined()
    // From then on a new one is new.
    const next = valueStash([{ name: 'M', items: [...maps, t16(["Map contains Drox's Citadel"])] }], viaBase)
    expect(diffStash(baselineOf(after), next, 2).netChaos).toBe(24)
  })

  it('blighted rolled maps keep "Blighted"', () => {
    const m = item('Blighted Strand Map', 1, { baseType: 'Strand Map', frame: 2, name: 'Grim Path', mapTier: 16 })
    expect(itemKey(m)).toBe('R:Blighted Strand Map|T16')
  })

  it('moving between tabs is no change', () => {
    const before = baselineOf(valueStash([{ name: 'A', items: [item('Divine Orb', 2)] }], priceOf))
    const d = diffStash(before, valueStash([{ name: 'B', items: [item('Divine Orb', 2)] }], priceOf), 1)
    expect(d.added).toEqual([])
    expect(d.removed).toEqual([])
  })
})

describe('your prices and ignored items', () => {
  const rare = item('Hubris Circlet', 1, { frame: 2, name: 'Doom Crown' })
  const tabs = [
    { id: 't1', name: 'A', items: [item('Divine Orb', 2), item('Sacrifice at Dawn', 10), rare] },
    { id: 't2', name: 'B', items: [item('Divine Orb', 1)] }
  ]

  it('your price wins over poe.ninja and keeps its price for the hover', () => {
    const v = valueStash(tabs, priceOf, { prices: { 'Divine Orb': 150 }, ignored: [] })
    const div = v.lines.find(l => l.key === 'Divine Orb')!
    expect([div.unitChaos, div.chaos, div.mine, div.ninjaChaos]).toEqual([150, 450, true, 200])
    expect(v.chaos).toBe(450 + 20)
    expect(v.byCategory.currency).toBe(450)
  })

  it('gives an unpriced rare a price, by its own name', () => {
    const before = valueStash(tabs, priceOf)
    expect(before.unpriced).toBe(1)
    expect(before.unpricedLines.map(l => [l.key, l.name, l.state, l.chaos])).toEqual([['R:Doom Crown Hubris Circlet', 'Doom Crown, Hubris Circlet', 'unpriced', 0]])
    const v = valueStash(tabs, priceOf, { prices: { [itemKey(rare)]: 300 }, ignored: [] })
    expect(v.unpriced).toBe(0)
    expect(v.unpricedLines).toEqual([])
    const line = v.lines.find(l => l.key === itemKey(rare))!
    expect([line.chaos, line.category, line.mine, line.ninjaChaos]).toEqual([300, 'gear', true, null])
    expect(v.chaos).toBe(600 + 20 + 300)
  })

  it('two rares on one base are two things', () => {
    expect(itemKey(rare)).not.toBe(itemKey({ ...rare, name: 'Grim Halo' }))
  })

  it('rare and magic maps go by their base: one row, one price', () => {
    const map = { name: 'Doom Sanctum', typeLine: 'Nightmare Map', baseType: 'Nightmare Map', frame: 2, stack: 1, icon: '', mapTier: 17 }
    expect(itemKey(map)).toBe(itemKey({ ...map, name: 'Ghastly Ward' }))
    expect(itemKey(map)).not.toBe(itemKey({ ...map, frame: 0, name: '' }))
    expect(itemLabel(map)).toBe('Nightmare Map (T17, rare)')
    const magic = { ...map, name: '', typeLine: 'Burning Nightmare Map of Giants', frame: 1 }
    expect(itemLabel(magic)).toBe('Nightmare Map (T17, magic)')
  })

  it('ignored items leave the totals and tab values but stay listed', () => {
    const prefs = { prices: {}, ignored: ['Divine Orb', itemKey(rare)] }
    const v = valueStash(tabs, priceOf, prefs)
    expect(v.chaos).toBe(20)
    expect(v.lines.map(l => l.key)).toEqual(['Sacrifice at Dawn'])
    expect(v.unpriced).toBe(0)
    expect(v.ignoredLines.map(l => [l.key, l.count, l.state])).toEqual([['Divine Orb', 3, 'ignored'], ['R:Doom Crown Hubris Circlet', 1, 'ignored']])
    expect(valueByTab(tabs, priceOf, prefs).map(t => t.chaos)).toEqual([20, 0])
    expect(valueByTab(tabs, priceOf, { prices: { 'Divine Orb': 100 }, ignored: [] }).map(t => t.chaos)).toEqual([220, 100])
  })

  it('ignoring, un-ignoring or pricing an item is never a gain or a loss', () => {
    const plain = valueStash(tabs, priceOf)
    const ignored = valueStash(tabs, priceOf, { prices: {}, ignored: ['Divine Orb'] })
    const priced = valueStash(tabs, priceOf, { prices: { [itemKey(rare)]: 300 }, ignored: [] })
    for (const [a, b] of [[plain, ignored], [ignored, plain], [plain, priced]]) {
      const d = diffStash(baselineOf(a), b, 1)
      expect([d.added, d.removed, d.netChaos]).toEqual([[], [], 0])
    }
  })

  it('an ignored item that leaves is no loss', () => {
    const before = baselineOf(valueStash(tabs, priceOf))
    const d = diffStash(before, valueStash([{ id: 't1', name: 'A', items: [item('Sacrifice at Dawn', 10)] }], priceOf, { prices: {}, ignored: ['Divine Orb'] }), 1)
    expect(d.removed.map(l => l.key)).toEqual([])
  })

  it('an unidentified rare map is not a normal one: no gain every read', () => {
    const map = (frame: number, n: number) => item('Strand Map', n, { frame, mapTier: 16 })
    const priceMap: PriceOf = (i) => i.typeLine === 'Strand Map' && i.frame === 0 ? { chaos: 5, category: 'other' } : null
    const read = valueStash([{ name: 'M', items: [map(0, 20), map(2, 5)] }], priceMap)
    expect(read.lines.map(l => [l.key, l.count])).toEqual([['Strand Map|T16', 20]])
    expect(read.unpricedLines.map(l => [l.key, l.count])).toEqual([['R:Strand Map|T16', 5]])
    const d = diffStash(baselineOf(read), read, 1)
    expect([d.added, d.removed]).toEqual([[], []])
  })

  it('a baseline from before your prices: pricing a rare is no gain', () => {
    const old = { 'Divine Orb': { name: 'Divine Orb', icon: '', count: 3, unitChaos: 200 }, 'Sacrifice at Dawn': { name: 'Sacrifice at Dawn', icon: '', count: 10, unitChaos: 2 } }
    const d = diffStash(old, valueStash(tabs, priceOf, { prices: { [itemKey(rare)]: 300 }, ignored: [] }), 1)
    expect([d.added, d.removed]).toEqual([[], []])
  })

  it('spending what was ignored at the last read is still a loss', () => {
    const base = baselineOf(valueStash(tabs, priceOf, { prices: {}, ignored: ['Divine Orb'] }))
    const d = diffStash(base, valueStash([{ id: 't1', name: 'A', items: [item('Sacrifice at Dawn', 10), rare] }], priceOf), 1)
    expect(d.removed.map(l => [l.key, l.count, l.chaos])).toEqual([['Divine Orb', 3, 600]])
  })

  it('selling a rare you priced since the last read is a loss at your price', () => {
    const base = baselineOf(valueStash(tabs, priceOf))
    const d = diffStash(base, valueStash([{ id: 't1', name: 'A', items: [item('Divine Orb', 3), item('Sacrifice at Dawn', 10)] }], priceOf, { prices: { [itemKey(rare)]: 300 }, ignored: [] }), 1)
    expect(d.removed.map(l => [l.key, l.chaos])).toEqual([[itemKey(rare), 300]])
  })

  it('an unpriced item that comes or goes is worth nothing', () => {
    const before = baselineOf(valueStash([{ name: 'A', items: [rare] }], priceOf))
    expect(diffStash(before, valueStash([{ name: 'A', items: [] }], priceOf), 1).removed).toEqual([])
    const fresh = diffStash(baselineOf(valueStash([{ name: 'A', items: [] }], priceOf)), valueStash([{ name: 'A', items: [rare] }], priceOf), 1)
    expect(fresh.added).toEqual([])
  })
})

describe('history', () => {
  const day = (d: number, h = 12) => new Date(2026, 10, d, h).getTime()
  const v = (chaos: number) => ({ chaos, byCategory: { currency: chaos, fragments: 0, cards: 0, gear: 0, other: 0 }, lines: [], unpriced: 0, unpricedLines: [], ignoredLines: [] })

  it('keeps the last read of each day and today\'s points', () => {
    let h = emptyHistory()
    h = recordRead(h, v(1000), 200, day(11, 20))
    h = recordRead(h, v(2000), 250, day(12, 10))
    h = recordRead(h, v(2500), 250, day(12, 12))
    expect(Object.keys(h.days)).toEqual(['2026-11-11', '2026-11-12'])
    expect(h.today.points).toHaveLength(2)
    expect(h.countedReadAt).toBe(day(12, 12))
    // 2500/250 - 1000/200 = 10 - 5
    expect(sinceYesterday(h, 2500, 250, day(12, 13))).toBe(5)
    // 500 chaos over 2 hours
    expect(perHourToday(h, day(12, 13))).toBe(250)
  })

  it('has no per hour with one read', () => {
    const h = recordRead(emptyHistory(), v(10), 200, day(12))
    expect(perHourToday(h, day(12))).toBeNull()
    expect(sinceYesterday(h, 10, 200, day(12))).toBeNull()
  })
})

describe('stash gains', () => {
  it('sums refreshes inside a time range', async () => {
    const { addGain, gainOf, gainsBetween } = await import('@/web/woke/net-worth/valuation')
    const diff = (at: number, netChaos: number) => ({ at, added: [], removed: [], netChaos })
    let gains = addGain([], gainOf(diff(100, 400), null, 200))
    gains = addGain(gains, gainOf(diff(200, -100), 100, 200))
    gains = addGain(gains, gainOf(diff(300, 1000), 200, null))
    gains = addGain(gains, gainOf(diff(200, -100), 100, 200))
    expect(gains).toHaveLength(3)
    expect(gainsBetween(gains, 100, 250)).toEqual({ chaos: 300, divine: 1.5, spent: 0, reads: 2, first: 100, last: 200 })
    expect(gainsBetween(gains, 0, 1000).divine).toBeNull()
    expect(gainsBetween(gains, 400, 500).reads).toBe(0)
  })
})

describe('gem variants', () => {
  it('names gems like poe.ninja', async () => {
    const { gemVariant } = await import('@/web/woke/net-worth/valuation')
    const gem = (gemLevel: number, quality: number, corrupted = false) => item('Empower Support', 1, { frame: 4, gemLevel, quality, corrupted })
    expect(gemVariant(gem(1, 0))).toBe('1')
    expect(gemVariant(gem(20, 0))).toBe('20')
    expect(gemVariant(gem(21, 20, true))).toBe('21/20c')
    expect(gemVariant(gem(5, 18))).toBe('1/20')
    expect(gemVariant(gem(20, 23, true))).toBe('20/23c')
  })
})

describe('bug hunt round 2', () => {
  const gem = (gemLevel: number, quality = 0) => ({ name: '', typeLine: 'Awakened Added Fire Damage Support', baseType: '', frame: 4, stack: 1, icon: '', gemLevel, quality })
  it('names a gem by its own level when asked, for gems that top out under 20', () => {
    expect(gemVariant(gem(5, 20), true)).toBe('5/20')
    expect(gemVariant(gem(5, 20))).toBe('1/20')
    expect(gemVariant(gem(21, 20), true)).toBe('21/20')
  })
  it('values relics and foils as their unique, by name', () => {
    const relic = { name: 'Kingmaker', typeLine: 'Despot Axe', baseType: 'Despot Axe', frame: 9, stack: 1, icon: '' }
    expect(isUniqueFrame(9) && isUniqueFrame(10) && isUniqueFrame(3)).toBe(true)
    expect(itemLabel(relic)).toBe('Kingmaker')
    expect(itemKey(relic)).not.toBe(itemKey({ ...relic, name: '', frame: 0 }))
    const v = valueStash([{ name: 'A', items: [relic] }], () => ({ chaos: 91, category: 'gear' }))
    expect(v.lines[0].tipName).toBe('Kingmaker')
  })
})

describe('net worth categories from poe.ninja', () => {
  it('counts omens as currency, so they are liquid', () => {
    expect(categoryOfSlug('omens')).toBe('currency')
    expect(categoryOfSlug('currency')).toBe('currency')
    expect(categoryOfSlug('scarabs')).toBe('fragments')
    expect(categoryOfSlug('essences')).toBe('other')
  })
})
