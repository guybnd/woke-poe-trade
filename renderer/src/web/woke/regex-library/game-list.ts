// The Regex library per game (TRD-3), as Trade searches does it
// (trade-searches/game-list.ts). PoE 2 keeps a list of its own on the same
// widget under `poe2`, so a PoE 2 player never sees PoE 1's starters ("No
// reflect", "Chaos recipe") and PoE 1's list stays exactly as it was. In PoE 1
// every function here hands back the widget itself. Kept outside a poe2/
// folder: it is the game switch, needed in both games.
import { toRaw } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { REGEX_LIBRARY_TYPE, starterEntries } from './widget'
import { ATLAS_FOLDER, POB_FOLDER, buildRegexFolder, joinFolder } from './folder-names'
import type { RegexEntry, RegexLibraryWidget, RegexList } from './widget'

// Strings PoE 1's and PoE 2's starters share ("unidentified"): when PoE 2's
// starters went into the shared list these were skipped as already there, so
// the PoE 1 copy is the PoE 2 player's too and comes over. (A test checks the
// overlap against poe2/starters.ts.)
export const SHARED_STARTER_TEXTS: readonly string[] = ['unidentified']

// PoE 1's own starters, by folder and string: today's, the Maps one as it
// read before 3.30 renamed Item Quantity (renameQuantityStarter), and the
// first ones (4 Nov). The same string in a folder of your own is yours.
const POE1_STARTERS = new Set([
  ...starterEntries().map(e => [e.category, e.text.trim()]),
  ['Maps', '"tity: \\+([89]\\d|\\d{3})%"'],
  ['Maps', '"Pack Size: +3"'], ['Maps', 'Reflect'], ['Maps', '"Cannot Leech"'],
  ['Dump sorting', 'Currency'], ['Dump sorting', '"Divination Card"'], ['Dump sorting', '"Map Tier"']
].filter(([, t]) => !SHARED_STARTER_TEXTS.includes(t)).map(([c, t]) => `${c}\n${t}`))

export function isPoe1Starter (entry: Pick<RegexEntry, 'text' | 'category'>): boolean {
  return POE1_STARTERS.has(`${joinFolder(entry.category ?? '')}\n${entry.text.trim()}`)
}

// Folders only PoE 1's tools file into: Heist and Charts (Map regex builder),
// and poe.re's PoE 1-only pages (poe-re-widget.ts CATEGORIES) and its
// catch-all. "Maps" is left in: a PoE 2 player may file waystones there.
const POE1_ONLY_FOLDERS = new Set(['Heist', 'Charts', 'Bestiary', 'Tattoo', 'Runegraft', 'Scarab', 'Boat', 'poe.re'])

type AnyWidget = { wmType: string }
type PobFields = { buildOrder?: unknown, pinned?: unknown, activeBuild?: unknown, followChars?: unknown, loadouts?: unknown, myNotes?: unknown }

// The PoB builds each game's PoB builds settings name (pob-builds/game-fields.ts
// keeps them per game), as their Regex library folders ("PoB builds/<file>").
export function pobFoldersByGame (widgets: readonly AnyWidget[]): Record<'poe1' | 'poe2', Set<string>> {
  const out = { poe1: new Set<string>(), poe2: new Set<string>() }
  const add = (game: string, f: PobFields | undefined) => {
    if (!f || (game !== 'poe1' && game !== 'poe2')) return
    const obj = (v: unknown) => (v && typeof v === 'object' && !Array.isArray(v)) ? v as Record<string, unknown> : {}
    const paths = [
      ...(Array.isArray(f.buildOrder) ? f.buildOrder : []),
      ...(Array.isArray(f.pinned) ? f.pinned : []),
      f.activeBuild,
      ...Object.values(obj(f.followChars)),
      ...Object.keys(obj(f.loadouts)),
      ...Object.keys(obj(f.myNotes))
    ]
    for (const p of paths) if (typeof p === 'string' && p) out[game].add(buildRegexFolder(p))
  }
  for (const one of widgets) {
    if (one.wmType !== 'woke-pob-builds') continue
    const w = one as AnyWidget & PobFields & { fieldsGame?: unknown, byGame?: unknown }
    add(typeof w.fieldsGame === 'string' ? w.fieldsGame : 'poe1', w)
    for (const [g, f] of Object.entries((w.byGame ?? {}) as Record<string, PobFields>)) add(g, f)
  }
  return out
}

const under = (path: string, root: string) => path === root || path.startsWith(root + '/')

// A folder only PoE 1 uses: Atlas strategies (PoE 1 only), a PoB build known
// only to PoE 1's PoB settings, and the PoE 1 tools' own folders.
export function isPoe1OnlyFolder (category: string, pob = { poe1: new Set<string>(), poe2: new Set<string>() }): boolean {
  const c = joinFolder(category)
  if (under(c, ATLAS_FOLDER)) return true
  if (under(c, POB_FOLDER)) return pob.poe1.has(c) && !pob.poe2.has(c)
  return POE1_ONLY_FOLDERS.has(c)
}

const libraries = (widgets: readonly AnyWidget[]) => widgets.filter(w => w.wmType === REGEX_LIBRARY_TYPE) as unknown as RegexLibraryWidget[]

// PoE 2's list the first time it is needed. A player who already opened the
// library in PoE 2 (poe2Starters, on any library window) had PoE 2's starters
// and their own PoE 2 strings put into the one shared list: their own strings
// come over; PoE 1's starters and PoE 1-only folders (isPoe1OnlyFolder) don't,
// and the PoE 2 starters aren't added again. Anyone else starts empty; the
// library window adds PoE 2's starters (poe2/starters.ts). `widgets`: the
// config's widgets (library windows, PoB builds). The shared list is only
// read here; the window later takes the untouched old PoE 2 starters out of
// it (poe2/starters.ts dropOldPoe2Starters).
export function newPoe2List (widget: RegexLibraryWidget, widgets: readonly AnyWidget[] = [widget as unknown as AnyWidget]): RegexList {
  if (!libraries(widgets).some(l => l.poe2Starters) && !widget.poe2Starters) return { entries: [] }
  const pob = pobFoldersByGame(widgets)
  const entries = (Array.isArray(widget.entries) ? widget.entries : [])
    .filter(e => e && typeof e.text === 'string' && !isPoe1Starter(e) && !isPoe1OnlyFolder(e.category ?? '', pob))
    .map(e => ({ ...e, tags: [...(e.tags ?? [])] }))
  const used = new Set(entries.map(e => joinFolder(e.category)))
  const keep = (path: string) => [...used].some(c => under(c, path))
  // Empty folders the player made come too; PoE 1's starter folders only if
  // something of theirs is still in them; PoE 1-only folders never.
  const starterCats = new Set(starterEntries().map(e => e.category))
  const wanted = (f: string) => !isPoe1OnlyFolder(f, pob) && (!starterCats.has(f) || keep(f))
  const folders = (widget.folders ?? []).filter(wanted)
  return {
    entries,
    ...(folders.length ? { folders: [...folders] } : {}),
    ...(widget.folderOrder ? { folderOrder: widget.folderOrder.filter(wanted) } : {}),
    ...(widget.closedFolders ? { closedFolders: widget.closedFolders.filter(wanted) } : {}),
    ...(widget.sortBy ? { sortBy: widget.sortBy } : {}),
    starters: true
  }
}

// The list the current game uses: the widget itself in PoE 1, its `poe2` list
// in PoE 2 (made the first time, see newPoe2List). `widgets`: the config's
// widgets, so a PoE 2 player is known by any library window and PoB's
// per-game builds are known. It is made through the reactive widget, so a
// computed that read the list before (gameListRead, Settings) sees it.
export function gameList (widget: RegexLibraryWidget, poe2 = isPoe2Data(), widgets?: readonly AnyWidget[]): RegexList {
  if (!poe2) return widget
  const raw = toRaw(widget)
  if (!raw.poe2 || !Array.isArray(raw.poe2.entries)) {
    widget.poe2 = newPoe2List(raw, (widgets ?? [widget as unknown as AnyWidget]).map(w => toRaw(w)))
  }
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
