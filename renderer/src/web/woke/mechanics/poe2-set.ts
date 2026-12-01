// Swaps League mechanics to PoE 2's list (poe2/mechanics.ts, its own chunk)
// when the app plays PoE 2. Until it has loaded the list is empty, so PoE 1's
// mechanics never show in PoE 2.
import { shallowRef } from 'vue'
import { activeGame } from '../game'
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
