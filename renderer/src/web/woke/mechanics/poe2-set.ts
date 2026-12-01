// Swaps League mechanics to PoE 2's list (poe2/mechanics.ts, its own chunk)
// when the app plays PoE 2. Until it has loaded the list is empty, so PoE 1's
// mechanics never show in PoE 2.
import { computed, shallowRef } from 'vue'
import { activeGame } from '../game'
import { usePoeninja } from '@/web/background/Prices'
import { lastWokePrices } from '../market/hook'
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

let started = false
export function useGameMechanics (): void {
  if (started || !isPoe2Mechanics()) return
  started = true
  gameMechanics.value = []
  import('./poe2/mechanics').then((m) => {
    setNpcMechanics(m.POE2_NPC_MECHANIC)
    gameGuide.value = m.POE2_GUIDE
    gameMechanics.value = m.POE2_MECHANICS
  }).catch((e) => { started = false; console.warn('[mechanics] PoE 2 list did not load', e) })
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
let parsed: { chunks: DenseChunk[], items: PriceItem[] } | null = null
export function poe2PriceItems (): PriceItem[] {
  const last = lastWokePrices()
  if (!last) return []
  if (parsed?.chunks !== last.chunks) parsed = { chunks: last.chunks, items: parseDenseChunks(last.chunks) }
  return parsed.items
}
export function usePoe2PriceItems () {
  const ninja = usePoeninja()
  // Reads updatedAt so it recomputes on each price load.
  return computed(() => ninja.updatedAt.value === undefined ? [] : poe2PriceItems())
}
