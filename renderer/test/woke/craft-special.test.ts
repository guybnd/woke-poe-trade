// PoE 2's special corruption currencies and uniques: Vaal Cultivation Orb,
// Orbs of Sacrifice, Headhunter and Strugglescream, from the poe2db data in
// public/data/poe2/corruption-special.json. PoE 1 keeps none of them.
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, matchMods, enchantLines, poe1KindOf, type KindOf } from '@/web/woke/craft/item'
import { POE1_ACTIONS, POE2_ACTIONS } from '@/web/woke/craft/actions'
import { press, simItemOf, corruptOutcomes, corruptShape, type SimItem } from '@/web/woke/craft/sim'
import { outcomeOf } from '@/web/woke/craft/engine'
import { upgradeOf, cultivate, type SpecialData } from '@/web/woke/craft/special'

const DATA = join(__dirname, '../../public/data')
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const special = JSON.parse(readFileSync(join(DATA, 'poe2/corruption-special.json'), 'utf8')) as SpecialData

function seeded (seed: number) {
  let s = (seed * 48271 + 11) % 2147483647 || 1
  return () => { s = (s * 16807) % 2147483647; return (s - 1) / 2147483646 }
}
const act = (id: string) => POE2_ACTIONS.find(a => a.id === id)!
let poe2KindOf: KindOf

function load (name: string, game: 'poe1' | 'poe2' = 'poe2') {
  const text = fixture(name)
  const file = game === 'poe2' ? poe2File : poe1File
  const raw = readCraftItem(game, text, parseItem(text), file, game === 'poe2' ? poe2KindOf : poe1KindOf)
  const pool = new ModPool(game, raw.kind ?? '', file)
  return { item: simItemOf(matchMods(raw, pool), 0, []), pool }
}

// A corrupted Vaal unique, as a copy would give it.
const soulTether = (): SimItem => ({
  game: 'poe2',
  name: 'Soul Tether',
  base: 'Long Belt',
  itemClass: 'Belts',
  rarity: 'unique',
  itemLevel: 80,
  corrupted: true,
  mirrored: false,
  fractured: false,
  quality: 0,
  kind: null,
  mods: ['+(60-80) to maximum Life', '(20-30)% increased Life Recovery rate', '+(10-20)% to all Elemental Resistances'].map(l => ({ gen: 'prefix' as const, name: '', lines: [l], tags: [], fractured: false, crafted: false, desecrated: false, unrevealed: false, unique: true })),
  runes: [],
  runeLines: [],
  sockets: 0,
  enchant: null
})

describe('PoE 2 special corruptions', () => {
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('the data has the 48 Vaal uniques, the upgrades and Headhunter\'s five', () => {
    expect(Object.keys(special.cultivation).length).toBe(48)
    expect(special.cultivation['Soul Tether']).toContain('Life Regeneration is applied to Energy Shield instead')
    expect(special.upgrades.length).toBe(190)
    expect(special.headhunter).toHaveLength(5)
  })

  it('a Vaal Cultivation Orb replaces 1 or 2 of a Vaal unique\'s mods from its own pool', () => {
    const item = soulTether()
    const own = special.cultivation['Soul Tether']
    for (let s = 1; s < 30; s++) {
      const r = cultivate(item, special, seeded(s))
      const changed = r.item.mods.filter(m => !item.mods.includes(m))
      expect(changed.length).toBeGreaterThanOrEqual(1)
      expect(changed.length).toBeLessThanOrEqual(2)
      expect(r.item.mods).toHaveLength(3)
      // A pool line "(10-15)% X" rolled is "13(10-15)% X": both read "#% X".
      const range = /\(-?[\d.]+--?[\d.]+\)/g
      const pooled = (l: string) => l.replace(range, '#').replace(/-?\d+(?:\.\d+)?/g, '#')
      const rolled = (l: string) => l.replace(range, '').replace(/-?\d+(?:\.\d+)?/g, '#')
      for (const m of changed) expect(own.map(t => pooled(t.split('\n')[0])), m.lines[0]).toContain(rolled(m.lines[0]))
    }
  })

  it('a Vaal Cultivation Orb takes only a corrupted unique, and replaces a non-Vaal one', () => {
    const { item, pool } = load('poe2/UniqueItem.txt')
    expect(outcomeOf(item, pool, act('cultivate')).ok).toBe(false)
    const corrupted = { ...item, corrupted: true }
    expect(outcomeOf(corrupted, pool, act('cultivate')).ok).toBe(true)
    const r = press(corrupted, pool, act('cultivate'), [], seeded(2), { game: 'poe2', special })!
    expect(r.item.destroyed).toBe('Replaced')
  })

  it('an Orb of Sacrifice upgrades the enchantment and removes a modifier, on its own classes only', () => {
    const { item, pool } = load('poe2/RareRingResLife.txt')
    const ring: SimItem = { ...item, corrupted: true, enchant: '(10-15)% increased Rarity of Items found' }
    expect(outcomeOf(ring, pool, act('sacrifice-kopec')).ok).toBe(false)
    const bare: SimItem = { ...ring, enchant: null }
    expect(outcomeOf(bare, pool, act('sacrifice-kamasa')).ok).toBe(false)
    expect(outcomeOf(ring, pool, act('sacrifice-kamasa')).ok).toBe(true)
    const up = upgradeOf(special, ring.enchant!, 'Rings')
    expect(up).toMatch(/increased Rarity of Items found$/)
    expect(up).not.toBe(ring.enchant)
    const r = press(ring, pool, act('sacrifice-kamasa'), [], seeded(4), { game: 'poe2', special })!
    expect(r.item.mods.length).toBe(ring.mods.length - 1)
    expect(r.item.enchant).toMatch(/increased Rarity of Items found$/)
  })

  it('"an additional Arrow" upgrades to "2 additional Arrows"', () => {
    expect(upgradeOf(special, 'Bow Attacks fire an additional Arrow', 'Bows')).toBe('Bow Attacks fire 2 additional Arrows')
  })

  it('Headhunter\'s Vaal Orb can give one of its five enchantments; Strugglescream can become a rare', () => {
    const hh = corruptOutcomes('poe2', ['x'], corruptShape('Belts', 'unique', false, 'Headhunter', special))
    expect(hh.find(o => o.id === 'headhunter')?.list).toHaveLength(5)
    const ss = corruptOutcomes('poe2', ['x'], corruptShape('Amulets', 'unique', false, 'Strugglescream', special)).map(o => o.id)
    expect(ss).toContain('to-rare')
    expect(corruptOutcomes('poe2', ['x'], corruptShape('Belts', 'unique', false, 'Soul Tether', special)).map(o => o.id)).not.toContain('headhunter')
  })

  it('a corrupted copy\'s enchantments are read, an anointment is not', () => {
    expect(enchantLines(fixture('poe2/ItemAllTheModifierTypes.txt'))).toEqual(['45% increased Elemental Damage with Attacks'])
    expect(enchantLines('Allocates Cooked (enchant)\n+5 to Strength (enchant)\n+1 to Level (enchant)')).toEqual(['+5 to Strength', '+1 to Level'])
  })
})

describe('PoE 1 has none of them', () => {
  it('no Cultivation or Sacrifice orbs', () => {
    expect(POE1_ACTIONS.some(a => a.op === 'cultivate' || a.op === 'sacrifice')).toBe(false)
    expect(corruptOutcomes('poe1', [], corruptShape('Belts', 'unique', false, 'Headhunter', special)).map(o => o.id)).not.toContain('headhunter')
  })
})
