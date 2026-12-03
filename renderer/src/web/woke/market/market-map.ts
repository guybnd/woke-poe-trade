// The Market window's Map tab (WOKEPOET-913): the market as tiles, each as big
// as what trades of it and coloured by its 24h move. Pure functions; the
// window is MarketMap.vue, the PoE 1 downloads map-feed.ts. Loaded with the tab.
import { categoryLabel, dayChange } from './browser'
import { SKIPPED_TYPES, typeForSlug } from './types'
import { dataUniqueName } from '../shared/item-identity'
import type { DenseChunk } from './parse'

// One item on the map: its price, its size in chaos (what changes hands of it
// a day on the traded map; what is listed of it on the uniques map) and its
// 24h change in % (null without yesterday's price).
export interface MapItem {
  type: string
  name: string
  variant: string
  chaos: number
  traded: number
  change: number | null
  graph?: unknown
}

// A tile: one item, or the small items of a category together.
export type MapTile =
  | { kind: 'item', key: string, item: MapItem, value: number, change: number | null }
  | { kind: 'category', key: string, type: string, label: string, count: number, value: number, change: number | null }
  // The smallest categories together.
  | { kind: 'other', key: string, label: string, count: number, value: number, change: number | null }

// ---- reading poe.ninja ----

// A dense row as the price download keeps it. PoE 2's exchange rows carry
// `vol`: divines traded a day (background/poe2/ninja.ts); PoE 1's have none.
// PoE 2's unique rows carry `list`: how many are listed.
export interface DenseRow { type: string, name: string, variant: string, chaos: number, graph?: unknown, vol?: number, list?: number }

const ENTRY_START = '{"name":'

export function readDenseRows (chunks: DenseChunk[]): DenseRow[] {
  const out: DenseRow[] = []
  const seen = new Set<string>()
  for (const chunk of chunks) {
    const type = typeForSlug(chunk.url)
    if (!type || SKIPPED_TYPES.has(type)) continue
    const lines = chunk.lines
    let pos = lines.indexOf(ENTRY_START)
    while (pos !== -1) {
      // Rows hold no nested objects, so the first "}" ends one (parse.ts).
      const end = lines.indexOf('}', pos)
      if (end === -1) break
      try {
        const info = JSON.parse(lines.slice(pos, end + 1)) as { name?: unknown, variant?: unknown, chaos?: unknown, graph?: unknown, vol?: unknown, list?: unknown }
        if (typeof info.name === 'string' && typeof info.chaos === 'number' && info.chaos > 0) {
          const variant = typeof info.variant === 'string' ? info.variant : ''
          const key = `${type}\u0000${info.name}\u0000${variant}`
          if (!seen.has(key)) {
            seen.add(key)
            out.push({
              type,
              name: info.name,
              variant,
              chaos: info.chaos,
              graph: info.graph,
              ...(typeof info.vol === 'number' && info.vol >= 0 ? { vol: info.vol } : {}),
              ...(typeof info.list === 'number' && info.list >= 0 ? { list: info.list } : {})
            })
          }
        }
      } catch {}
      pos = lines.indexOf(ENTRY_START, end)
    }
  }
  return out
}

// PoE 2: every exchange row with a traded volume, in chaos (vol is in divines).
export function poe2MapItems (rows: DenseRow[]): MapItem[] {
  const divine = rows.find(r => r.type === 'Currency' && r.name === 'Divine Orb' && !r.variant)?.chaos
  if (!divine) return []
  return rows.flatMap(r => r.vol != null && r.vol > 0
    ? [{ type: r.type, name: r.name, variant: r.variant, chaos: r.chaos, traded: r.vol * divine, change: dayChange(r.graph), graph: r.graph }]
    : [])
}

// PoE 2 uniques: listed value (listings × price), from the price download.
// A Foulborn copy counts with its unique (one tile, the plain one's price).
export function poe2UniqueItems (rows: DenseRow[]): MapItem[] {
  const out = new Map<string, MapItem>()
  for (const r of rows) {
    if (!r.type.startsWith('Unique') || r.list == null || !(r.list > 0)) continue
    const name = dataUniqueName(r.name)
    const key = `${r.type}\u0000${name}`
    const value = r.list * r.chaos
    const had = out.get(key)
    if (!had) {
      out.set(key, { type: r.type, name: r.name, variant: r.variant, chaos: r.chaos, traded: value, change: dayChange(r.graph), graph: r.graph })
      continue
    }
    had.traded += value
    // The plain unique's own row names and prices the tile.
    if (r.name === name && had.name !== name) Object.assign(had, { name: r.name, variant: r.variant, chaos: r.chaos, change: dayChange(r.graph), graph: r.graph })
  }
  return [...out.values()]
}

// PoE 1's exchange overview: chaos traded a day by item name. Null when it
// isn't priced in chaos (a changed format), as Scarab flip reads it.
interface ExchangeFeed {
  core?: { primary?: string }
  items?: Array<{ id?: string, name?: string }>
  lines?: Array<{ id?: string, volumePrimaryValue?: number }>
}

export function exchangeVolumes (feed: ExchangeFeed): Map<string, number> | null {
  if (feed.core?.primary !== 'chaos' || !feed.items || !feed.lines) return null
  const names = new Map(feed.items.map(i => [i.id, i.name]))
  const out = new Map<string, number>()
  for (const line of feed.lines) {
    const name = names.get(line.id)
    if (name && typeof line.volumePrimaryValue === 'number' && line.volumePrimaryValue > 0) out.set(name, line.volumePrimaryValue)
  }
  return out
}

// PoE 1's unique pages: what is listed of each unique, in chaos (listings ×
// price), its plain version only (no 5- or 6-link, no relic), a Foulborn copy
// counted with its unique (as Disenchant's listings). poe.ninja has no traded
// count for uniques, so the uniques map is sized by this.
interface UniquePage { lines?: Array<{ name?: unknown, detailsId?: unknown, links?: unknown, listingCount?: unknown, chaosValue?: unknown }> }

export function listedValues (page: UniquePage): Map<string, number> | null {
  if (!Array.isArray(page.lines)) return null
  const out = new Map<string, number>()
  for (const line of page.lines) {
    if (typeof line.name !== 'string' || typeof line.listingCount !== 'number' || typeof line.chaosValue !== 'number') continue
    if (typeof line.links === 'number' && line.links > 0) continue
    if (typeof line.detailsId === 'string' && /-(5l|6l|relic)$/.test(line.detailsId)) continue
    if (!(line.listingCount > 0 && line.chaosValue > 0)) continue
    const name = dataUniqueName(line.name)
    out.set(name, (out.get(name) ?? 0) + line.listingCount * line.chaosValue)
  }
  return out
}

type Sizes = Map<string, { byName: Map<string, number> }>

// PoE 1: the price download's rows joined with the volumes, by type and name.
// A volume for an item of another type (or none at all) is left out; an item
// with several rows takes its plain one. Uniques never: poe.ninja has no
// traded volume for them, and their listed stock would dwarf every traded
// item (hundreds of Headhunters listed at 40k+ each). They have their own map.
export function poe1MapItems (rows: DenseRow[], volumes: Sizes): MapItem[] {
  return join(rows, volumes, type => !type.startsWith('Unique'))
}

// PoE 1 uniques, sized by listed value (listedValues).
export function poe1UniqueItems (rows: DenseRow[], listed: Sizes): MapItem[] {
  return join(rows, listed, type => type.startsWith('Unique'))
}

function join (rows: DenseRow[], sizes: Sizes, keep: (type: string) => boolean): MapItem[] {
  const out: MapItem[] = []
  const byType = new Map<string, Map<string, DenseRow>>()
  for (const r of rows) {
    if (!keep(r.type)) continue
    let names = byType.get(r.type)
    if (!names) byType.set(r.type, names = new Map())
    const had = names.get(r.name)
    if (!had || (had.variant && !r.variant)) names.set(r.name, r)
  }
  for (const [type, { byName }] of sizes) {
    if (!keep(type)) continue
    const names = byType.get(type)
    if (!names) continue
    for (const [name, value] of byName) {
      const r = names.get(name)
      if (!r || !(value > 0)) continue
      out.push({ type, name: r.name, variant: r.variant, chaos: r.chaos, traded: value, change: dayChange(r.graph), graph: r.graph })
    }
  }
  return out
}

// ---- tiles ----

// The biggest items get their own tile, up to MAX_ITEM_TILES and while each is
// at least MIN_ITEM_SHARE of the whole; the rest go in one tile per category,
// and categories under MIN_CATEGORY_SHARE in one Other tile.
export const MAX_ITEM_TILES = 36
export const MIN_ITEM_SHARE = 0.006
export const MIN_CATEGORY_SHARE = 0.002

export function mapTiles (items: MapItem[], labels?: Record<string, string>): MapTile[] {
  const list = items.filter(i => i.traded > 0 && Number.isFinite(i.traded)).sort((a, b) => b.traded - a.traded)
  const total = list.reduce((n, i) => n + i.traded, 0)
  if (!total) return []
  const tiles: MapTile[] = []
  const rest = new Map<string, MapItem[]>()
  for (const item of list) {
    if (tiles.length < MAX_ITEM_TILES && item.traded >= total * MIN_ITEM_SHARE) {
      tiles.push({ kind: 'item', key: `${item.type}\u0000${item.name}\u0000${item.variant}`, item, value: item.traded, change: item.change })
    } else {
      const group = rest.get(item.type)
      if (group) group.push(item)
      else rest.set(item.type, [item])
    }
  }
  const category = (type: string, group: MapItem[]): MapTile => ({
    kind: 'category', key: `cat\u0000${type}`, type, label: categoryLabel(type, labels), count: group.length, value: group.reduce((n, i) => n + i.traded, 0), change: weightedChange(group)
  })
  const small: Array<[string, MapItem[]]> = []
  for (const [type, group] of rest) {
    if (group.reduce((n, i) => n + i.traded, 0) < total * MIN_CATEGORY_SHARE) small.push([type, group])
    else tiles.push(category(type, group))
  }
  // One small category shows as itself; two or more share an Other tile.
  if (small.length === 1) tiles.push(category(...small[0]))
  const other = small.length > 1 ? small.flatMap(([, g]) => g) : []
  if (other.length) {
    tiles.push({ kind: 'other', key: 'other', label: 'Other', count: other.length, value: other.reduce((n, i) => n + i.traded, 0), change: weightedChange(other) })
  }
  return tiles.sort((a, b) => b.value - a.value)
}

// A group's move: each item's 24h change weighted by what trades of it.
export function weightedChange (items: MapItem[]): number | null {
  let sum = 0
  let weight = 0
  for (const i of items) {
    if (i.change == null || !Number.isFinite(i.change)) continue
    sum += i.change * i.traded
    weight += i.traded
  }
  return weight > 0 ? sum / weight : null
}

// ---- colour ----

// The colour scale's ends: a move of 20% or more either way is full colour.
export const CHANGE_CLAMP = 20
// How much of the up/down colour a full move mixes into the tile's ground.
const MAX_MIX = 55

export interface ChangeTone { tone: 'up' | 'down' | 'flat', strength: number }

// Where a 24h change (in %) sits on the red-neutral-green scale: strength 0
// (no move, or none known) to 1 (±20% or more).
export function changeTone (change: number | null): ChangeTone {
  if (change == null || !Number.isFinite(change) || change === 0) return { tone: 'flat', strength: 0 }
  const strength = Math.min(1, Math.abs(change) / CHANGE_CLAMP)
  return { tone: change > 0 ? 'up' : 'down', strength }
}

// The tile's background, from the theme's own up/down colours.
export function tileBackground (change: number | null): string {
  const { tone, strength } = changeTone(change)
  if (tone === 'flat') return 'var(--w-panel-3)'
  const pct = Math.round(strength * MAX_MIX)
  return `color-mix(in srgb, var(--w-${tone}) ${pct}%, var(--w-panel-3))`
}

// ---- layout ----

export interface Rect { x: number, y: number, w: number, h: number }

// A squarified treemap (Bruls, Huizing and van Wijk): each value gets an area
// in proportion, laid out in rows along the box's short side so the tiles stay
// as close to square as they can. Biggest first; zero and negative values
// get no tile.
export function squarify<T> (items: T[], valueOf: (item: T) => number, box: Rect): Array<{ item: T } & Rect> {
  const list = items.map(item => ({ item, v: valueOf(item) }))
    .filter(e => e.v > 0 && Number.isFinite(e.v))
    .sort((a, b) => b.v - a.v)
  const total = list.reduce((n, e) => n + e.v, 0)
  if (!total || !(box.w > 0) || !(box.h > 0)) return []
  const scale = box.w * box.h / total
  const areas = list.map(e => e.v * scale)
  const out: Array<{ item: T } & Rect> = []
  let { x, y, w, h } = box
  let i = 0
  while (i < list.length) {
    const side = Math.min(w, h)
    let end = i + 1
    let rowSum = areas[i]
    while (end < list.length && worst(areas, i, end + 1, rowSum + areas[end], side) <= worst(areas, i, end, rowSum, side)) {
      rowSum += areas[end]
      end++
    }
    // The last row takes what is left, so rounding never leaves a gap.
    const last = end === list.length
    if (w >= h) {
      const cw = last ? w : rowSum / h
      let cy = y
      for (let k = i; k < end; k++) {
        const ch = k === end - 1 ? y + h - cy : areas[k] / cw
        out.push({ item: list[k].item, x, y: cy, w: cw, h: ch })
        cy += ch
      }
      x += cw
      w -= cw
    } else {
      const rh = last ? h : rowSum / w
      let cx = x
      for (let k = i; k < end; k++) {
        const cw = k === end - 1 ? x + w - cx : areas[k] / rh
        out.push({ item: list[k].item, x: cx, y, w: cw, h: rh })
        cx += cw
      }
      y += rh
      h -= rh
    }
    i = end
  }
  return out
}

// The worst aspect ratio in a row of areas[from..to) laid along `side`.
function worst (areas: number[], from: number, to: number, sum: number, side: number): number {
  let max = 0
  let min = Infinity
  for (let k = from; k < to; k++) {
    if (areas[k] > max) max = areas[k]
    if (areas[k] < min) min = areas[k]
  }
  const s2 = sum * sum
  const side2 = side * side
  return Math.max(side2 * max / s2, s2 / (side2 * min))
}
