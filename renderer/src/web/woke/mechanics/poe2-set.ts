// Swaps League mechanics to PoE 2's list (poe2/mechanics.ts, its own chunk)
// when the app plays PoE 2. Until it has loaded the list is empty, so PoE 1's
// mechanics never show in PoE 2.
import { computed, shallowRef } from 'vue'
import { activeGame } from '../game'
import { usePoeninja } from '@/web/background/Prices'
import { lastWokePrices, wokeStandInLeague, wokeStandIns } from '../market/hook'
import { parseDenseChunks } from '../market/parse'
import type { DenseChunk } from '../market/parse'
import type { PriceItem } from '../market/types'
import type { MechanicsWidget } from './widget'
import { gameMechanics } from './data'
import { GUIDE } from './guide'
import type { MechanicGuide } from './guide'
import { setNpcMechanics } from './zone'

export const gameGuide = shallowRef<Record<string, MechanicGuide>>(GUIDE)
export const isPoe2Mechanics = () => activeGame.value === 'poe2'

// Null in PoE 1, whose list is always there; in PoE 2, settles once its list is in.
let loading: Promise<void> | null = null
export function useGameMechanics (): Promise<void> | null {
  if (loading || !isPoe2Mechanics()) return loading
  gameMechanics.value = []
  loading = import('./poe2/mechanics').then((m) => {
    setNpcMechanics(m.POE2_NPC_MECHANIC)
    gameGuide.value = m.POE2_GUIDE
    gameMechanics.value = m.POE2_MECHANICS
  }).catch((e) => { loading = null; console.warn('[mechanics] PoE 2 list did not load', e) })
  return loading
}

// The mechanics hidden from the list, per game.
export function hiddenOf (cfg: MechanicsWidget): string[] {
  return isPoe2Mechanics() ? (cfg.poe2Hidden ?? []) : cfg.hidden
}
export function setHidden (cfg: MechanicsWidget, list: string[]): void {
  if (isPoe2Mechanics()) cfg.poe2Hidden = list
  else cfg.hidden = list
}

// PoE 2's prices: the market's price index is PoE 1's, so read the loaded
// poe.ninja prices (as PoE 2's Market and Ctrl+Space do). Follows each load.
// A new league's first week adds the day-one stand-ins for what poe.ninja
// doesn't price yet (background/poe2/day1.ts), marked day1 and never thin:
// the rows say they're estimates instead.
let parsed: { chunks: DenseChunk[] | null, est: DenseChunk[], items: PriceItem[] } | null = null
export function poe2PriceItems (): PriceItem[] {
  // A stand-ins-only load (a league's first hours) doesn't replace the last
  // live load, which may be another league's: those rows aren't this league's.
  const last = lastWokePrices()
  const league = wokeStandInLeague()
  const chunks = last && (league == null || last.leagueId === league) ? last.chunks : null
  const est = wokeStandIns()
  if (!chunks && !est.length) return []
  if (parsed?.chunks !== chunks || parsed.est !== est) {
    const live = chunks ? parseDenseChunks(chunks) : []
    const priced = new Set(live.map(i => `${i.name}|${i.variant}`))
    const stood = parseDenseChunks(est)
      // By name: a stand-in can sit in another category than poe.ninja's row.
      .filter(i => !priced.has(`${i.name}|${i.variant}`))
      .map(i => ({ ...i, gaps: 0, held: undefined, day1: true }))
    parsed = { chunks, est, items: [...live, ...stood] }
  }
  return parsed.items
}
export function usePoe2PriceItems () {
  const ninja = usePoeninja()
  // Reads updatedAt so it recomputes on each price load.
  return computed(() => ninja.updatedAt.value === undefined ? [] : poe2PriceItems())
}
