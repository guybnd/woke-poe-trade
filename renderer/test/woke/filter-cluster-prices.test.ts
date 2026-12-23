// Cluster jewel prices as poe.ninja lists them, and their saved settings.
import { describe, it, expect } from 'vitest'
import { normalizeClusterPrices, readClusterLines } from '@/web/woke/loot-filter/cluster-prices'
import type { NinjaClusterLine } from '@/web/woke/loot-filter/cluster-prices'

const line = (name: string, base: string, passives: number, ilvl: number, chaos: number, listingCount = 50): NinjaClusterLine =>
  ({ name, baseType: `${base} Cluster Jewel`, variant: `${passives} passives`, levelRequired: ilvl, chaosValue: chaos, listingCount })

const LINES: NinjaClusterLine[] = [
  line('Minions deal 10% increased Damage', 'Large', 12, 84, 400),
  line('12% increased Fire Damage', 'Large', 12, 84, 40),
  line('Wand Attacks deal 12% increased Damage with Hits and Ailments', 'Large', 12, 84, 3),
  line('12% increased Cold Damage', 'Large', 12, 84, 900, 2),
  line('Staff Attacks deal 12% increased Damage with Hits and Ailments, Mace or Sceptre Attacks deal 12% increased Damage with Hits and Ailments', 'Large', 8, 84, 30),
  line('Minions deal 10% increased Damage', 'Large', 8, 68, 120),
  line('6% increased Mana Reservation Efficiency of Skills', 'Small', 3, 84, 200),
  line('Not an enchant at all', 'Large', 12, 84, 9999)
]
const PRICES = readClusterLines(LINES)

describe('reading poe.ninja', () => {
  it('names each line by the passive type the filter uses', () => {
    expect(PRICES.map(p => `${p.size} ${p.passives} ${p.ilvl} ${p.node}`)).toEqual([
      'Large 12 84 Minion Damage', 'Large 12 84 Fire Damage', 'Large 12 84 Wand Damage', 'Large 12 84 Cold Damage',
      'Large 8 84 Mace and Staff Damage', 'Large 8 68 Minion Damage', 'Small 3 84 Reservation Efficiency'
    ])
  })
})

describe('settings', () => {
  it('keeps good at or under top and drops unknown pins', () => {
    expect(normalizeClusterPrices({ on: false, top: 50, good: 80, pins: { 'Large|Minion Damage': 'top', 'Huge|X': 'top', 'Small|Life': 'maybe', 'Large|Made Up" Hide': 'top' } }))
      .toEqual({ on: false, top: 50, good: 50, pins: { 'Large|Minion Damage': 'top' } })
    expect(normalizeClusterPrices(undefined).on).toBe(true)
  })
})
