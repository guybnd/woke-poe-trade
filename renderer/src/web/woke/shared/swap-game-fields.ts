// A tool's settings kept apart for PoE 1 and PoE 2 in one saved widget: the
// tool reads its fields at the top level as always, and at startup the top
// level is swapped to this start's game, the other game's kept aside under
// `byGame`. `fieldsGame` says whose the top level is, so whichever window
// saves the config next, the two never mix. A config that never ran PoE 2 has
// no `fieldsGame` and is left exactly as it is.
import { toRaw } from 'vue'
import type { Game } from '../game-profile'

export type GameFields<K extends string> = Partial<Record<K, unknown>>
export type GameFieldsHolder<K extends string> = GameFields<K> & {
  fieldsGame?: Game
  byGame?: Partial<Record<Game, GameFields<K>>>
}

// `fresh`: the fields a game's first start gets. True when anything moved.
export function swapGameFields<K extends string> (w: GameFieldsHolder<K>, game: Game, fields: readonly K[], fresh: GameFields<K>): boolean {
  const was = w.fieldsGame ?? 'poe1'
  if (was === game) return false
  const top: GameFields<K> = w
  const kept: GameFields<K> = {}
  const back = w.byGame?.[game] ?? fresh
  for (const k of fields) {
    if (top[k] !== undefined) kept[k] = top[k]
    // undefined leaves the saved file (JSON drops it).
    top[k] = back[k] !== undefined ? structuredClone(toRaw(back[k])) : undefined
  }
  const others = Object.entries(w.byGame ?? {}).filter(([g]) => g !== game && g !== was)
  w.byGame = Object.fromEntries([...others, [was, kept]])
  if (game === 'poe1') delete w.fieldsGame
  else w.fieldsGame = game
  return true
}
