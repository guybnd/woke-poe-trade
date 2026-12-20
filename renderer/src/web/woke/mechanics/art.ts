// The game art that stands for a mechanic on the rail's bag slots and the
// dock icon: its own `art` item first (PoE 2's), then the shared map in
// ui/game-icons.ts. Null when neither has art: the caller shows `m.icon`.
import { gameIcon, mechanicIcon } from '../ui/game-icons'
import type { Mechanic } from './data'

export function mechanicArt (m: Pick<Mechanic, 'id' | 'art'>): string | null {
  return (m.art ? gameIcon(m.art) : null) ?? mechanicIcon(m.id).src
}
