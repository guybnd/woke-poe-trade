// Which game the overlay is for this start (main/src/woke/game.ts picks it).
// In PoE 2, only the tools that work there are listed: the rest leave every
// list (rail, dock, Ctrl+Space, Settings, presets) and their windows aren't
// mounted, with their settings kept for PoE 1.
import { shallowRef } from 'vue'
import { Host } from '@/web/background/IPC'
import { hostRequest } from './shared/host'
import { limitModules } from './modules'
import { useGameData } from '@/assets/data'

export type Game = 'poe1' | 'poe2'
export type GameChoice = 'auto' | Game

export const activeGame = shallowRef<Game>('poe1')
export const gameChoice = shallowRef<GameChoice>('poe1')

// Tools that work in PoE 2. Each one joins as it's ported (WOKEPOET-729);
// price check searches PoE 2's trade site (WOKEPOET-732); Trade searches keeps
// a saved list of its own in PoE 2 (trade-searches/poe2/game-list.ts).
// PoE 1 only for good: Atlas, Flips, Disenchant, Scrying, Wickerman, Lab, Lab
// gems, Megalomaniac, Forbidden pairs, Watcher's Eye, Essence scan, Stacked
// decks, League mechanics, Challenges.
export const POE2_TOOLS = new Set(['regex-library', 'apt-price-check', 'trade-searches'])

export function hideForGame (game: Game) {
  if (game === 'poe2') limitModules(id => POE2_TOOLS.has(id))
}

// Runs once at startup, before the overlay mounts.
export async function loadGame (): Promise<void> {
  if (!Host.isElectron) return
  try {
    const r = await hostRequest('game', null, 5000)
    activeGame.value = r.game === 'poe2' ? 'poe2' : 'poe1'
    gameChoice.value = r.choice
  } catch {}
  hideForGame(activeGame.value)
  useGameData(activeGame.value)
  // PoE 2's item reader, as its own chunk: PoE 1 never loads it.
  // A chunk that fails to load leaves PoE 1's reader; the overlay still opens.
  if (activeGame.value === 'poe2') {
    try {
      const [{ POE2_READER }, { useGameReader }] = await Promise.all([import('@/parser/poe2/steps'), import('@/parser/Parser')])
      useGameReader(POE2_READER)
    } catch (e) {
      console.warn('[game] could not load the PoE 2 item reader', e)
    }
  }
}
