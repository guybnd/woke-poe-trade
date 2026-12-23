// Unique bases by their average drop, and Chase uniques (Guy's picks A, K1,
// S1, 2026-11-28): Leather Belt is mostly 1c uniques plus a rare Headhunter,
// so it's worth its average (only T0 is a chase) and goes to Chase uniques (Always, own look); a
// boss base that also drops world uniques is priced by those.
import { describe, it, expect } from 'vitest'
import { parseFilter } from '@/web/woke/loot-filter/parse'
import { currencyItems } from '@/web/woke/loot-filter/priced-rows'
import { currencyLook } from '@/web/woke/loot-filter/loot-looks'
import { defaultCurrency, normalizeCurrency, toggleNotAvg } from '@/web/woke/loot-filter/currency-settings'
import { sectionMode } from '@/web/woke/loot-filter/loot-sections'
import { NET_GROUPS, dropLookup } from '@/web/woke/loot-filter/economy'
import type { PriceItem } from '@/web/woke/market/types'
import { neverSink } from '../helpers/neversink'

const line = (name: string, chaos: number, type = 'UniqueAccessory'): PriceItem => ({ type, name, variant: '', chaos, gaps: 0 } as PriceItem)
const ITEMS = [
  line('Headhunter', 50000), line('Wurm\'s Molt', 1), line('Immortal Flesh', 2), line('Leash of Oblation', 3),
  line('The Primordial Chain', 4), line('Araku Tiki', 1), line('Tavukai', 1),
  line('Voll\'s Devotion', 7)
]
const ON: Record<string, string[]> = {
  'Leather Belt': ['Headhunter', 'Wurm\'s Molt', 'Immortal Flesh', 'Leash of Oblation'],
  'Coral Amulet': ['The Primordial Chain', 'Araku Tiki', 'Tavukai'],
  // Eternal Damnation (Lycia) isn't a random drop: left out already.
  'Agate Amulet': ['Voll\'s Devotion']
}
const TIERS: Record<string, number> = { 'Headhunter': 0, 'Wurm\'s Molt': 5, 'Immortal Flesh': 5, 'Leash of Oblation': 3, 'The Primordial Chain': 4, 'Araku Tiki': 5, 'Tavukai': 3, 'Voll\'s Devotion': 2 }
const U = NET_GROUPS.find(g => g.unique)!
const look = dropLookup(ITEMS, b => ON[b] ?? [], TIERS)

describe('unique bases by their average drop', () => {
  it('a rare jackpot is a chase, left out of the average', () => {
    const p = look(U, 'Leather Belt')!
    expect(p.chaos).toBeGreaterThan(1)
    expect(p.chaos).toBeLessThan(3)
    expect(p.drop).toMatchObject({ of: 3, chase: [{ name: 'Headhunter', chaos: 50000 }] })
    expect(p.drop?.uniques.find(u => u.name === 'Headhunter')).toMatchObject({ chase: true, counted: false, out: false })
  })

  it('one 4c unique among 1c ones doesn\'t carry the base', () => {
    const p = look(U, 'Coral Amulet')!
    expect(p.chaos).toBeLessThan(2)
    expect(p.drop?.chase).toEqual([])
  })

  it('a unique you leave out doesn\'t count; leaving out all counts all', () => {
    const out = dropLookup(ITEMS, b => ON[b] ?? [], TIERS, new Set(['The Primordial Chain']))
    const p = out(U, 'Coral Amulet')!
    expect(p.drop?.of).toBe(2)
    expect(p.drop?.uniques.find(u => u.name === 'The Primordial Chain')).toMatchObject({ out: true, counted: false })
    expect(p.chaos).toBeLessThan(look(U, 'Coral Amulet')!.chaos)
    const all = dropLookup(ITEMS, b => ON[b] ?? [], TIERS, new Set(['Voll\'s Devotion']))
    expect(all(U, 'Agate Amulet')?.chaos).toBe(7)
    expect(toggleNotAvg({ notAvg: ['B'] }, 'A')).toEqual(['A', 'B'])
    expect(toggleNotAvg({ notAvg: ['A', 'B'] }, 'A')).toEqual(['B'])
    expect(normalizeCurrency({ ...defaultCurrency(), notAvg: ['Tavukai', 'bad"name'] }).notAvg).toEqual(['Tavukai'])
  })

  it('a base with no world drop is worth its best unique (what lies on the ground)', () => {
    const v = dropLookup([line('Voices', 1200, 'UniqueJewel')], () => [], null, new Set(), () => ['Voices'])
    expect(v(U, 'Large Cluster Jewel')).toMatchObject({ chaos: 1200, noWorld: true })
  })

  it('a unique with only variant lines is worth its cheapest real one (what most drops are)', () => {
    const v1 = { ...line('Voices', 164000, 'UniqueJewel'), variant: '1 passive' } as PriceItem
    const v7 = { ...line('Voices', 300, 'UniqueJewel'), variant: '7 passives' } as PriceItem
    const v = dropLookup([v1, v7], () => [], null, new Set(), () => ['Voices'])
    expect(v(U, 'Large Cluster Jewel')?.chaos).toBe(300)
  })

  it('only T0 is a chase: a valuable T2 unique still counts', () => {
    expect(look(U, 'Agate Amulet')?.chaos).toBe(7)
    expect(look(U, 'Agate Amulet')?.drop?.chase).toEqual([])
  })

  it('a base whose only unique is T0 is a chase base at that price', () => {
    const one = dropLookup([line('Kalandra\'s Touch', 4000)], () => ['Kalandra\'s Touch'], { 'Kalandra\'s Touch': 0 })
    expect(one(U, 'Ring')).toMatchObject({ chaos: 4000, drop: { of: 1, chase: [{ name: 'Kalandra\'s Touch', chaos: 4000 }] } })
  })

  it('chase bases go to Chase uniques, Always, with their own look; boss bases with world drops get their own section', () => {
    const doc = parseFilter(neverSink('1-REGULAR'))
    const items = new Map(currencyItems(doc, look).map(i => [i.name, i]))
    expect(items.get('Leather Belt')).toMatchObject({ cat: 'uniqchase', avg: true, of: 3, chase: [{ name: 'Headhunter', chaos: 50000 }] })
    expect(items.get('Coral Amulet')?.cat).not.toBe('uniqchase')
    expect(items.get('Agate Amulet')?.cat).toBe('uniqbossmix')
    // No world-drop unique on it (none in ON): boss and special drops, whatever NeverSink's tier.
    expect(items.get('Cabalist Regalia')?.cat).toBe('uniqboss')
    const cfg = defaultCurrency()
    expect(sectionMode(cfg, 'uniqchase')).toBe('always')
    const small = currencyLook(1, 'uniqchase', cfg)
    // Default style T6 sage (Guy's pick); a picked style changes ground and icon.
    expect(small.icon).toMatchObject({ shape: 'Star', color: 'Green' })
    expect(small.background?.slice(0, 3)).toEqual([220, 235, 210])
    const teal = currencyLook(1, 'uniqchase', { ...cfg, chaseLook: 'T4' })
    expect(teal.icon).toMatchObject({ shape: 'Star', color: 'Cyan' })
    expect(teal.background?.slice(0, 3)).toEqual([200, 240, 232])
    expect(normalizeCurrency({ ...cfg, chaseLook: 'T4' }).chaseLook).toBe('T4')
    expect(normalizeCurrency({ ...cfg, chaseLook: 'bad' }).chaseLook).toBeUndefined()
  })

  it('a base with a world unique and a boss-only one goes to Boss drops, also world drops (Guy 2026-11-30)', () => {
    // Coral Amulet's uniques drop anywhere; add a boss-only one (like Onyx
    // Amulet's Yoke of Suffering). The price stays the world average.
    const all = (b: string) => b === 'Coral Amulet' ? [...ON[b], 'Boss Trinket'] : ON[b] ?? []
    const boss = dropLookup(ITEMS, b => ON[b] ?? [], TIERS, new Set(), all, n => n === 'Boss Trinket')
    expect(boss(U, 'Coral Amulet')).toMatchObject({ boss: true, chaos: look(U, 'Coral Amulet')!.chaos })
    expect(boss(U, 'Leather Belt')?.boss).toBeUndefined()
    const items = new Map(currencyItems(parseFilter(neverSink('1-REGULAR')), boss).map(i => [i.name, i]))
    expect(items.get('Coral Amulet')?.cat).toBe('uniqbossmix')
    // Chase uniques keep theirs, boss bases with no world drop stay Boss drops.
    expect(items.get('Leather Belt')?.cat).toBe('uniqchase')
    expect(items.get('Cabalist Regalia')?.cat).toBe('uniqboss')
    // By price estimate: the world average decides; a boss farmer sets Always show.
    expect(sectionMode(defaultCurrency(), 'uniqbossmix')).toBe('auto')
  })

  it('a boss unique you tick counts in its base average (Guy 2026-11-30)', () => {
    const items = [...ITEMS, line('Boss Trinket', 40)]
    const all = (b: string) => b === 'Coral Amulet' ? [...ON[b], 'Boss Trinket'] : ON[b] ?? []
    const isBoss = (n: string) => n === 'Boss Trinket'
    const off = dropLookup(items, b => ON[b] ?? [], TIERS, new Set(), all, isBoss)(U, 'Coral Amulet')!
    expect(off.drop?.uniques.find(u => u.name === 'Boss Trinket')).toMatchObject({ noDrop: true, boss: true, counted: false })
    const on = dropLookup(items, b => ON[b] ?? [], TIERS, new Set(), all, isBoss, new Set(['Boss Trinket']))(U, 'Coral Amulet')!
    expect(on.chaos).toBeGreaterThan(off.chaos)
    expect(on.drop?.uniques.find(u => u.name === 'Boss Trinket')).toMatchObject({ boss: true, bossIn: true, counted: true })
    expect(on.drop?.of).toBe((off.drop?.of ?? 0) + 1)
    // A ticked name that isn't a boss drop changes nothing.
    const notBoss = dropLookup(items, b => ON[b] ?? [], TIERS, new Set(), all, () => false, new Set(['Boss Trinket']))(U, 'Coral Amulet')!
    expect(notBoss.chaos).toBe(off.chaos)
  })

  it('a ticked boss unique with no price stays listed, and a ticked T0 boss unique is no chase', () => {
    const all = (b: string) => b === 'Coral Amulet' ? [...ON[b], 'Unpriced Boss', 'Big Boss'] : ON[b] ?? []
    const isBoss = (n: string) => n === 'Unpriced Boss' || n === 'Big Boss'
    const p = dropLookup([...ITEMS, line('Big Boss', 900)], b => ON[b] ?? [], { ...TIERS, 'Big Boss': 0 }, new Set(), all, isBoss, new Set(['Unpriced Boss', 'Big Boss']))(U, 'Coral Amulet')!
    expect(p.drop?.uniques.find(u => u.name === 'Unpriced Boss')).toMatchObject({ noDrop: true, boss: true, bossIn: true })
    expect(p.drop?.uniques.find(u => u.name === 'Big Boss')).toMatchObject({ counted: true, chase: false, bossIn: true })
    expect(p.drop?.chase).toEqual([])
  })
})
