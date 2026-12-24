// PoE 1's ward bases (Runic Helm/Crest/Crown, Runic Gloves/Gages/Gauntlets,
// Runic Greaves/Sollerets/Sabatons) carry the ward_armour tag and roll their
// own mods: Ward, Ward and Stun Recovery, faster Ward restoration. The tier
// data had no class for them (tierClassKey returned null), so their mods got
// no tier or roll in tooltips, no tier ladder and no Craft pool.
// PoE 2 has no Ward: its gear kinds come from its own table (poe2KindOf).
import { describe, it, expect, beforeAll } from 'vitest'
import { readFileSync } from 'fs'
import { join } from 'path'
import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { fixture, parseItem } from '../helpers/game-data'
import { tierClassKey, tiersOfMods, type TierData } from '@/web/woke/ui/tooltip/mod-tiers'
import { tipTierKey } from '@/web/woke/ui/tooltip/tip-tiers'
import { ModPool, type CraftModFile } from '@/web/woke/craft/pool'
import { readCraftItem, poe1KindOf, type KindOf } from '@/web/woke/craft/item'

const DATA = join(__dirname, '../../public/data')
const tiers = JSON.parse(readFileSync(join(DATA, 'mod-tiers.json'), 'utf8')) as TierData
const craft = JSON.parse(readFileSync(join(DATA, 'craft-mods.json'), 'utf8')) as CraftModFile
const poe2File = JSON.parse(readFileSync(join(DATA, 'poe2/mod-tiers.json'), 'utf8')) as CraftModFile

// A rare Runic Crown as the game copies it (3.30 advanced copy).
const RUNIC_CROWN = [
  'Item Class: Helmets', 'Rarity: Rare', 'Doom Halo', 'Runic Crown', '--------',
  'Ward: 312 (augmented)', '--------', 'Requirements:', 'Level: 68', 'Str: 52', 'Dex: 52', 'Int: 52', '--------',
  'Item Level: 84', '--------',
  '{ Prefix Modifier "Runed" (Tier: 4) — Defences }', '+80(70-84) to Ward',
  '{ Prefix Modifier "Vigorous" (Tier: 6) — Life }', '+52(40-54) to maximum Life',
  '{ Suffix Modifier "of the Volcano" (Tier: 5) — Elemental, Fire, Resistance }', '+21(18-23)% to Fire Resistance',
  '--------', ''
].join('\n')

describe('PoE 1 ward bases', () => {
  beforeAll(async () => { Data.useGameData('poe1'); await Data.init('en') })

  it('have their own tier class: helmets, gloves and boots', () => {
    expect(tierClassKey('Helmet', { wd: [164, 189] })).toBe('Helmets_ward')
    expect(tierClassKey('Gloves', { wd: [1, 2] })).toBe('Gloves_ward')
    expect(tierClassKey('Boots', { wd: [1, 2] })).toBe('Boots_ward')
    // No ward body armour or shield exists: still none.
    expect(tierClassKey('Body Armour', { wd: [1, 2] })).toBeNull()
    // Armour bases as before.
    expect(tierClassKey('Helmet', { es: [1, 2] })).toBe('Helmets_int')
  })

  it('a PoB or character Runic Crown: its Ward, life and resistance rolls get tiers', () => {
    const key = tipTierKey(tiers, 'Runic Crown', { wd: [164, 189] })
    expect(key).toBe('Helmets_ward')
    const ward = tiersOfMods(tiers, key!, ['+80 to Ward'])[0]!
    expect(ward.gen).toBe('prefix')
    expect(ward.ranges).toEqual([[70, 84]])
    expect(tiersOfMods(tiers, key!, ['+52 to maximum Life'])[0]?.gen).toBe('prefix')
    expect(tiersOfMods(tiers, key!, ['+21% to Fire Resistance'])[0]?.gen).toBe('suffix')
    // Ward mods are ward bases' own: an Energy Shield helmet has none.
    expect(tiersOfMods(tiers, 'Helmets_int', ['+80 to Ward'])[0]).toBeNull()
    expect(tiersOfMods(tiers, key!, ['+80 to Ward', '+52 to maximum Life']).every(t => t != null)).toBe(true)
  })

  it('Craft reads a Runic Crown copy as a ward helmet with its mod pool', () => {
    const item = readCraftItem('poe1', RUNIC_CROWN, parseItem(RUNIC_CROWN), craft, poe1KindOf)
    expect(item.kind).toBe('Helmets_ward')
    const pool = new ModPool('poe1', item.kind!, craft)
    expect(pool.mods.some(m => m.family === 'BaseLocalDefences' && m.text.includes('to Ward'))).toBe(true)
    expect(pool.mods.some(m => m.text.includes('maximum Energy Shield'))).toBe(false)
  })
})

describe('PoE 2 helmets keep their own kind', () => {
  let poe2KindOf: KindOf
  beforeAll(async () => {
    Data.useGameData('poe2'); await Data.init('en')
    useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
    poe2KindOf = (await import('@/web/woke/craft/poe2/kind')).poe2KindOf
  })

  it('a PoE 2 helmet is read by its own table, never a ward class', () => {
    const text = fixture('poe2/CorruptedHelmetVaalAdvanced.txt')
    const item = readCraftItem('poe2', text, parseItem(text), poe2File, poe2KindOf)
    expect(item.kind).toBeTruthy()
    expect(item.kind).not.toMatch(/_ward$/)
    expect(Object.keys(poe2File.classes).some(k => k.endsWith('_ward'))).toBe(false)
  })
})
