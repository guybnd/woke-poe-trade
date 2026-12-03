// The basket's move (basket.ts) from the app's own saved price snapshots: the
// newest one against the nearest one at or before 24 hours earlier (21, 18,
// ... 3 hours when the snapshots don't reach back that far). The span shown is
// the real gap between the two ("21h"), since snapshots aren't taken on the
// hour and the app may have been closed. PoE 1 only: Net worth's inflation
// is PoE 1's, and the basket's orbs are PoE 1 currencies, so in PoE 2
// nothing is read.
import { latestSnapshots, snapshotAtOrBefore } from '../market/db'
import { activeGame } from '../game'
import { BASKET_CATEGORY, basketMove } from './basket'
import type { BasketMove } from './basket'

const HOUR = 3_600_000
// Where the start is looked for, longest first, 3 hours apart. A miss is
// cheap: main finds no file name at or before it and reads nothing.
export const BASKET_BACK_MS = [24, 21, 18, 15, 12, 9, 6, 3].map(h => h * HOUR)
// Under 2 hours apart the move is mostly poe.ninja's noise.
const MIN_GAP_MS = 2 * HOUR

interface Snap { ts: number, items: ReadonlyArray<{ type: string, name: string, variant?: string, chaos: number }> }
export interface BasketRead {
  latest: (league: string) => Promise<Snap | null>
  atOrBefore: (league: string, ts: number) => Promise<Snap | null>
}

const READ: BasketRead = {
  latest: async (league) => (await latestSnapshots(league, 1))[0] ?? null,
  atOrBefore: snapshotAtOrBefore
}

// "21h", or "2d 3h" past two days.
export function gapLabel (ms: number): string {
  const h = Math.round(ms / HOUR)
  if (h < 48) return `${h}h`
  const d = Math.floor(h / 24)
  return h % 24 ? `${d}d ${h % 24}h` : `${d}d`
}

const pricesOf = (s: Snap) => {
  const out: Record<string, number> = {}
  for (const it of s.items) if (it.type === BASKET_CATEGORY && !it.variant) out[it.name] = it.chaos
  return out
}

// Null without snapshots far enough apart. A failed or timed-out read is
// thrown, not taken for "no snapshots": a shorter window would then hide it.
export async function loadBasket (league: string, read: BasketRead = READ): Promise<(BasketMove & { span: string }) | null> {
  if (activeGame.value === 'poe2') return null
  const end = await read.latest(league)
  if (!end) return null
  for (const back of BASKET_BACK_MS) {
    const start = await read.atOrBefore(league, end.ts - back)
    if (!start) continue
    if (end.ts - start.ts < MIN_GAP_MS) return null
    const m = basketMove(pricesOf(start), pricesOf(end))
    return m ? { ...m, span: gapLabel(end.ts - start.ts) } : null
  }
  return null
}
