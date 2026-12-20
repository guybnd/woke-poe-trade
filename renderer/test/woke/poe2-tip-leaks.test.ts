// PoE 2 must never read PoE 1's text or tables by a shared name: item tooltip
// mod tiers (Character tab items) and the "price varies" uniques list.
import { describe, it, expect, beforeAll, afterAll, vi } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import * as Data from '@/assets/data'

const { loadModTiers, loadPoe2TierData } = vi.hoisted(() => ({
  loadModTiers: vi.fn(async () => { throw new Error('PoE 1 tier table read') }),
  loadPoe2TierData: vi.fn(async () => null)
}))
vi.mock('@/web/woke/ui/tooltip/mod-tiers', async (orig) => ({ ...(await orig<object>()), loadModTiers }))
vi.mock('@/web/woke/price-insight/poe2/tier-data', async (orig) => ({ ...(await orig<object>()), loadPoe2TierData }))

/* eslint-disable import-x/first */
import { Poe2ModTiers, type Poe2ModTierFile } from '@/assets/data/poe2/mod-tiers'
import { poe2TierData } from '@/web/woke/price-insight/poe2/tier-data'
import { tiersOfMods } from '@/web/woke/ui/tooltip/mod-tiers'
import { loadTipTiers, tipTierKey } from '@/web/woke/ui/tooltip/tip-tiers'
import { VARIABLE_ITEMS } from '@/web/woke/shared/unid-prices'
import { VARIABLE_UNIQUE_NAMES_POE2 } from '@/web/woke/shared/variable-uniques-poe2'
/* eslint-enable import-x/first */

describe('PoE 2 tooltips read PoE 2 data only', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
  })
  afterAll(() => { Data.useGameData('poe1') })

  it('an item tooltip loads PoE 2 mod tiers, never PoE 1\'s', async () => {
    await loadTipTiers()
    expect(loadPoe2TierData).toHaveBeenCalled()
    expect(loadModTiers).not.toHaveBeenCalled()
  })

  it('a PoE 2 ring is tiered from the PoE 2 table', () => {
    const file = JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/mod-tiers.json'), 'utf8')) as Poe2ModTierFile
    const data = poe2TierData(new Poe2ModTiers(file))
    const key = tipTierKey(data, 'Amethyst Ring', undefined)
    expect(key).toBe('Rings')
    const [life] = tiersOfMods(data, key!, ['+50 to maximum Life'])
    expect(life).not.toBeNull()
    // A magic ring (no base on Character tab items) finds its base in its name.
    expect(tipTierKey(data, '', undefined, 'Glowing Amethyst Ring of the Whale')).toBe('Rings')
  })

  it('"price varies" uses PoE 2\'s list: Spinehail and The Devouring Diadem roll nothing hidden there', () => {
    for (const name of ['Spinehail', 'The Devouring Diadem', "Yriel's Fostering", 'Glimpse of Chaos']) expect(VARIABLE_ITEMS.has(name), name).toBe(false)
    for (const name of ['Megalomaniac', 'Mageblood', 'Morior Invictus', 'Heroic Tragedy', 'Voices']) expect(VARIABLE_ITEMS.has(name), name).toBe(true)
  })

  it('holds every PoE 2 unique with a <random> roll or a seed, spelled as the data does', () => {
    const uniques = (JSON.parse(readFileSync(join(__dirname, '../../public/data/poe2/uniques.json'), 'utf8')) as { uniques: Record<string, { explicit?: string[], implicit?: string[], removed?: boolean }> }).uniques
    const rolled = Object.entries(uniques).filter(([, u]) => !u.removed &&
      [...(u.explicit ?? []), ...(u.implicit ?? [])].some(l => /<[^>]*random/i.test(l) || /\((?:[A-Z][a-z]+-){2,}[A-Z][a-z]+\)/.test(l))).map(([n]) => n)
    expect(rolled.filter(n => !VARIABLE_UNIQUE_NAMES_POE2.includes(n))).toEqual([])
    expect(VARIABLE_UNIQUE_NAMES_POE2.filter(n => !(n in uniques))).toEqual([])
  })
})

describe('PoE 1 keeps its own list', () => {
  it('Spinehail varies in PoE 1, Mageblood does not', () => {
    Data.useGameData('poe1')
    expect(VARIABLE_ITEMS.has('Spinehail')).toBe(true)
    expect(VARIABLE_ITEMS.has('Mageblood')).toBe(false)
  })
})
