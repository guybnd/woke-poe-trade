// A PoB or character item's mod lines matched to their tier and roll.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { tierClassKey, tiersOfMods } from '@/web/woke/ui/tooltip/mod-tiers'
import type { TierData } from '@/web/woke/ui/tooltip/mod-tiers'
import { Poe2ModTiers } from '@/assets/data/poe2/mod-tiers'
import { poe2TierData } from '@/web/woke/price-insight/poe2/tier-data'

const data = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/mod-tiers.json'), 'utf8')) as TierData

describe('mod tiers', () => {
  it('finds the class from category and defences', () => {
    expect(tierClassKey('Body Armour', { ar: [1, 2] })).toBe('Body_Armours_str')
    expect(tierClassKey('Gloves', { ar: [1, 2], ev: [1, 2] })).toBe('Gloves_str_dex')
    expect(tierClassKey('Belt', undefined)).toBe('Belts')
    expect(tierClassKey('Map', undefined)).toBeNull()
  })

  it('gives a belt life roll its tier and roll', () => {
    const t = tiersOfMods(data, 'Belts', ['+80 to maximum Life'])[0]!
    expect(t.gen).toBe('prefix')
    expect(t.tier).toBeGreaterThan(0)
    expect(t.roll).not.toBeNull()
    // The highest tier is T1.
    const best = tiersOfMods(data, 'Belts', ['+29% to Fire Resistance'])[0]!
    expect(best.gen).toBe('suffix')
  })

  it('gives no tier to a line no mod rolls', () => {
    expect(tiersOfMods(data, 'Belts', ['Has 1 Abyssal Socket'])[0]).toBeNull()
    expect(tiersOfMods(data, 'Belts', ['+500 to maximum Life'])[0]).toBeNull()
  })
})

describe('tiersOfMods', () => {
  it('gives a hybrid\'s two lines on the item to the hybrid, not to two mods', () => {
    const t = tiersOfMods(data, 'Boots_str_dex', ['+40 to Evasion Rating', '+24 to maximum Life', '+30% to Fire Resistance'])
    expect(t[0]?.gen).toBe('prefix')
    expect(t[1]?.gen).toBe('prefix')
    expect(t[0]?.tier).toBe(t[1]?.tier)
    expect(t[2]?.gen).toBe('suffix')
  })
})

// Affix audit (Dec 21): a line a prefix and a suffix both roll can't say which it is
// on a headerless item (PoB, Character tab), so it gets no P or S.
describe('tiersOfMods: lines both sides roll', () => {
  const poe2 = poe2TierData(new Poe2ModTiers(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/poe2/mod-tiers.json'), 'utf8'))))

  it('PoE 1 helmet Item Rarity: prefix 8-12 and suffix 11-14 are both tier 3, so T3 with no side and no range', () => {
    const [rarity] = tiersOfMods(data, 'Helmets_str', ['+12% to Item Rarity'])
    expect(rarity).toMatchObject({ tier: 3, gen: undefined, ranges: [], roll: null })
    // Only the suffix rolls 25%: a suffix.
    expect(tiersOfMods(data, 'Helmets_str', ['+25% to Item Rarity'])[0]).toMatchObject({ tier: 1, gen: 'suffix' })
  })

  it('PoE 1 Stun Recovery: hybrid or two lone mods can\'t be told apart without the copy, so no tag', () => {
    // Master read 40% / 16% as the hybrid P1; a lone-first rule read it as P7 + S5. Either can be wrong.
    expect(tiersOfMods(data, 'Body_Armours_str', ['40% increased Armour', '16% increased Stun and Block Recovery'])).toEqual([null, null])
    expect(tiersOfMods(data, 'Body_Armours_str', ['30% increased Armour', '12% increased Stun and Block Recovery'])).toEqual([null, null])
    // Stun Recovery alone is a suffix.
    expect(tiersOfMods(data, 'Body_Armours_str', ['20% increased Stun and Block Recovery'])[0]?.gen).toBe('suffix')
    // A hybrid whose halves no lone mod of the other side rolls stays one prefix.
    const boots = tiersOfMods(data, 'Boots_str_dex', ['+40 to Evasion Rating', '+24 to maximum Life'])
    expect(boots[0]?.tier).toBe(boots[1]?.tier)
  })

  it('PoE 2 ring Item Rarity: suffix T1 and prefix T2 both roll 15%, so no tag; 13% is T2 either way', () => {
    expect(tiersOfMods(poe2, 'Rings', ['15% increased Rarity of Items found'])[0]).toBeNull()
    expect(tiersOfMods(poe2, 'Rings', ['13% increased Rarity of Items found'])[0]).toMatchObject({ tier: 2, gen: undefined })
    // Amulet 18%: suffix 15-18 and prefix 16-19 are both the top tier.
    expect(tiersOfMods(poe2, 'Amulets', ['18% increased Rarity of Items found'])[0]).toMatchObject({ tier: 1, gen: undefined, ranges: [] })
    expect(tiersOfMods(poe2, 'Amulets', ['7% increased Rarity of Items found'])[0]).toMatchObject({ gen: 'suffix' })
  })

  it('PoE 2 boots Stun Threshold: hybrid prefix or lone suffix, so no tag; alone it is a suffix', () => {
    expect(tiersOfMods(poe2, 'Boots_str', ['30% increased Armour', '+50 to Stun Threshold'])).toEqual([null, null])
    expect(tiersOfMods(poe2, 'Boots_str', ['+50 to Stun Threshold'])[0]?.gen).toBe('suffix')
  })
})
