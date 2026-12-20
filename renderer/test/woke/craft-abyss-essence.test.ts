// PoE 2's Essence of the Abyss adds a prefix OR a suffix: the game's
// EssenceMods row has two outcome mods (EssenceAbyssPrefix, EssenceAbyssSuffix,
// weights 50/50), so mod-tiers.json has two rows per kind. Craft holds it as
// one essence with both sides. PoE 1 essences each add one side.
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import { ModPool, sidesOf, type CraftMod, type CraftModFile, type EssenceMod, type Gen } from '@/web/woke/craft/pool'
import type { CraftItem, ItemMod } from '@/web/woke/craft/item'
import { POE2_OMENS, type CraftAction } from '@/web/woke/craft/actions'
import { essenceOutcome } from '@/web/woke/craft/engine'
import { pressEssence, rolledMod, simItemOf } from '@/web/woke/craft/sim'
import { essenceRowOpen, essencesForRow, modRows } from '@/web/woke/craft/rows'

const DATA = join(__dirname, '../../public/data')
const poe1File = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile
const ESSENCE = (e: EssenceMod): CraftAction => ({ id: 'essence', name: e.essence, game: 'poe2', group: 'other', takes: ['normal', 'magic', 'rare'], op: 'essence', text: '' })
const MARK = 'Mark of the Abyssal Lord'

function seeded (seed: number) {
  let s = (seed * 48271 + 11) % 2147483647 || 1
  return () => { s = (s * 16807) % 2147483647; return (s - 1) / 2147483646 }
}
function pick (pool: ModPool, gen: Gen, n: number): CraftMod[] {
  const taken = new Set<string>()
  const out: CraftMod[] = []
  for (const m of pool.mods) {
    if (out.length >= n) break
    if (m.gen !== gen || m.level > 84 || m.family.split('+').some(f => taken.has(f))) continue
    out.push(m)
    m.family.split('+').forEach(f => taken.add(f))
  }
  return out
}
function rare (pool: ModPool, p: number, s: number): CraftItem {
  const mods: ItemMod[] = [...pick(pool, 'prefix', p), ...pick(pool, 'suffix', s)].map(m => rolledMod(m, () => 0.5))
  return { game: 'poe2', name: 'Test', base: 'Test', itemClass: 'Rings', rarity: 'rare', itemLevel: 84, corrupted: false, mirrored: false, fractured: false, quality: 0, mods, kind: 'Rings' }
}

describe('PoE 2 Essence of the Abyss', () => {
  const pool = new ModPool('poe2', 'Rings', poe2File)
  const abyss = () => pool.essences.filter(e => e.essence === 'Essence of the Abyss')

  it('is one essence with both sides (the file has a prefix row and a suffix row)', () => {
    expect(abyss().length).toBe(1)
    expect(sidesOf(abyss()[0])).toEqual(['prefix', 'suffix'])
    expect(abyss()[0].text).toBe(MARK)
    // Every other essence on a ring adds one side.
    expect(pool.essences.filter(e => e.essence !== 'Essence of the Abyss').every(e => sidesOf(e).length === 1)).toBe(true)
  })

  it('its mod is listed under Prefixes and Suffixes, each row picking it', () => {
    const item = rare(pool, 0, 0)
    for (const side of ['prefix', 'suffix'] as const) {
      const row = modRows(item, pool, side, null, null).find(r => r.text === MARK)!
      expect(row.state).toBe('special')
      expect(essencesForRow(row.key, pool).map(e => e.essence)).toEqual(['Essence of the Abyss'])
    }
  })

  it('on a full rare every mod can go (either side then has room); the text says prefix or suffix', () => {
    const item = rare(pool, 3, 3)
    const out = essenceOutcome(item, pool, abyss()[0], ESSENCE(abyss()[0]))
    expect(out.ok).toBe(true)
    expect(out.removes.length).toBe(6)
    expect(out.notes).toContain(`Adds a prefix or a suffix (${MARK}).`)
    const row = modRows(item, pool, 'suffix', null, null).find(r => r.text === MARK)!
    expect(essenceRowOpen(item, pool, row.key)).toBe(true)
  })

  it('Sinistral Crystallisation removes only a prefix, and the mark then lands as a prefix', () => {
    const sin = POE2_OMENS.find(o => o.name === 'Omen of Sinistral Crystallisation')!
    const item = simItemOf(rare(pool, 3, 3), 0, [])
    const out = essenceOutcome(item, pool, abyss()[0], ESSENCE(abyss()[0]), [sin])
    expect(out.removes.length).toBe(3)
    expect(out.removes.every(r => r.mod.gen === 'prefix')).toBe(true)
    for (let s = 1; s <= 20; s++) {
      const r = pressEssence(item, pool, abyss()[0], ESSENCE(abyss()[0]), [sin], seeded(s))!
      const mark = r.item.mods.find(m => m.lines.join() === MARK)!
      expect(mark.gen).toBe('prefix')
    }
  })

  it('the press adds it on a side with room: both sides when both have room, never past the limit', () => {
    const item = simItemOf(rare(pool, 3, 2), 0, [])
    const sides = new Set<Gen>()
    for (let s = 1; s <= 60; s++) {
      const r = pressEssence(item, pool, abyss()[0], ESSENCE(abyss()[0]), [], seeded(s))!
      const mark = r.item.mods.find(m => m.lines.join() === MARK)!
      sides.add(mark.gen)
      for (const g of ['prefix', 'suffix'] as const) expect(r.item.mods.filter(m => m.gen === g).length).toBeLessThanOrEqual(3)
    }
    expect([...sides].sort()).toEqual(['prefix', 'suffix'])
  })
})

describe('PoE 1 essences', () => {
  it('each adds one side, as before', () => {
    for (const kind of Object.keys(poe1File.classes)) {
      const pool = new ModPool('poe1', kind, poe1File)
      expect(pool.essences.every(e => !e.sides && sidesOf(e).length === 1)).toBe(true)
    }
  })
})
