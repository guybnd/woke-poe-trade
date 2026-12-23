// Chancing bases from today's prices (WOKEPOET-1045), PoE 2: real uniques on
// real bases (PoE 2's item data and the wiki's "restricted" list), prices in
// exalts as the Loot tab has them, written onto PoE 2's own filter.
import fs from 'fs'
import path from 'path'
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import * as Data from '@/assets/data'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { DEFAULT_BUILD_RULES } from '@/web/woke/loot-filter/build-rules'
import { defaultPresets } from '@/web/woke/loot-filter/presets'
import { ownTables2 } from '@/web/woke/loot-filter/own-lists2'
import * as ownRules from '@/web/woke/loot-filter/own-rules'
import { lookups2 } from '@/web/woke/loot-filter/prices2'
import { CHANCING_TYPE, chanceBase, chanceBases } from '@/web/woke/loot-filter/chancing'
import { neverDrops, notWorldDrop, type Poe2UniqueInfo } from '@/assets/data/poe2/wiki'
import { itemFacts } from '@/web/woke/loot-filter/item-facts'
import { matchItem } from '@/web/woke/loot-filter/match'
import { lootDivine, lootGame } from '@/web/woke/loot-filter/loot-game'
import { keepGameNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import { validateFilter } from '@/web/woke/loot-filter/validate'
import type { Poe2DataItem } from '@/web/woke/loot-filter/poe2/shadow/lists2'
import type { OwnTables } from '@/web/woke/loot-filter/own-lists'

const DATA = path.join(__dirname, '../../../public/data/poe2')
const NAMES = readFilterNames(JSON.parse(fs.readFileSync(path.join(DATA, 'filter-names.json'), 'utf8')))!
const DAY1 = JSON.parse(fs.readFileSync(path.join(DATA, 'day1-prices.json'), 'utf8')) as { divineChaos: number, items: Array<[string, string, string, number]> }
const UNIQUES = JSON.parse(fs.readFileSync(path.join(DATA, 'uniques.json'), 'utf8')) as { uniques: Record<string, Poe2UniqueInfo> }
// The store's two rules (prices.ts): a boss's (restricted), or never drops
// (no drop, or out of the game).
const restricted = (name: string) => Boolean(UNIQUES.uniques[name]?.restricted)
const noDrop = (name: string) => neverDrops(UNIQUES.uniques[name])

let own: OwnTables
beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
  lootGame.value = 'poe2'
  const items = [...Data.ITEMS_ITERATOR('"namespace":"')] as unknown as Poe2DataItem[]
  own = ownTables2(items, DAY1.items, ownRules, DAY1.divineChaos)!
}, 60000)
afterAll(() => { lootGame.value = 'poe1' })

// poe.ninja in chaos, as the store reads it; the lookup turns it into exalts.
const EXALT = 1
const DIVINE_CHAOS = 100
// Amethyst Ring: Blackflame and Ming's Heart cheap, Original Sin the dearest,
// Veilpiercer only from a boss (restricted).
const PRICE_EX: Record<string, number> = { 'Blackflame': 5, "Ming's Heart": 3, 'Original Sin': 2000, 'Veilpiercer': 5000 }
function loot () {
  return lookups2({
    exalt: EXALT,
    item: () => null,
    unique: n => PRICE_EX[n] ?? 1,
    uniquesOn: b => own.bases?.().get(b) ?? [],
    restricted,
    noDrop
  }).loot
}

describe('chancing bases (PoE 2, real data)', () => {
  it('counts the dearest unique, each world unique the same, and never the boss unique', () => {
    expect(restricted('Veilpiercer')).toBe(true)
    const world = (own.bases?.().get('Amethyst Ring') ?? []).filter(n => !restricted(n))
    expect(world).toEqual(expect.arrayContaining(['Blackflame', "Ming's Heart", 'Original Sin']))
    const c = chanceBase(loot(), 'Amethyst Ring')!
    expect(c.uniques.map(u => u.name)).not.toContain('Veilpiercer')
    expect(c.uniques[0]).toMatchObject({ name: 'Original Sin', share: 1 / world.length })
    expect(c.avg).toBeCloseTo(world.reduce((n, u) => n + (PRICE_EX[u] ?? 1), 0) / world.length)
  })

  // Guy 2026-12-22: "fallen formation cannot be chanced". A base whose only
  // uniques a Chance Orb can't make leaves the list; one with another world
  // unique stays, priced on that one only.
  it('leaves out uniques a Chance Orb can\'t make, and bases with nothing else', () => {
    const dear = lookups2({ exalt: EXALT, item: () => null, unique: () => 5000, uniquesOn: b => own.bases?.().get(b) ?? [], restricted, noDrop }).loot
    const list = chanceBases(dear, own.bases!().keys())
    const byBase = new Map(list.map(c => [c.base, c.uniques.map(u => u.name)]))
    expect(own.bases!().get('Lamellar Mail')).toContain('The Fallen Formation')
    expect(byBase.has('Lamellar Mail')).toBe(false)
    expect(byBase.has('Chronal Sceptre')).toBe(false)
    expect(byBase.has('Scimitar')).toBe(false)
    expect(byBase.get('Linen Wraps')).toEqual(['Killjoy'])
    // A never-drop unique is listed as can't drop, not as a boss's: the base
    // stays a plain unique base on the Loot tab.
    const wraps = dear({ unique: true, type: 'uniques' } as never, 'Linen Wraps')!
    expect(wraps.boss).toBeUndefined()
    expect(wraps.drop!.uniques.find(u => u.name === 'Blessed Bonds')).toMatchObject({ noDrop: true, counted: false })
    expect(wraps.drop!.uniques.find(u => u.name === 'Blessed Bonds')?.boss).toBeUndefined()
    // The Fallen Formation stays a boss's unique (Eldra).
    expect(dear({ unique: true, type: 'uniques' } as never, 'Lamellar Mail')).toMatchObject({ noWorld: true })
    expect(byBase.get('Shrine Sceptre')).not.toContain('Guiding Palm')
    // No unique on the list is one the wiki says can't be chanced.
    const bad = list.flatMap(c => c.uniques.map(u => u.name)).filter(n => notWorldDrop(UNIQUES.uniques[n]))
    expect(bad).toEqual([])
  })

  it('leaves out Runemastered and Runeforged bases, however dear their uniques (Guy 2026-12-18)', () => {
    const bases = [...own.bases!().keys()]
    const runic = bases.filter(b => /^(Runemastered|Runeforged) /.test(b))
    expect(runic.length).toBeGreaterThan(0)
    const dear = lookups2({ exalt: EXALT, item: () => null, unique: () => 5000, uniquesOn: b => own.bases?.().get(b) ?? [], restricted, noDrop }).loot
    const list = chanceBases(dear, bases).map(c => c.base)
    expect(list.length).toBeGreaterThan(0)
    expect(list.filter(b => runic.includes(b))).toEqual([])
  })

  it('writes the bases at 2 div onto PoE 2\'s own filter', () => {
    const divine = lootDivine(DIVINE_CHAOS)!
    expect(divine).toBe(DIVINE_CHAOS)
    const l = loot()
    const p = defaultPresets()
    const { doc } = composeFilter('#TYPE: 3-STRICT', {
      presets: p,
      rules: [],
      edits: [],
      buildRules: { ...DEFAULT_BUILD_RULES },
      build: null,
      moves: [],
      safetyNet: { on: false, minChaos: 20 },
      prices: { lookup: null, loot: null, safety: null, breakdown: null, chance: chanceBases(l, own.bases!().keys()), divine },
      dustList: null,
      heldBack: () => false,
      stackHeld: () => false,
      own,
      ownBase: true,
      game: 'poe2',
      gameNames: d => keepGameNames(d, NAMES)
    })
    const ours = doc.blocks.filter(b => b.type === CHANCING_TYPE && !b.disabled)
    expect(ours).toHaveLength(1)
    const bases = ours[0].conditions.find(c => c.key === 'BaseType')!.values
    expect(bases).toContain('Amethyst Ring')
    // A base whose uniques are all 1 ex isn't worth chancing.
    expect(bases.every(b => (chanceBase(l, b)?.avg ?? 0) >= 2 * divine)).toBe(true)
    const ring = { ...itemFacts(['Item Class: Rings', 'Rarity: Normal', 'Amethyst Ring', '--------', 'Item Level: 80'].join('\n'), null), areaLevel: 80 }
    const m = matchItem(doc, ring)
    expect(m.final?.block.type).toBe(CHANCING_TYPE)
    expect(m.visibility).toBe('Show')
    expect(matchItem(doc, { ...ring, rarity: 'Magic' }).final?.block.type).not.toBe(CHANCING_TYPE)
    expect(validateFilter(doc).filter(e => e.block.type === CHANCING_TYPE).map(e => e.message)).toEqual([])
  })
  it('one unique at 100 div shows the base under a higher average line (WOKEPOET-1049)', () => {
    const l = lookups2({ exalt: EXALT, item: () => null, unique: n => n === 'Original Sin' ? 150 * DIVINE_CHAOS : 1, uniquesOn: b => own.bases?.().get(b) ?? [], restricted }).loot
    const p = defaultPresets()
    p.chancing.div = 500
    const { doc } = composeFilter('#TYPE: 3-STRICT', {
      presets: p,
      rules: [],
      edits: [],
      buildRules: { ...DEFAULT_BUILD_RULES },
      build: null,
      moves: [],
      safetyNet: { on: false, minChaos: 20 },
      prices: { lookup: null, loot: null, safety: null, breakdown: null, chance: chanceBases(l, own.bases!().keys()), divine: DIVINE_CHAOS },
      dustList: null,
      heldBack: () => false,
      stackHeld: () => false,
      own,
      ownBase: true,
      game: 'poe2',
      gameNames: d => keepGameNames(d, NAMES)
    })
    const ours = doc.blocks.filter(b => b.type === CHANCING_TYPE && !b.disabled)
    expect(ours.map(b => b.tier)).toEqual(['chase'])
    expect(ours[0].conditions.find(c => c.key === 'BaseType')!.values).toContain('Amethyst Ring')
    expect(validateFilter(doc).filter(e => e.block.type === CHANCING_TYPE).map(e => e.message)).toEqual([])
  })
})
