// Base ranks (Gear tab): our three ranks of rare bases, your build's bases and
// Never, and the bases you moved between them.
import { baseRankTable } from './base-ranks'
import { isPatch } from './edits'
import type { StylePatch } from './edits'

export type GearRow = 'build' | 'exotic' | 'r1' | 'r2' | 'r3' | 'any'
export type Rank = 'r1' | 'r2' | 'r3'
export type Lane = Rank | 'none' | 'never'
type GearRarity = 'magic' | 'rare'

const GEAR_ROWS: GearRow[] = ['build', 'exotic', 'r1', 'r2', 'r3', 'any']
export const RANKS: Rank[] = ['r1', 'r2', 'r3']
const SHOW_FROM = [0, 1, 2, 3, 4, 5]
const NO_TIER = 1
const QUALITY_STEPS = [0, 21, 24, 28, 30]

const SLOT_KEYS = ['body', 'armour', 'offhand', 'jewellery', 'weapon'] as const
const SLOT_ROWS: GearRow[] = ['build', 'r1', 'r2', 'r3', 'any']
type SlotLines = Partial<Record<GearRow, Partial<Record<typeof SLOT_KEYS[number], Record<GearRarity, number>>>>>

export interface GearSettings {
  // `on`, `show`, `quality`, `look` and `slots` were the old drop tiers table
  // of a filter file. Nothing reads them, but they stay in the settings as they
  // are: a saved filter would read as changed without them.
  on: boolean
  show: Record<GearRow, Record<GearRarity, number>>
  quality: { on: boolean, min: Record<GearRow, number> }
  // Base -> lane, over our own ranks. 'none' is no rank (any base).
  moves: Record<string, Lane>
  // Build lane: the PoB build's rare bases (auto), plus your own, minus removed.
  build: { auto: boolean, extra: string[], removed: string[] }
  look: { rarityText: boolean, magic: StylePatch, rare: StylePatch, quality: StylePatch }
  slots: SlotLines
}

export function defaultGear (): GearSettings {
  return {
    on: false,
    show: {
      build: { magic: 0, rare: 0 },
      exotic: { magic: 0, rare: 0 },
      r1: { magic: 3, rare: 3 },
      r2: { magic: 4, rare: 4 },
      r3: { magic: 5, rare: 5 },
      any: { magic: 4, rare: 4 }
    },
    quality: { on: false, min: { build: 21, exotic: 0, r1: 24, r2: 24, r3: 28, any: 30 } },
    moves: {},
    build: { auto: true, extra: [], removed: [] },
    look: { rarityText: true, magic: {}, rare: {}, quality: {} },
    slots: {}
  }
}

const LANES: Lane[] = ['r1', 'r2', 'r3', 'none', 'never']

// A base name from a saved config or a share code ends up quoted in the
// filter: a quote or a line break would write rules of its own.
const safeName = (s: string) => s.length > 0 && s.length <= 200 && !/["\r\n]/.test(s)

export function normalizeGear (g: Partial<GearSettings> | undefined): GearSettings {
  const d = defaultGear()
  const pick = (v: unknown, steps: number[], dflt: number) => typeof v === 'number' && steps.includes(v) ? v : dflt
  const show = {} as GearSettings['show']
  const min = {} as GearSettings['quality']['min']
  for (const row of GEAR_ROWS) {
    show[row] = {
      magic: pick(g?.show?.[row]?.magic, SHOW_FROM, d.show[row].magic),
      rare: pick(g?.show?.[row]?.rare, SHOW_FROM, d.show[row].rare)
    }
    min[row] = pick(g?.quality?.min?.[row], QUALITY_STEPS, d.quality.min[row])
  }
  // The first builds had an on/off switch for exotics at any drop tier.
  if ((g as { exoticAlways?: unknown } | undefined)?.exoticAlways === true && !g?.show?.exotic) show.exotic = { magic: NO_TIER, rare: NO_TIER }
  const slots: SlotLines = {}
  for (const row of SLOT_ROWS) {
    for (const slot of SLOT_KEYS) {
      const v = g?.slots?.[row]?.[slot]
      if (!v || typeof v !== 'object') continue
      ;(slots[row] ??= {})[slot] = { magic: pick(v.magic, SHOW_FROM, show[row].magic), rare: pick(v.rare, SHOW_FROM, show[row].rare) }
    }
  }
  const moves: Record<string, Lane> = {}
  if (g?.moves && typeof g.moves === 'object') {
    for (const [base, lane] of Object.entries(g.moves)) if (LANES.includes(lane) && safeName(base)) moves[base] = lane
  }
  const strings = (v: unknown) => Array.isArray(v) ? [...new Set(v.filter((x): x is string => typeof x === 'string' && safeName(x)))] : []
  return {
    on: typeof g?.on === 'boolean' ? g.on : false,
    show,
    quality: { on: typeof g?.quality?.on === 'boolean' ? g.quality.on : false, min },
    moves,
    build: {
      auto: typeof g?.build?.auto === 'boolean' ? g.build.auto : true,
      extra: strings(g?.build?.extra),
      removed: strings(g?.build?.removed)
    },
    slots,
    look: {
      rarityText: typeof g?.look?.rarityText === 'boolean' ? g.look.rarityText : true,
      magic: isPatch(g?.look?.magic) ? { ...g!.look!.magic } : {},
      rare: isPatch(g?.look?.rare) ? { ...g!.look!.rare } : {},
      quality: isPatch(g?.look?.quality) ? cleanMark(g!.look!.quality) : {}
    }
  }
}

// Only what the old table's over-quality mark could set.
function cleanMark (p: StylePatch): StylePatch {
  const out: StylePatch = {}
  for (const k of ['border', 'sound', 'effect', 'icon'] as const) if (p[k] !== undefined) (out as Record<string, unknown>)[k] = p[k]
  return out
}

// Our exotic bases (base-ranks.ts): base -> the tiers that list it.
export function exoticBases (): Map<string, string[]> {
  const out = new Map<string, string[]>()
  const t = baseRankTable()
  for (const v of t.x1) out.set(v, ['exotic_valuable'])
  for (const v of t.x2) if (!out.has(v)) out.set(v, ['exotic'])
  return out
}

// ---- Lanes ------------------------------------------------------------------

export function laneOf (g: Pick<GearSettings, 'moves'>, base: string): Lane {
  const moved = g.moves[base]
  if (moved) return moved
  const ranks = baseRankTable()
  return RANKS.find(r => ranks[r].includes(base)) ?? 'none'
}

export function rankLists (g: GearSettings): Record<Rank, string[]> & { never: string[] } {
  const out = { r1: [] as string[], r2: [] as string[], r3: [] as string[], never: [] as string[] }
  const seen = new Set<string>()
  const put = (base: string) => {
    if (seen.has(base)) return
    seen.add(base)
    const lane = laneOf(g, base)
    if (lane === 'none') return
    out[lane].push(base)
  }
  const ranks = baseRankTable()
  for (const r of RANKS) ranks[r].forEach(put)
  Object.keys(g.moves).sort().forEach(put)
  return out
}

export function buildBases (g: GearSettings, auto: string[]): string[] {
  const list = g.build.auto ? [...auto, ...g.build.extra] : [...g.build.extra]
  const removed = new Set(g.build.removed)
  return [...new Set(list)].filter(b => !removed.has(b) && g.moves[b] !== 'never').sort()
}
