// PoE 2's loot filter changes as a code to paste to a friend (or yourself on
// another PC): step changes, item moves, your rules and the waystone tier
// ladder. NeverSink's version, style and strictness, the file name and the
// reload settings stay out. Its own prefix (WOKE2F1.), so neither game's
// editor takes the other's code.
import { POE2_PREFIXES, packCode, unpackCode } from '../share'
import type { OwnRule } from '../rules'
import type { LadderStep } from '../strictness'
import { isRule2, normalizeLooks, normalizePoe2Loot } from './edits'
import type { StylePatch } from '../edits'
import { lookChanges, normalizeLook } from '../look'
import type { Look } from '../look'
import { charmsCount, normalizeCharms2 } from './charms2'
import type { Charms2 } from './charms2'
import { normalizeGearRanks2 } from './gear2'
import type { GearRanks2 } from './gear2'
import { normalizeWeights2, weightsOn } from './weights2'
import type { Weights2 } from './weights2'
import type { Move2, Poe2LootState, Vis2 } from './edits'

export type SharePart2 = 'vis' | 'moves' | 'rules' | 'looks' | 'charms' | 'gear' | 'ladder'

export const SHARE_PARTS2: Array<{ key: SharePart2, label: string }> = [
  { key: 'vis', label: 'Shown and hidden steps' },
  { key: 'moves', label: 'Items moved to another step' },
  { key: 'rules', label: 'Your rules' },
  { key: 'looks', label: 'Step looks and Style' },
  { key: 'charms', label: 'Flasks and charms' },
  { key: 'gear', label: 'Gear ranks and Weights' },
  { key: 'ladder', label: 'Strictness by waystone tier' }
]

export interface Shared2 {
  vis?: Record<string, Vis2>
  moves?: Move2[]
  rules?: OwnRule[]
  looks?: { steps: Record<string, StylePatch>, look: Look }
  charms?: Charms2
  gear?: { ranks: GearRanks2, weights: Weights2 }
  ladder?: { on: boolean, ladder: LadderStep[] }
}

export function partsOf (s: Poe2LootState, parts: ReadonlySet<SharePart2>): Shared2 {
  const out: Shared2 = {}
  const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))
  if (parts.has('vis')) out.vis = copy(s.vis)
  if (parts.has('moves')) out.moves = copy(s.moves)
  if (parts.has('rules')) out.rules = copy(s.rules)
  if (parts.has('charms')) out.charms = copy(s.charms)
  if (parts.has('gear')) out.gear = { ranks: copy(s.gearRanks), weights: copy(s.weights) }
  if (parts.has('looks')) out.looks = { steps: copy(s.looks), look: copy(s.look) }
  if (parts.has('ladder')) out.ladder = { on: s.auto.on, ladder: copy(s.auto.ladder) }
  return out
}

export function partCount (c: Shared2, key: SharePart2): number {
  switch (key) {
    case 'vis': return Object.keys(c.vis ?? {}).length
    case 'moves': return c.moves?.length ?? 0
    case 'rules': return c.rules?.length ?? 0
    case 'charms': return charmsCount(c.charms)
    case 'gear': return c.gear ? Object.keys(c.gear.ranks).length + (weightsOn(c.gear.weights) ? 1 : 0) : 0
    case 'looks': return c.looks ? Object.keys(c.looks.steps).length + (lookChanges(c.looks.look) ? 1 : 0) : 0
    case 'ladder': return c.ladder ? 1 : 0
  }
}

export function partsIn (c: Shared2): SharePart2[] {
  return SHARE_PARTS2.map(p => p.key).filter(k => c[k] !== undefined)
}

export async function encode2 (c: Shared2): Promise<string> {
  return packCode({ v: 1, game: 'poe2', ...c }, POE2_PREFIXES)
}

// Throws with a message a player can act on.
export async function decode2 (code: string): Promise<Shared2> {
  const text = code.trim()
  if (/^WOKEF[01]\./.test(text.replace(/\s+/g, ''))) throw new Error('That is a PoE 1 loot filter code: import it in PoE 1')
  const raw = await unpackCode(text, POE2_PREFIXES).catch((e: Error & { notCode?: boolean }) => {
    throw new Error(e.notCode ? NOT_CODE : e.message)
  })
  if (!raw) throw new Error(NOT_CODE)
  if (raw.v !== 1) throw new Error('That code is from a newer version of the toolkit')
  // The config's own checks, on the parts the code holds.
  const clean = normalizePoe2Loot({ vis: raw.vis, moves: raw.moves, auto: raw.ladder })
  const out: Shared2 = {}
  if (raw.vis !== undefined) out.vis = clean.vis
  if (raw.moves !== undefined) out.moves = clean.moves.filter(m => !/["\r\n]/.test(m.base + m.type + m.to))
  if (raw.rules !== undefined) out.rules = Array.isArray(raw.rules) ? raw.rules.filter(isRule2) : []
  if (raw.charms !== undefined) out.charms = normalizeCharms2(raw.charms)
  if (raw.gear !== undefined) {
    const g = (raw.gear ?? {}) as { ranks?: unknown, weights?: unknown }
    out.gear = { ranks: normalizeGearRanks2(g.ranks), weights: normalizeWeights2(g.weights) }
  }
  if (raw.looks !== undefined) out.looks = { steps: normalizeLooks((raw.looks as { steps?: unknown } | null)?.steps), look: normalizeLook((raw.looks as { look?: Partial<Look> } | null)?.look) }
  if (raw.ladder !== undefined) out.ladder = { on: clean.auto.on, ladder: clean.auto.ladder }
  return out
}

const NOT_CODE = 'That isn\'t a PoE 2 loot filter code (it starts with WOKE2F1.)'

// The parts ticked, in place of yours (History's Undo takes it back).
export function applyShared2 (s: Poe2LootState, c: Shared2, parts: ReadonlySet<SharePart2>): void {
  if (parts.has('vis') && c.vis) s.vis = { ...c.vis }
  if (parts.has('moves') && c.moves) s.moves = c.moves.map(m => ({ ...m }))
  if (parts.has('rules') && c.rules) {
    s.rules = c.rules.map((r, i) => ({ ...JSON.parse(JSON.stringify(r)), id: i + 1 }))
  }
  if (parts.has('charms') && c.charms) s.charms = normalizeCharms2(c.charms)
  if (parts.has('gear') && c.gear) {
    s.gearRanks = normalizeGearRanks2(c.gear.ranks)
    s.weights = normalizeWeights2(c.gear.weights)
  }
  if (parts.has('looks') && c.looks) {
    s.looks = JSON.parse(JSON.stringify(c.looks.steps))
    s.look = { ...c.looks.look }
  }
  if (parts.has('ladder') && c.ladder) {
    s.auto.on = c.ladder.on
    s.auto.ladder = c.ladder.ladder.map(x => ({ ...x }))
    s.auto.paused = false
  }
}

export function describeShared2 (c: Shared2): string {
  const bits: string[] = []
  const n = (k: SharePart2, one: string, many: string) => {
    const x = partCount(c, k)
    if (x) bits.push(`${x} ${x === 1 ? one : many}`)
  }
  n('vis', 'step change', 'step changes')
  n('moves', 'moved item', 'moved items')
  n('rules', 'own rule', 'own rules')
  n('looks', 'look change', 'look changes')
  n('charms', 'flask or charm choice', 'flask and charm choices')
  n('gear', 'gear rank or weights change', 'gear rank and weights changes')
  if (c.ladder) bits.push(c.ladder.on ? 'a waystone tier ladder' : 'tier ladder off')
  return bits.join(', ') || 'nothing'
}
