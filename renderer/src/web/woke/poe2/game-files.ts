// What toolkit health says about PoE 2's files (game-health.ts). No app
// imports, so tests read it in node.
import { clientLogMissing } from '../dock/health'
import { GAME_PROFILES } from '../game-profile'

export interface GameFiles { log: string | null, config: string | null }

export function gameFileProblems (files: GameFiles, wantsLog: boolean): { log: string | null, config: string | null } {
  const game = GAME_PROFILES.poe2
  return {
    log: wantsLog && !files.log ? clientLogMissing(game) : null,
    config: files.config ? null : `${game.name}'s settings file (${game.configFile}) isn't found, so the overlay can't read your in-game keys or which loot filter the game uses. Set it in Settings › Game & league.`
  }
}
