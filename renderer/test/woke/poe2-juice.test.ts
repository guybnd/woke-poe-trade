import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { JUICE_GOALS, juiceGoal, juiceLookup, juiceMods, tabletLine, tabletModsFor, waystoneModsFor } from '@/web/woke/search/poe2/juice-plan'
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
  it('gives the Juice tab a goal\'s mods, any tablet first, and falls back to rarity', () => {
    expect(juiceGoal('breach').id).toBe('breach')
    expect(juiceGoal('nope').id).toBe('rarity')
    expect(juiceGoal(undefined).id).toBe('rarity')
    const { tablet, waystone } = juiceMods(goal('rarity'), data)
    expect(tablet[0].name).toBe("Collector's")
    const firstOnly = tablet.findIndex(m => m.tablets)
    if (firstOnly >= 0) expect(tablet.slice(firstOnly).every(m => m.tablets)).toBe(true)
    expect(waystone.map(f => f.rewards.rarity)).toEqual([...waystone.map(f => f.rewards.rarity)].sort((a, b) => b! - a!))
    expect(juiceMods(goal('breach'), data).waystone).toEqual([])
  })
  it('keeps the Juice tab and its goal in the saved state, and mends a bad one', async () => {
    const { defaultPoe2State, poe2State } = await import('@/web/woke/map-mods/poe2/state')
    expect(defaultPoe2State().juice.goal).toBe('rarity')
    const kept = { poe2: { ...defaultPoe2State(), tab: 'juice' as const, juice: { goal: 'breach' } } }
    expect(poe2State(kept).tab).toBe('juice')
    expect(poe2State(kept).juice.goal).toBe('breach')
    const old = { poe2: { ...defaultPoe2State(), tab: 'tablet' as const } } as { poe2: ReturnType<typeof defaultPoe2State> }
    delete (old.poe2 as Partial<typeof old.poe2>).juice
    expect(poe2State(old).juice.goal).toBe('rarity')
    expect(poe2State(old).tab).toBe('tablet')
    const bad = { poe2: { ...defaultPoe2State(), tab: 'zzz' as never } }
    expect(poe2State(bad).tab).toBe('waystone')
  })
  it('saves the last mod tab, so Juice keeps its search after a restart', async () => {
    const { defaultPoe2State, poe2State } = await import('@/web/woke/map-mods/poe2/state')
    expect(defaultPoe2State().kind).toBe('waystone')
    const kept = { poe2: { ...defaultPoe2State(), tab: 'juice' as const, kind: 'tablet' as const } }
    expect(poe2State(kept).kind).toBe('tablet')
    // Older configs have no kind: the saved tab when it's a mod tab, else waystones.
    const old = (tab: string) => {
      const o = { poe2: { ...defaultPoe2State(), tab: tab as never } }
      delete (o.poe2 as Partial<typeof o.poe2>).kind
      return poe2State(o).kind
    }
    expect(old('tablet')).toBe('tablet')
    expect(old('waystone')).toBe('waystone')
    expect(old('juice')).toBe('waystone')
    expect(poe2State({ poe2: { ...defaultPoe2State(), kind: 'zzz' as never } }).kind).toBe('waystone')
  })
  it('stays quiet otherwise', () => {
    for (const q of ['rarity', 'juice zzz', 'breach', 'jui']) expect(look(q, ctx), q).toEqual([])
    expect(juiceLookup(null)('juice', ctx)).toEqual([])
  })
})
