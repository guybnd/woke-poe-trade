// The currency art prices are drawn with: chaos, divine and exalt. PoE 2 has
// its own art for each (images/poe2/); PoE 1 keeps images/*.png untouched.
import { isPoe2Data } from '@/assets/data'

export type CoinUnit = 'chaos' | 'div' | 'ex'

const FILE: Record<CoinUnit, string> = { chaos: 'chaos.png', div: 'divine.png', ex: 'exa.png' }

export function coinSrc (unit: CoinUnit): string {
  return (isPoe2Data() ? '/images/poe2/' : '/images/') + FILE[unit]
}

// A price's own currency ('div', PoE 2's 'ex', or anything else, which is chaos).
export function priceCoin (currency: string): string {
  return coinSrc(currency === 'div' ? 'div' : currency === 'ex' ? 'ex' : 'chaos')
}
