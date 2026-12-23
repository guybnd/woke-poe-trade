// A label colour as CSS, and an item's picture, for the places that draw them.
import type { Colour } from './edits'
import { gameIcon } from '../ui/game-icons'

export const cssColour = (c: Colour) => `rgba(${c[0]}, ${c[1]}, ${c[2]}, ${(c[3] ?? 255) / 255})`

// A base type's picture, wherever the game data files it.
export function baseIcon (name: string): string | null {
  return gameIcon(name, 'ITEM') ?? gameIcon(name, 'DIVINATION_CARD') ?? gameIcon(name, 'GEM')
}
