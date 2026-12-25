// Market's Ctrl+Space answers in PoE 2, the parts with no app state (market.ts
// is the provider), so tests can read them.
import { findExaltPrice } from '../../market/parse'
import { isThin } from '../../market/types'
import type { PriceItem } from '../../market/types'
import { formatAmount, formatSigned } from '../../ui/format'

const WORDS = ['market', 'movers', 'watchlist']
// Words the card answers to: 3 letters of one of them or more ("mar", "watch").
export function asksForMarket (query: string): boolean {
  const q = query.trim().toLowerCase()
  return q.length >= 3 && WORDS.some(w => w.startsWith(q))
}

// A price as the Market shows it in PoE 2: exalts, divines once worth one.
export function exaltText (chaos: number, exalt: number | null, divine: number | null): string {
  if (!exalt) return divine && chaos >= divine ? `${formatAmount(chaos / divine)} div` : `${formatAmount(chaos)} c`
  const ex = chaos / exalt
  const div = divine ? divine / exalt : null
  return div && Math.abs(+formatAmount(ex)) >= div ? `${formatAmount(ex / div)} div` : `${formatAmount(ex)} ex`
}

export const pct = (v: number) => formatSigned(v * 100, x => `${x >= 10 ? Math.round(x) : x.toFixed(1)}%`)

// The day's biggest moves in exalts, from poe.ninja's line (PoE 2's comes from
// our daily record). Thin markets and prices under 5 ex are left out.
export function dayMovers (items: readonly PriceItem[], limit = 5): Array<{ item: PriceItem, change: number }> {
  const exNow = findExaltPrice(items)
  const exItem = items.find(i => i.type === 'Currency' && i.name === 'Exalted Orb' && !i.variant)
  const exThen = exItem?.d1
  // The exalt has no price from yesterday: moves in exalts can't be told.
  if (exNow && !exThen) return []
  const ratio = exNow && exThen ? exThen / exNow : 1
  // No exalt price: no floor, rather than reading 5 ex as 5 chaos.
  const min = exNow ? 5 * exNow : 0
  const out: Array<{ item: PriceItem, change: number }> = []
  for (const i of items) {
    if (i.d1 == null || !(i.d1 > 0) || i.chaos < min || isThin(i) || i === exItem) continue
    const change = (i.chaos / i.d1) * ratio - 1
    if (Math.abs(change) >= 0.005) out.push({ item: i, change })
  }
  return out.sort((a, b) => Math.abs(b.change) - Math.abs(a.change)).slice(0, limit)
}
