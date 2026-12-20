// An unrevealed mod (PoE 2's desecrated "Desecrated Suffix", PoE 1's "Veiled
// Prefix") with no name in its header, or PoE 2's header with "Unrevealed " in
// front, reads without failing and keeps its side (affix audit, Dec 21). No real
// copy of either header yet: built from real items.
import { describe, it, expect, beforeAll, afterAll } from 'vitest'
import * as Data from '@/assets/data'
import { fixture, parseItem } from '../../helpers/game-data'
import { useGameReader } from '@/parser/Parser'
import { POE2_READER } from '@/parser/poe2/steps'
import { ModifierType } from '@/parser/modifiers'
import { affixSlots } from '@/web/price-check/filters/create-stat-filters'

const RING = fixture('poe2/RareRingResLife.txt')
const COLD = '{ Suffix Modifier "of the Ice" (Tier: 2) — Elemental, Cold, Resistance }\n+34(31-35)% to Cold Resistance'

describe('PoE 2: an unrevealed desecrated mod', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    useGameReader(POE2_READER)
  })
  afterAll(async () => {
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  })

  for (const header of ['{ Unrevealed Desecrated Suffix Modifier }', '{ Desecrated Suffix Modifier }', '{ Unrevealed Desecrated Suffix Modifier "of the Abyss" }']) {
    it(`${header} reads as a suffix`, () => {
      expect(RING).toContain(COLD)
      const item = parseItem(RING.replace(COLD, `${header}\nDesecrated Suffix`))
      const mod = item.newMods.find(m => m.info.type === ModifierType.Veiled)!
      expect(mod.info).toMatchObject({ generation: 'suffix', origin: 'desecrated' })
      expect(item.isDesecrated).toBe(true)
      expect(affixSlots(item)).toEqual({ prefix: { used: 2, max: 3, open: 1 }, suffix: { used: 3, max: 3, open: 0 } })
    })
  }
})

describe('PoE 1: a veiled mod with no name', () => {
  beforeAll(async () => {
    Data.useGameData('poe1')
    await Data.init('en')
  })

  it('reads as a veiled prefix, and the named one still finds its stat', () => {
    const text = fixture('items/rare-ring.txt')
    const life = '{ Prefix Modifier "Rotund" (Tier: 3) — Life }\n+64(60-69) to maximum Life'
    expect(text).toContain(life)
    const item = parseItem(text.replace(life, '{ Prefix Modifier }\nVeiled Prefix'))
    const mod = item.newMods.find(m => m.info.type === ModifierType.Veiled)!
    expect(mod.info.generation).toBe('prefix')
    expect(mod.stats).toEqual([])
    expect(item.unknownModifiers).toEqual([])
    expect(affixSlots(item)!.prefix.used).toBe(2)
  })
})
