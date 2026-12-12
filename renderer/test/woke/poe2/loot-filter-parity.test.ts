// PoE 2 parity with PoE 1's loot filter (WOKEPOET-952, the parity table Guy
// picked on 2026-12-12): each ported rule, on real PoE 2 items.
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { LV_FLASK_SIZES2, LV_JEWELLERY_BASES2 } from '@/web/woke/loot-filter/levelling-gear'
import { LV_CURRENCY2 } from '@/web/woke/loot-filter/levelling'
import { baseInfo } from '@/web/woke/loot-filter/gear-bases'
import { NAMES, poe2, poe2Filter, setupPoe2Filter, teardownPoe2Filter, verdict } from '../../helpers/poe2-filter'

const DROPS = JSON.parse(fs.readFileSync(path.join(__dirname, '../../../public/data/poe2/base-drops.json'), 'utf8')).drops as Record<string, number>

beforeAll(setupPoe2Filter, 60000)
afterAll(teardownPoe2Filter)

const gear = (cls: string, rarity: string, name: string, mods: string[] = []) => [`Item Class: ${cls}`, `Rarity: ${rarity}`, ...(rarity === 'Rare' ? ['Grim Song'] : []), name, '--------', 'Item Level: 30', ...(mods.length ? ['--------', ...mods] : [])]
const stack = (name: string) => ['Item Class: Stackable Currency', 'Rarity: Currency', name, '--------', 'Stack Size: 1/40']

describe('levelling in PoE 2', () => {
  it('flask sizes and their drop levels are the game\'s', () => {
    for (const { sizes } of LV_FLASK_SIZES2) for (const [base, level] of sizes) expect([base, DROPS[base]]).toEqual([base, level])
  })
  it('the newest flask size shows loud, the one before it normal, older ones hide', () => {
    const doc = poe2Filter('3-STRICT')
    const at = (name: string, area: number) => verdict(doc, gear('Mana Flasks', 'Normal', name), area)
    // Area 5: Medium (4) is the newest size.
    expect(at('Medium Mana Flask', 5)).toMatchObject({ visibility: 'Show', type: 'woke->levelling', tier: 's3' })
    // Area 12: Greater (10) is newest, Medium the one before it.
    expect(at('Medium Mana Flask', 12)).toMatchObject({ visibility: 'Show', tier: 's2' })
    // Area 20: two newer sizes (Greater, Grand) drop: Medium hides.
    expect(at('Medium Mana Flask', 20)).toMatchObject({ visibility: 'Hide', type: 'woke->levelling' })
    expect(at('Grand Mana Flask', 20)).toMatchObject({ visibility: 'Show', tier: 's3' })
  })
  it('boots with movement speed show louder', () => {
    const doc = poe2Filter('3-STRICT')
    const v = verdict(doc, gear('Boots', 'Magic', "Sprinter's Iron Greaves", [`{ Prefix Modifier "Sprinter's" (Tier: 5) — Speed }`, '15% increased Movement Speed']), 20)
    expect(v).toMatchObject({ visibility: 'Show', type: 'woke->levelling', tier: 's3' })
    expect(v.note).toContain('movement speed')
  })
  it('useful jewellery bases are PoE 2 bases and show until the end of the campaign', () => {
    for (const b of LV_JEWELLERY_BASES2) expect(NAMES.bases.has(b), b).toBe(true)
    const doc = poe2Filter('3-STRICT')
    expect(verdict(doc, gear('Rings', 'Normal', 'Sapphire Ring'), 50)).toMatchObject({ visibility: 'Show', type: 'woke->levelling' })
  })
  it('armour in other defences hides once you pick your own (caster: energy shield)', () => {
    expect(baseInfo('Pathfinder Coat')).toMatchObject({ cls: 'Body Armours', defence: 'EV', dropLevel: DROPS['Pathfinder Coat'] })
    const doc = poe2Filter('3-STRICT', p => { p.weapons.archetype = 'caster' })
    // An evasion coat after Act 1: hidden; an energy shield robe: shown.
    expect(verdict(doc, gear('Body Armours', 'Normal', 'Pathfinder Coat'), 25)).toMatchObject({ visibility: 'Hide', type: 'woke->levelling' })
    const es = poe2.items.find(i => (i as { armour?: { es?: unknown, ar?: unknown, ev?: unknown } }).armour?.es && !(i as { armour?: { ar?: unknown, ev?: unknown } }).armour?.ar && !(i as { armour?: { ev?: unknown } }).armour?.ev && i.craftable?.category === 'Body Armour' && (DROPS[i.name] ?? 99) <= 25 && (DROPS[i.name] ?? 0) >= 22)
    if (es) expect(verdict(doc, gear('Body Armours', 'Normal', es.name), 25).visibility).toBe('Show')
  })
  it('levelling currency is PoE 2\'s, and a Scroll of Wisdom goes by its price', () => {
    for (const c of LV_CURRENCY2) expect(NAMES.bases.has(c.name), c.name).toBe(true)
    const doc = poe2Filter('3-STRICT')
    expect(verdict(doc, stack('Orb of Augmentation'), 10).note).toMatch(/levelling/)
    const wis = verdict(doc, stack('Scroll of Wisdom'), 10)
    expect(wis.note).not.toMatch(/levelling/)
    expect(wis.tier).toBe('s1')
  })
})
