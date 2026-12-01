// The character the campaign guide and run timer follow ("" = whoever you
// played last), one per game: PoE 1's is the widget's `charName` as it always
// was, PoE 2's is `charNamePoe2`, so a PoE 1 name never makes PoE 2 ignore
// every level-up (and the other way round).
import { activeGame } from '../game'
import type { Game } from '../game-profile'

export interface FollowHolder { charName: string, charNamePoe2?: string }

export const followKey = (game: Game = activeGame.value): 'charName' | 'charNamePoe2' =>
  game === 'poe2' ? 'charNamePoe2' : 'charName'

export function followChar (w: FollowHolder, game: Game = activeGame.value): string {
  const v = w[followKey(game)]
  return typeof v === 'string' ? v : ''
}

export function setFollowChar (w: FollowHolder, name: string, game: Game = activeGame.value): void {
  w[followKey(game)] = name
}
