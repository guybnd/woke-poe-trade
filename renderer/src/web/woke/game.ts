// Which game the overlay is for this start (main/src/woke/game.ts picks it).
// In PoE 2, only the tools that work there are listed: the rest leave every
// list (rail, dock, Ctrl+Space, Settings, presets) and their windows aren't
// mounted, with their settings kept for PoE 1.
import { shallowRef } from 'vue'
import { Host } from '@/web/background/IPC'
import { hostRequest } from './shared/host'
import { MODULES, limitModules } from './modules'
import { useGameData } from '@/assets/data'
import { setNewsGame } from './tab-bar/news'
import { lootGame } from './loot-filter/loot-game'
import { artGame } from './ui/ui-art'
import { GAME_PROFILES, gameStoreName, toolGames, type Game, type GameChoice, type GameProfile } from './game-profile'

export type { Game, GameChoice, GameProfile } from './game-profile'

export const activeGame = shallowRef<Game>('poe1')
export const gameChoice = shallowRef<GameChoice>('auto')

// This start's game: its folders, sites and log hook.
export const gameProfile = (): GameProfile => GAME_PROFILES[activeGame.value]

// A doc collection (woke-docs/<collection>) for this start's game: PoE 1 keeps
// the name, PoE 2 gets its own ("session-story-poe2"), like gameDataDir in main.
export const gameCollection = (name: string): string => gameStoreName(name, activeGame.value)

// Each tool lists the games it works in (ModuleDef.games; none = PoE 1 only).
// A tool joins PoE 2 as it's ported (WOKEPOET-729) by adding 'poe2' there.
// PoE 1 loses only the PoE 2-only tools (Runeshape scan).
export function hideForGame (game: Game) {
  limitModules(m => toolGames(m).includes(game), game !== 'poe1')
  if (game === 'poe2') for (const m of MODULES) m.description = m.poe2Description ?? m.description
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
  setNewsGame(activeGame.value)
  lootGame.value = activeGame.value
  artGame.value = activeGame.value
  useGameData(activeGame.value)
  // PoE 2's parts, as their own chunk: PoE 1 never loads them (poe2/start.ts).
  if (activeGame.value === 'poe2') {
    try {
      await (await import('./poe2/start')).startPoe2()
    } catch (e) {
      console.warn('[game] could not load the PoE 2 parts', e)
    }
  }
}
