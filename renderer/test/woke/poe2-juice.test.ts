import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { JUICE_GOALS, juiceLookup, tabletLine, tabletModsFor, waystoneModsFor } from '@/web/woke/search/poe2/juice-plan'
import type { WaystoneData } from '@/web/woke/map-mods/poe2/waystone-rules'
import type { LookupContext } from '@/web/woke/search/lookups/types'

const data = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/waystone-mods.json'), 'utf8')) as WaystoneData
const ctx: LookupContext = { price: () => null, items: [], tools: new Set(['woke-map-mods']), divine: null, now: 0, league: null }
const goal = (id: string) => JUICE_GOALS.find(g => g.id === id)!
const look = juiceLookup(data)

describe('PoE 2 juice advisor', () => {
  it('finds the tablet mods for a goal, and the waystone mods that add the same reward', () => {
    expect(tabletModsFor(goal('rarity'), data.tablet).map(m => m.name)).toContain("Collector's")
    expect(tabletModsFor(goal('pack'), data.tablet).map(m => m.name)).toContain('Breeding')
    expect(tabletModsFor(goal('breach'), data.tablet).every(m => m.tablets?.includes('Breach'))).toBe(true)
    const way = waystoneModsFor(goal('rarity'), data.waystone)
    expect(way.length).toBeGreaterThan(0)
    expect(way[0].rewards.rarity).toBeGreaterThanOrEqual(way[way.length - 1].rewards.rarity!)
    expect(waystoneModsFor(goal('gold'), data.waystone)).toEqual([])
    // Monster rarity is monsters, not items; a Delirium timer line isn't either.
    expect(tabletModsFor(goal('rarity'), data.tablet).map(m => m.name)).not.toContain('Abounding')
    expect(tabletModsFor(goal('monsters'), data.tablet).map(m => m.name)).toContain('Abounding')
    expect(tabletModsFor(goal('monsters'), data.tablet).map(m => m.name)).not.toContain('of Freeze Time')
  })
  it('writes a tablet mod with its rolls', () => {
    const m = data.tablet.find(t => t.name === "Collector's")!
    expect(tabletLine(m)).toBe('8-12% increased Rarity of Items found in Map')
  })
  it('"juice" lists every goal; "juice rarity" gives its card', () => {
    expect(look('juice', ctx)[0].name).toBe('Juice advisor')
    const [card] = look('juice rarity', ctx)
    expect(card.name).toBe('Juice for item rarity')
    expect(card.sections[0].table!.rows.length).toBeGreaterThan(0)
    expect(look('tablets for breach', ctx)[0].name).toBe('Juice for breach')
    expect(look('pack juice', ctx)[0].name).toBe('Juice for pack size')
    expect(look('juice for rarity', ctx)[0].name).toBe('Juice for item rarity')
    expect(look('juice quant', ctx)[0].name).toBe('Juice for waystones')
    // The juice card's best rarity tablet is any tablet's, not a boss-only one.
    const best = look('juice', ctx)[0].sections[1].table!.rows[0].cells[1]
    expect(typeof best === 'object' && best.text).toBe("Collector's")
    expect(look('juice temple', ctx)[0].sections[0].table!.rows.every(r => typeof r.cells[0] === 'object' && !/TowerIncursion/.test(r.cells[0].text))).toBe(true)
  })
  it('stays quiet otherwise', () => {
    for (const q of ['rarity', 'juice zzz', 'breach', 'jui']) expect(look(q, ctx), q).toEqual([])
    expect(juiceLookup(null)('juice', ctx)).toEqual([])
  })
})
