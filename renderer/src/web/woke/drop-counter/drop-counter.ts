// The streamer-style tally: items you chose, +1 when one drops, and how many
// maps you've run. PoE doesn't log pickups, so counts come from you; maps come
// from Client.txt (with the same rule as Farming) and can be corrected by hand.
import type { Widget, Anchor } from '@/web/overlay/widgets'

export const DROP_COUNTER_TYPE = 'woke-drop-counter'
// copy-item target for the "+1 the hovered item" hotkey.
export const DROP_COUNTER_TARGET = 'woke-drop-counter-item'

export interface DropLine {
  // poe.ninja category, for the art. Empty for a name you typed yourself.
  type: string
  name: string
  // The maps count at each drop, oldest first: its length is the count, and
  // taking one off also brings back the previous "last drop".
  drops: number[]
}

export type DropLayout = 'list' | 'strip'

// One game's tally.
export interface DropCounts {
  items: DropLine[]
  maps: number
  // The last maps counted ("areaId:seed", newest last), so a portal back into
  // one doesn't count again (shared/map-runs.ts).
  recentMaps?: string[]
  // Before the list: the one last map. Read once into recentMaps.
  lastMapInstance?: string
}

export interface DropCounterWidget extends Widget, DropCounts {
  anchor: Anchor
  // PoE 2's tally. PoE 1's is on the widget itself, as it always was.
  poe2?: DropCounts
  autoCountMaps: boolean
  layout: DropLayout
  hotkey: string | null
}

export function initDropCounter (w: DropCounterWidget) {
  w.items = []
  w.maps = 0
  w.autoCountMaps = true
  w.layout = 'list'
  w.hotkey = null
}

// One game's tally: PoE 1's on the widget itself, PoE 2's in `poe2`, so
// playing one game never counts on the other's lines. Before this the two
// games shared the widget's own fields, so PoE 2's first use starts from a
// copy of them: a PoE 2 player keeps what they had.
export function countsFor (w: DropCounterWidget, game: 'poe1' | 'poe2'): DropCounts {
  if (game === 'poe1') return w
  if (!w.poe2) {
    w.poe2 = {
      items: (w.items ?? []).map(l => ({ type: l.type, name: l.name, drops: [...l.drops] })),
      maps: w.maps ?? 0,
      ...(w.recentMaps ? { recentMaps: [...w.recentMaps] } : w.lastMapInstance ? { lastMapInstance: w.lastMapInstance } : {})
    }
  }
  return w.poe2
}

// The line an item counts on. 3.30 maps copy as plain "Map" whatever their
// tier: each tier gets its own line, named as poe.ninja prices it ("Map (Tier 16)").
export function dropName (item: { info: { refName: string }, mapTier?: number, rarity?: string }): string {
  const name = item.info.refName
  return item.mapTier && item.rarity !== 'Unique' && /^(Blighted |Blight-ravaged )?Map$/.test(name) ? `${name} (Tier ${item.mapTier})` : name
}

const sameName = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase()

export function findLine (items: DropLine[], name: string): DropLine | undefined {
  return items.find(l => sameName(l.name, name))
}

// Adds an item to the list, or returns the one already there. A blank name adds nothing.
export function addLine (w: Pick<DropCounterWidget, 'items'>, ref: { type: string, name: string }): DropLine | null {
  const name = ref.name.trim()
  if (!name) return null
  const had = findLine(w.items, name)
  if (had) return had
  w.items.push({ type: ref.type, name, drops: [] })
  // Vue hands back a reactive copy from the array, not the object just pushed.
  return w.items[w.items.length - 1]
}

export function plusOne (w: Pick<DropCounterWidget, 'maps'>, line: DropLine) {
  line.drops.push(w.maps)
}

export function minusOne (line: DropLine) {
  line.drops.pop()
}

export function changeMaps (w: Pick<DropCounterWidget, 'maps'>, delta: number) {
  w.maps = Math.max(0, w.maps + delta)
}

export interface CountsBackup {
  maps: number
  drops: Array<{ name: string, drops: number[] }>
}

// Everything back to zero. Returns what restoreCounts needs to undo it. A save
// swaps the config for a new copy, so undo must be given the config of that
// moment, not hold on to this one.
export function resetCounts (w: Pick<DropCounterWidget, 'items' | 'maps'>): CountsBackup {
  const backup = { maps: w.maps, drops: w.items.map(l => ({ name: l.name, drops: [...l.drops] })) }
  w.maps = 0
  for (const l of w.items) l.drops = []
  return backup
}

export function restoreCounts (w: Pick<DropCounterWidget, 'items' | 'maps'>, backup: CountsBackup) {
  w.maps = backup.maps
  for (const d of backup.drops) {
    const line = findLine(w.items, d.name)
    if (line) line.drops = [...d.drops]
  }
}

// Takes one line off. Returns what restoreLine needs to put back only that one.
export function removeLine (w: Pick<DropCounterWidget, 'items'>, name: string): { line: DropLine, index: number } | null {
  const index = w.items.findIndex(l => sameName(l.name, name))
  if (index < 0) return null
  const [line] = w.items.splice(index, 1)
  return { line: { type: line.type, name: line.name, drops: [...line.drops] }, index }
}

export function restoreLine (w: Pick<DropCounterWidget, 'items'>, removed: { line: DropLine, index: number }) {
  if (findLine(w.items, removed.line.name)) return
  w.items.splice(Math.min(removed.index, w.items.length), 0, removed.line)
}

function mapsWord (n: number): string {
  return `${n} ${n === 1 ? 'map' : 'maps'}`
}

// "14 maps ago · 1 in 35"
export function lineDetail (line: DropLine, maps: number): string {
  const count = line.drops.length
  if (!count) return maps ? `None in ${mapsWord(maps)}` : 'None yet'
  const ago = Math.max(0, maps - line.drops[count - 1])
  const when = ago === 0 ? 'This map' : `${mapsWord(ago)} ago`
  return maps ? `${when} · 1 in ${Math.max(1, Math.round(maps / count))}` : when
}

// What the icon says for a few seconds after a +1 (read after adding it).
export function peekText (line: DropLine, maps: number): string {
  const count = line.drops.length
  const before = count >= 2 ? maps - line.drops[count - 2] : null
  return `${line.name} ${count}${before != null && before > 0 ? ` · ${mapsWord(before)} since the last` : ''}`
}

// A row's rate and dry spell (pick d3): "1 in 10" first, then a bar of maps
// since the last drop against the usual gap. The bar's scale is the longer of
// the two, so the tick (the usual gap) sits at its end until the drop is
// overdue, then slides back as the bar fills past it.
export interface DrySpell {
  // Maps per drop, rounded ("1 in N"); null without a drop or a map.
  rate: number | null
  // Maps since the last drop; null before the first one.
  since: number | null
  // The bar, 0 to 1, and where the usual gap's tick is on it.
  fill: number
  tick: number
  // Past the usual gap: the bar and count turn amber.
  over: boolean
}

export function drySpell (line: DropLine, maps: number): DrySpell {
  const count = line.drops.length
  if (!count) return { rate: null, since: null, fill: 0, tick: 1, over: false }
  const since = Math.max(0, maps - line.drops[count - 1])
  if (!maps) return { rate: null, since, fill: 0, tick: 1, over: false }
  const usual = Math.max(1, maps / count)
  const scale = Math.max(since, usual)
  return { rate: Math.max(1, Math.round(usual)), since, fill: since / scale, tick: usual / scale, over: since > usual }
}

// The drop's "since" words for its row: "This map", "1 map", "14 maps".
export function sinceText (since: number): string {
  return since === 0 ? 'This map' : mapsWord(since)
}

// One line's count back to zero (its ⋯ menu). Returns the drops to undo it.
export function resetLine (line: DropLine): number[] {
  const had = [...line.drops]
  line.drops = []
  return had
}
