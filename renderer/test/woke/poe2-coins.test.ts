// PoE 2 draws prices with its own currency art, and marks a Greater/Perfect
// orb's tier since the game gives every tier the same art.
import { describe, it, expect, afterAll } from 'vitest'
import { existsSync } from 'fs'
import path from 'path'
import * as Data from '@/assets/data'
import { coinSrc, priceCoin } from '@/web/woke/ui/coins'
import { CURRENCY_ICONS } from '@/web/woke/ui/game-icons'
import { currencyTier } from '@/web/woke/poe2/currency-tier'

const PUBLIC = path.resolve(__dirname, '../../public')

describe('currency art per game', () => {
  afterAll(() => Data.useGameData('poe1'))

  it('keeps PoE 1 art in PoE 1', () => {
    Data.useGameData('poe1')
    expect(coinSrc('chaos')).toBe('/images/chaos.png')
    expect(coinSrc('div')).toBe('/images/divine.png')
    expect(coinSrc('ex')).toBe('/images/exa.png')
    expect(priceCoin('div')).toBe('/images/divine.png')
    expect(priceCoin('chaos')).toBe('/images/chaos.png')
    expect(CURRENCY_ICONS.chaos).toBe('/images/chaos.png')
    expect(currencyTier('Greater Chaos Orb')).toBeNull()
  })

  it('uses PoE 2 art in PoE 2, and every file ships', () => {
    Data.useGameData('poe2')
    for (const u of ['chaos', 'div', 'ex'] as const) {
      expect(coinSrc(u)).toMatch(/^\/images\/poe2\//)
      expect(existsSync(path.join(PUBLIC, coinSrc(u)))).toBe(true)
    }
    expect(CURRENCY_ICONS.divine).toBe('/images/poe2/divine.png')
    expect(CURRENCY_ICONS.exalted).toBe('/images/poe2/exa.png')
  })

  it('marks Greater and Perfect orbs that share the plain orb\'s art', async () => {
    Data.useGameData('poe2')
    await Data.init('en')
    expect(currencyTier('Chaos Orb')).toBeNull()
    expect(currencyTier('Greater Chaos Orb')).toBe(2)
    expect(currencyTier('Perfect Chaos Orb')).toBe(3)
    expect(currencyTier('Perfect Exalted Orb')).toBe(3)
    // Jeweller's Orbs have art of their own per tier: no mark.
    expect(currencyTier("Greater Jeweller's Orb")).toBeNull()
  })
})
