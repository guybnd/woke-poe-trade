// The Regex library per game (TRD-3), as Trade searches does it
// (trade-searches/game-list.ts). PoE 2 keeps a list of its own on the same
// widget under `poe2`, so a PoE 2 player never sees PoE 1's starters ("No
// reflect", "Chaos recipe") and PoE 1's list stays exactly as it was. In PoE 1
// every function here hands back the widget itself. Kept outside a poe2/
// folder: it is the game switch, needed in both games.
import { toRaw } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { starterEntries } from './widget'
import type { RegexEntry, RegexLibraryWidget, RegexList } from './widget'

// Strings PoE 1's and PoE 2's starters share ("unidentified"): when PoE 2's
// starters went into the shared list these were skipped as already there, so
// the PoE 1 copy is the PoE 2 player's too and comes over. (A test checks the
// overlap against poe2/starters.ts.)
export const SHARED_STARTER_TEXTS: readonly string[] = ['unidentified']

// PoE 1's own starter strings, and the Maps one as it read before 3.30
// renamed Item Quantity (renameQuantityStarter).
const POE1_STARTER_TEXTS = new Set([
  ...starterEntries().map(e => e.text.trim()),
  '"tity: \\+([89]\\d|\\d{3})%"'
].filter(t => !SHARED_STARTER_TEXTS.includes(t)))

export function isPoe1Starter (entry: Pick<RegexEntry, 'text'>): boolean {
  return POE1_STARTER_TEXTS.has(entry.text.trim())
}

// PoE 2's list the first time it is needed. A player who already opened the
// library in PoE 2 (poe2Starters, on any library window) had PoE 2's starters
// and their own PoE 2 strings put into the one shared list: those come over,
// PoE 1's starters don't, and the PoE 2 starters aren't added again. Anyone
// else starts empty; the library window adds PoE 2's starters (poe2/starters.ts).
// The shared list is only read: PoE 1 keeps all of it.
export function newPoe2List (widget: RegexLibraryWidget, all: readonly RegexLibraryWidget[] = [widget]): RegexList {
  if (!all.some(l => l.poe2Starters) && !widget.poe2Starters) return { entries: [] }
  const entries = (Array.isArray(widget.entries) ? widget.entries : [])
    .filter(e => e && typeof e.text === 'string' && !isPoe1Starter(e))
    .map(e => ({ ...e, tags: [...(e.tags ?? [])] }))
  const used = new Set(entries.map(e => e.category.split('/').map(p => p.trim()).filter(Boolean).join('/')))
  const keep = (path: string) => [...used].some(c => c === path || c.startsWith(path + '/'))
  // Empty folders the player made come too; PoE 1's starter folders only if
  // something of theirs is still in them.
  const starterCats = new Set(starterEntries().map(e => e.category))
  const folders = (widget.folders ?? []).filter(f => !starterCats.has(f) || keep(f))
  return {
    entries,
    ...(folders.length ? { folders: [...folders] } : {}),
    ...(widget.folderOrder ? { folderOrder: widget.folderOrder.filter(f => !starterCats.has(f) || keep(f)) } : {}),
    ...(widget.closedFolders ? { closedFolders: [...widget.closedFolders] } : {}),
    ...(widget.sortBy ? { sortBy: widget.sortBy } : {}),
    starters: true
  }
}

// The list the current game uses: the widget itself in PoE 1, its `poe2` list
// in PoE 2 (made the first time, see newPoe2List). `all`: every library
// window, so a PoE 2 player is known by any of them. The write goes to the
// raw object so a computed reading this never mutates what it tracks; the
// next save carries it.
export function gameList (widget: RegexLibraryWidget, poe2 = isPoe2Data(), all?: readonly RegexLibraryWidget[]): RegexList {
  if (!poe2) return widget
  const raw = toRaw(widget)
  if (!raw.poe2 || !Array.isArray(raw.poe2.entries)) raw.poe2 = newPoe2List(raw, (all ?? [widget]).map(w => toRaw(w)))
  return widget.poe2!
}

// The same list for reading only: PoE 2's is never made here, so a window
// that only looks (Settings, hotkeys, Ctrl+Space) never changes the settings.
const NO_ENTRIES: RegexList = Object.freeze({ entries: Object.freeze([]) as unknown as RegexEntry[] })
export function gameListRead (widget: RegexLibraryWidget, poe2 = isPoe2Data()): RegexList {
  if (!poe2) return widget
  return Array.isArray(widget.poe2?.entries) ? widget.poe2! : NO_ENTRIES
}

// The site that builds search strings for this game.
export function poeReSite (poe2 = isPoe2Data()): string {
  return poe2 ? 'poe2.re' : 'poe.re'
}
