// The game log and settings file picked by hand, per game: PoE 1 keeps them
// where they always were (config.clientLog, config.gameConfig), PoE 2 in
// woke.poe2, so picking PoE 2's Client.txt never replaces PoE 1's.
// Kept free of app imports so Config.ts, setup and Settings can all use it.
import type { Game } from './game-profile'

export type GamePathKey = 'clientLog' | 'gameConfig'

interface PathsConfig {
  clientLog: string | null
  gameConfig: string | null
  woke?: { poe2?: { clientLog?: string | null, gameConfig?: string | null } }
}

export function gamePath (config: PathsConfig, key: GamePathKey, game: Game): string | null {
  return game === 'poe1' ? config[key] : (config.woke?.poe2?.[key] ?? null)
}

export function setGamePath (config: PathsConfig, key: GamePathKey, value: string | null, game: Game): void {
  if (game === 'poe1') { config[key] = value; return }
  if (!config.woke) return
  config.woke.poe2 = { ...config.woke.poe2, [key]: value }
}
