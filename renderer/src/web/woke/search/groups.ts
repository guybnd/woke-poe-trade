// Which result groups the search palette shows, and how much of each: Open
// shows every row, Folded its top 3 and a "+N more" row, Off leaves it out.
// Every group starts Folded. Set in the palette's cog and in Settings >
// Search.
import { matchRank } from './search'

export type GroupMode = 'open' | 'folded' | 'off'

// Rows a folded group shows before its "+N more" row.
export const GROUP_CAP = 3

// Every group a PoE 1 search can show, in the order they come, with its default
// (PoE 2's: poe2/group-list.ts).
// Groups not listed (a new lookup) start folded too.
export interface GroupInfo { id: string, name: string, mode: GroupMode, note?: string }
// A mod search's uniques ("item rarity"): mod-index.ts.
export const MOD_GROUP = 'Uniques with this mod'
// The web search rows, and the guess shown above them when nothing else matched.
export const WEB_GROUP = 'Search the web'
export const CLOSEST_GROUP = 'Closest name'
export const SEARCH_GROUPS: readonly GroupInfo[] = [
  { id: MOD_GROUP, name: MOD_GROUP, mode: 'folded', note: 'type part of a mod, Foulborn and Vestigial too' },
  { id: 'Other items', name: 'Other items', mode: 'folded', note: 'items with no price' },
  { id: 'Keywords', name: 'Keywords', mode: 'folded', note: 'a tooltip keyword, and what mentions it' },
  { id: 'Tools', name: 'Tools', mode: 'folded' },
  { id: 'Bosses', name: 'Bosses', mode: 'folded' },
  { id: 'Where it drops', name: 'Where it drops', mode: 'folded' },
  { id: 'Countdowns', name: 'Countdowns', mode: 'folded' },
  { id: 'Div card sets', name: 'Div card sets', mode: 'folded' },
  { id: 'Div cards by map', name: 'Div cards by map', mode: 'folded' },
  { id: 'Vendor recipes', name: 'Vendor recipes', mode: 'folded' },
  { id: 'Flips', name: 'Flips', mode: 'folded' },
  { id: 'Atlas', name: 'Atlas', mode: 'folded' },
  { id: 'Valdo map', name: 'Valdo map', mode: 'folded', note: 'price check by reward' },
  { id: 'Where to get gems', name: 'Where to get gems', mode: 'folded' },
  { id: 'Vaal it?', name: 'Vaal it?', mode: 'folded' },
  { id: 'Passive tree', name: 'Passive tree', mode: 'folded' },
  { id: 'Amulet anoints', name: 'Amulet anoints', mode: 'folded', note: 'oil cost, cheapest first' },
  { id: 'Ring anoints', name: 'Ring anoints', mode: 'folded' },
  { id: 'Megalomaniac', name: 'Megalomaniac', mode: 'folded' },
  { id: 'Forbidden pairs', name: 'Forbidden pairs', mode: 'folded' },
  { id: "Watcher's Eye mods", name: "Watcher's Eye mods", mode: 'folded' },
  { id: 'Pantheon', name: 'Pantheon', mode: 'folded' },
  { id: 'Zones', name: 'Zones', mode: 'folded' },
  { id: 'Quest items', name: 'Quest items', mode: 'folded' },
  { id: 'Your saved items', name: 'Your saved items', mode: 'folded' },
  { id: 'Your sales', name: 'Your sales', mode: 'folded' },
  { id: 'Crafting bench', name: 'Crafting bench', mode: 'folded' },
  { id: 'Harvest crafts', name: 'Harvest crafts', mode: 'folded' },
  { id: 'Blood Altar', name: 'Blood Altar', mode: 'folded' },
  { id: 'Betrayal', name: 'Betrayal', mode: 'folded' },
  { id: 'Viscera', name: 'Viscera', mode: 'folded', note: 'Wickerman' },
  { id: 'Uniques', name: 'Uniques', mode: 'folded' },
  { id: 'Bases', name: 'Bases', mode: 'folded' },
  { id: 'Mods', name: 'Mods', mode: 'folded' },
  { id: 'Gems', name: 'Gems', mode: 'folded' },
  { id: 'Passives', name: 'Passives', mode: 'folded' },
  { id: 'Trade', name: 'Trade', mode: 'folded' },
  { id: 'Do it now', name: 'Do it now', mode: 'folded' },
  { id: 'Settings', name: 'Settings', mode: 'folded' },
  { id: 'Search the web', name: 'Search the web', mode: 'folded', note: 'poewiki and poedb' }
]
const DEFAULTS = new Map(SEARCH_GROUPS.map(g => [g.id, g.mode]))

// Always shown in full: what you searched for, and the empty box's lists.
export function isLocked (label: string): boolean {
  return label === 'Answer' || label === CLOSEST_GROUP || label === 'Prices' || label === 'Recent' || label === 'Saved' || label === 'Things to try' || label.startsWith('Uniques on ')
}

export function groupMode (label: string, modes: Readonly<Record<string, GroupMode>> | undefined): GroupMode {
  if (isLocked(label)) return 'open'
  const m = modes?.[label]
  return m === 'open' || m === 'folded' || m === 'off' ? m : DEFAULTS.get(label) ?? 'folded'
}

// Sets one group, keeping only the changes from the defaults.
export function withMode (modes: Readonly<Record<string, GroupMode>> | undefined, label: string, mode: GroupMode): Record<string, GroupMode> {
  const out = { ...modes }
  if ((DEFAULTS.get(label) ?? 'folded') === mode) delete out[label] // eslint-disable-line @typescript-eslint/no-dynamic-delete
  else out[label] = mode
  return out
}

export interface Section<E> { label: string, entries: E[], capped?: boolean, note?: string }
export interface Shaped<E> {
  label: string
  entries: E[]
  capped?: boolean
  // How the query was read ("Vestigial"), for the heading.
  note?: string
  // Rows left out, and the first of them.
  hidden: number
  firstHidden: E | null
}

// What each section shows. `expanded` groups show everything, even when off.
// A folded group's top rows put first the ones whose name starts with the
// query ("chaos" shows Chaos Golem's Core first under Viscera). Off groups
// come back in `off` with their row counts. A row with `under` is tucked
// under the row before it (a base's uniques under the base): it moves,
// counts and folds with that row, never on its own.
export function shapeSections<E extends { name: string, under?: boolean }> (
  query: string,
  sections: ReadonlyArray<Section<E>>,
  modes: Readonly<Record<string, GroupMode>> | undefined,
  expanded: ReadonlySet<string>
): { sections: Array<Shaped<E>>, off: Array<{ label: string, count: number }> } {
  const out: Array<Shaped<E>> = []
  const off: Array<{ label: string, count: number }> = []
  for (const s of sections) {
    if (!s.entries.length) continue
    const set = groupMode(s.label, modes)
    if (set === 'open') { out.push({ ...s, hidden: 0, firstHidden: null }); continue }
    const units: E[][] = []
    for (const e of s.entries) {
      if (e.under && units.length) units[units.length - 1].push(e)
      else units.push([e])
    }
    // Folded, or off: rows named like the query first. A folded group opened
    // with "+N more" keeps that order, so the three shown stay on top.
    const named = units.filter(u => matchRank(u[0].name, query) === 0)
    const ordered = named.length ? [...named, ...units.filter(u => !named.includes(u))] : units
    const opened = expanded.has(s.label)
    if (set === 'off' && !opened) { off.push({ label: s.label, count: s.entries.length }); continue }
    if (opened || ordered.length <= GROUP_CAP) { out.push({ ...s, entries: ordered.flat(), hidden: 0, firstHidden: null }); continue }
    const rest = ordered.slice(GROUP_CAP).flat()
    out.push({ label: s.label, entries: ordered.slice(0, GROUP_CAP).flat(), capped: s.capped, note: s.note, hidden: rest.length, firstHidden: rest[0] ?? null })
  }
  return { sections: out, off }
}

// The chip row: one kind of result at a time, its groups in full.
export type ChipId = 'all' | 'prices' | 'items' | 'facts' | 'tools' | 'settings' | 'web'
export const CHIPS: ReadonlyArray<{ id: ChipId, label: string }> = [
  { id: 'all', label: 'All' },
  { id: 'prices', label: 'Prices' },
  { id: 'items', label: 'Items' },
  { id: 'facts', label: 'Facts' },
  { id: 'tools', label: 'Tools' },
  { id: 'settings', label: 'Settings' },
  { id: 'web', label: 'Web' }
]
// Groups of items from another game's answers, put here by that game's own
// code when it loads (PoE 2's: poe2/groups.ts), so this file names none of them.
export const ITEM_CHIP_GROUPS = new Set<string>()
export function chipOf (label: string): ChipId {
  if (label === 'Answer' || label === 'Prices' || label.startsWith('Uniques on ') || label === MOD_GROUP) return 'prices'
  if (label === 'Other items' || label === CLOSEST_GROUP || ITEM_CHIP_GROUPS.has(label)) return 'items'
  if (label === 'Tools' || label === 'Do it now') return 'tools'
  if (label === 'Settings') return 'settings'
  if (label === 'Search the web') return 'web'
  return 'facts'
}
