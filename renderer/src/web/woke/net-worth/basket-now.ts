// The basket's move (basket.ts) from the app's own saved price snapshots:
// the longest window, 24 hours down to 3, that the snapshots cover at both
// ends. PoE 1 only: Net worth's inflation is PoE 1's, and the basket's orbs
// are PoE 1 currencies, so in PoE 2 nothing is read.
import { savedPriceSeries } from '../market/db'
import { activeGame } from '../game'
import { BASKET, BASKET_CATEGORY, DIVINE, basketMove } from './basket'
import type { BasketMove } from './basket'

const HOUR = 3_600_000
export const BASKET_SPANS = [{ ms: 24 * HOUR, label: '24h' }, { ms: 12 * HOUR, label: '12h' }, { ms: 6 * HOUR, label: '6h' }, { ms: 3 * HOUR, label: '3h' }]

type Read = typeof savedPriceSeries

export async function loadBasket (league: string, read: Read = savedPriceSeries): Promise<(BasketMove & { span: string }) | null> {
  if (activeGame.value === 'poe2') return null
  for (const span of BASKET_SPANS) {
    const got = await read(league, BASKET_CATEGORY, span.ms, [...BASKET, DIVINE], 2, 5000).catch(() => null)
    if (!got || got.times.length < 2) continue
    const end = got.times.length - 1
    const at = (i: number) => Object.fromEntries(Object.entries(got.rows).map(([key, line]) => [key.slice(0, key.indexOf('\u0000')), line[i]]))
    const m = basketMove(at(0), at(end))
    if (m) return { ...m, span: span.label }
  }
  return null
}
