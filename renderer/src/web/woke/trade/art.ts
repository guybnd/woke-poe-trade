// Item art for a trade line: bulk currency by its name; a single item as a
// unique (whispers name it with its base, "Doedre's Damning, Paua Ring"), a gem
// (with its level), or an item named as it is ("Mirror Shard"). Works in either
// game: gameIcon reads the loaded game's item data.
import { magicBasetype } from '@/parser/magic-name'
import { gameIcon } from '../ui/game-icons'
import { artNames } from './whispers'

export function tradeArt (item: string, bulk: boolean): string | null {
  if (!item) return null
  if (bulk) return gameIcon(item)
  for (const name of artNames(item)) {
    const art = gameIcon(name, 'UNIQUE') ?? gameIcon(name, 'GEM')
    if (art) return art
  }
  // A magic item is named with its prefix and suffix: its base has the art.
  const art = gameIcon(item) ?? gameIcon(item, 'CAPTURED_BEAST')
  // No item's name is this long, and a whisper can say anything.
  if (art || item.split(' ').length > 12) return art
  return gameIcon(magicBasetype(item) ?? '')
}
