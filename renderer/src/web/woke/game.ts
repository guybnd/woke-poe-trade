// Which game the overlay is for this start (main/src/woke/game.ts picks it).
// In PoE 2, only the tools that work there are listed: the rest leave every
// list (rail, dock, Ctrl+Space, Settings, presets) and their windows aren't
// mounted, with their settings kept for PoE 1.
import { shallowRef } from 'vue'
import { hostRequest } from './shared/host'
import { MODULES, limitModules } from './modules'
import { useGameData } from '@/assets/data'
import { setNewsGame } from './tab-bar/news'
import { lootGame } from './loot-filter/loot-game'
import { artGame } from './ui/ui-art'
import { windowIsNative } from './shared/native'
import { GAME_PROFILES, gameStoreName, toolGames, type Game, type GameChoice, type GameProfile } from './game-profile'

export type { Game, GameChoice, GameProfile } from './game-profile'

export const activeGame = shallowRef<Game>('poe1')
// The game the app itself runs for. The setup window can be on the other one.
export const appGame = shallowRef<Game>('poe1')
export const gameChoice = shallowRef<GameChoice>('auto')

// This start's game: its folders, sites and log hook.
export const gameProfile = (): GameProfile => GAME_PROFILES[activeGame.value]

// A doc collection (woke-docs/<collection>) for this start's game: PoE 1 keeps
// the name, PoE 2 gets its own ("session-story-poe2"), like gameDataDir in main.
export const gameCollection = (name: string): string => gameStoreName(name, activeGame.value)

// Each tool lists the games it works in (ModuleDef.games; none = PoE 1 only).
// A tool joins PoE 2 as it's ported by adding 'poe2' there. PoE 1 loses only
// the PoE 2-only tools (Runeshape scan).
export function hideForGame (game: Game) {
  limitModules(m => toolGames(m).includes(game), game !== 'poe1')
  if (game === 'poe2') for (const m of MODULES) m.description = m.poe2Description ?? m.description
}

// The setup window is for the game picked in it, before the app has restarted
// for that one. On Automatic, SETUP_GAME_PARAM in its address names the only
// game found on this PC (SetupWizard.vue).
export const SETUP_GAME_PARAM = 'setup-game'
export function setupGame (app: Game, choice: GameChoice, search: string): Game {
  if (choice !== 'auto') return choice
  const found = new URLSearchParams(search).get(SETUP_GAME_PARAM)
  return found === 'poe1' || found === 'poe2' ? found : app
}

// Runs once at startup, before the overlay mounts. In a browser tab too: it
// would read PoE 2's items as PoE 1's otherwise.
export async function loadGame (setup = false): Promise<void> {
  try {
    const r = await hostRequest('game', null, 5000)
    appGame.value = r.game === 'poe2' ? 'poe2' : 'poe1'
    activeGame.value = setup ? setupGame(appGame.value, r.choice, window.location.search) : appGame.value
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
  } else if (!setup && windowIsNative('woke-campaign')) {
    import('./campaign/log-health').then(m => { m.watchCampaignLog() }).catch(e => { console.warn('[game] could not load the game log check', e) })
  }
}
