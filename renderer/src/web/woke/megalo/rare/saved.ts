// The Rare jewels tab's saved filters: kept by build, and those saved with no
// build in use show for every build. No app imports: the tests load it alone.
import type { RareConfig, RareState, SavedRare } from '../widget'

type Saved = RareConfig['saved']
type Game = 'poe1' | 'poe2'

// Build keys that mean no build: none in use (or not read yet), and "none" picked.
const NO_BUILD = ['', 'none']

const keysFor = (game: Game, buildKey: string) => [...new Set([buildKey, ...NO_BUILD])].map(k => `${game}|${k}`)

/** The filters to list for a build: its own first, then those saved with no
 *  build. One name shows once, the build's own. */
export function savedFor (saved: Saved, game: Game, buildKey: string): SavedRare[] {
  const out = new Map<string, SavedRare>()
  for (const key of keysFor(game, buildKey)) for (const s of saved[key] ?? []) if (!out.has(s.name)) out.set(s.name, s)
  return [...out.values()]
}

/** Where the listed filter of this name is kept, if there is one. */
const keyOf = (saved: Saved, game: Game, buildKey: string, name: string) =>
  keysFor(game, buildKey).find(k => saved[k]?.some(s => s.name === name))

/** Saves a filter. A name already listed is replaced where it is kept. */
export function withSaved (saved: Saved, game: Game, buildKey: string, name: string, state: RareState): Saved {
  const key = keyOf(saved, game, buildKey, name) ?? `${game}|${buildKey}`
  return { ...saved, [key]: [...(saved[key] ?? []).filter(s => s.name !== name), { name, state }] }
}

export function withoutSaved (saved: Saved, game: Game, buildKey: string, name: string): Saved {
  const key = keyOf(saved, game, buildKey, name)
  return key == null ? saved : { ...saved, [key]: saved[key].filter(s => s.name !== name) }
}

/** Whether the listed filter of this name belongs to a build. */
export function savedWithBuild (saved: Saved, game: Game, buildKey: string, name: string): boolean {
  const key = keyOf(saved, game, buildKey, name)
  return key != null && !NO_BUILD.some(k => key === `${game}|${k}`)
}
