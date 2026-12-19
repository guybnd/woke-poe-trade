// The keyword search's sources that read the same way in both games: the
// Craft tool's mod lists, the passive tree and the keywords themselves. Each
// list is built once per data file, so the mention index (keyword-search.ts)
// is too.
import { ITEM_BY_REF } from '@/assets/data'
import { ModPool } from '../../craft/pool'
import type { CraftGame, CraftModFile } from '../../craft/pool'
import type { Keywords } from '../../ui/tooltip/keywords'
import { keywordThings, modThings } from './keyword-search'
import type { KeywordSource, KeywordThing } from './keyword-search'
import type { Passive } from './tree'

// "Body_Armours_str_dex" -> "Body Armours".
const kindLabel = (k: string) => k.replace(/(_(str|dex|int))+$/, '').replace(/_/g, ' ')

const mods = new WeakMap<CraftModFile, KeywordThing[]>()
export function gearModThings (game: CraftGame, file: CraftModFile): KeywordThing[] {
  let list = mods.get(file)
  if (!list) {
    const kinds = Object.keys(file.classes).map(kind => {
      const pool = new ModPool(game, kind, file)
      return { kind: kindLabel(kind), texts: [...pool.mods, ...pool.essences, ...pool.desecrated].map(m => m.text) }
    })
    mods.set(file, list = modThings(kinds))
  }
  return list
}

// A name the item data has: a unique, a base, a gem.
export const namesItem = (name: string) => !!(ITEM_BY_REF('UNIQUE', name)?.length || ITEM_BY_REF('ITEM', name)?.length || ITEM_BY_REF('GEM', name)?.length)

const trees = new WeakMap<readonly Passive[], KeywordThing[]>()
// A passive is never an item, though some share a name with one (PoE 2's
// Gelid Fangs is a PoE 1 unique's name too): its row says so for the tooltip gate.
export function passiveThings (passives: readonly Passive[]): KeywordThing[] {
  let list = trees.get(passives)
  if (!list) {
    // Each name once (a notable can sit on the tree twice).
    const seen = new Set<string>()
    list = passives.filter(p => !p.anointOnly && !seen.has(p.name) && seen.add(p.name))
      .map(p => ({ name: p.name, lines: p.stats, search: p.name, notItem: 'a passive, not an item' }))
    trees.set(passives, list)
  }
  return list
}

/** Mods, passives and keywords, after a game's own sources (its uniques, gems). */
export function commonSources (
  kw: Keywords,
  gear: () => { game: CraftGame, mods: CraftModFile } | null,
  passives: () => readonly Passive[] | null
): KeywordSource[] {
  return [
    { label: 'Mods', things: () => { const g = gear(); return g ? gearModThings(g.game, g.mods) : null } },
    { label: 'Passives', things: () => { const p = passives(); return p ? passiveThings(p) : null } },
    { label: 'Keywords', things: () => keywordThings(kw, namesItem) }
  ]
}

const lined = new WeakMap<object, KeywordThing[]>()
/** Uniques from a list of their lines (PoE 1's mod index), each unique once.
 * A pool's lines (Watcher's Eye can roll them) are left out: a row says the unique has it. */
export function uniqueThings (lines: ReadonlyArray<{ unique: string, line: string, pool?: boolean }>): KeywordThing[] {
  let list = lined.get(lines)
  if (!list) {
    const by = new Map<string, string[]>()
    for (const l of lines) if (!l.pool) by.set(l.unique, [...by.get(l.unique) ?? [], l.line])
    list = [...by].map(([name, ls]) => ({ name, lines: ls, item: true }))
    lined.set(lines, list)
  }
  return list
}
