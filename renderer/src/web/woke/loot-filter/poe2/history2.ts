// PoE 2's History page: every change to your edits (step looks, item moves,
// own rules) as a list you can step back and forward through, kept in its own
// file (<userData>/woke-docs/loot-filter/history-poe2.json) beside PoE 1's,
// never mixed with it. A step keeps whole snapshots: PoE 2's edits are small.
import type { OwnRule } from '../rules'
import { describeCondition, POE2_CONDITION_KINDS } from '../rules'
import { clampPatch, isRule2, normalizeLooks } from './edits'
import type { StylePatch } from '../edits'
import { lookChanges, normalizeLook } from '../look'
import type { Look } from '../look'
import { normalizeCharms2 } from './charms2'
import type { Charms2 } from './charms2'
import { normalizeGearRanks2, rankName } from './gear2'
import type { GearRanks2 } from './gear2'
import { normalizeWeights2 } from './weights2'
import type { Weights2 } from './weights2'
import type { Move2, Vis2 } from './edits'

export const HISTORY2_DOC = { collection: 'loot-filter', key: 'history-poe2' } as const
export const HISTORY2_SIZE = 50
// Changes to one rule this close together are one step (typing a name).
export const HISTORY2_MERGE_MS = 5000

export interface Snap2 {
  vis: Record<string, Vis2>
  moves: Move2[]
  rules: OwnRule[]
  // Step looks and the whole filter's look (absent in steps kept before them).
  looks?: Record<string, StylePatch>
  look?: Look
  charms?: Charms2
  gearRanks?: GearRanks2
  weights?: Weights2
}

export interface HStep2 {
  ts: number
  // Steps with the same key this close together merge into one.
  key: string
  before: Snap2
  after: Snap2
}

export interface History2 {
  steps: HStep2[]
  // How many steps are in effect; the rest can be redone.
  at: number
}

export const emptyHistory2 = (): History2 => ({ steps: [], at: 0 })

export function snap2 (s: Snap2): Snap2 {
  return JSON.parse(JSON.stringify({ vis: s.vis, moves: s.moves, rules: s.rules, looks: Object.fromEntries(Object.entries(s.looks ?? {}).map(([k, p]) => [k, clampPatch(p)])), look: normalizeLook(s.look), charms: normalizeCharms2(s.charms), gearRanks: normalizeGearRanks2(s.gearRanks), weights: normalizeWeights2(s.weights) }))
}

const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b)

function goodSnap (x: unknown): x is Snap2 {
  const s = x as Snap2 | null
  return Boolean(s && typeof s === 'object' && s.vis && typeof s.vis === 'object' &&
    Object.values(s.vis).every(v => v === 'Show' || v === 'Hide') &&
    Array.isArray(s.moves) && s.moves.every(m => m && typeof m.type === 'string' && typeof m.base === 'string' && typeof m.to === 'string') &&
    Array.isArray(s.rules) && s.rules.every(isRule2) &&
    (s.looks === undefined || Object.keys(normalizeLooks(s.looks)).length === Object.keys(s.looks).length) &&
    (s.look === undefined || (typeof s.look === 'object' && s.look !== null)))
}

// A saved history, or a new one if it's damaged (steps apply as they are, so
// one bad step can't be skipped).
export function normalizeHistory2 (raw: unknown): History2 {
  const x = raw as Partial<History2> | null
  if (!x || !Array.isArray(x.steps)) return emptyHistory2()
  if (!x.steps.every(s => s && typeof s.ts === 'number' && typeof s.key === 'string' && goodSnap(s.before) && goodSnap(s.after))) return emptyHistory2()
  const steps = x.steps.slice(-HISTORY2_SIZE)
  const at = typeof x.at === 'number' ? Math.max(0, Math.min(steps.length, Math.round(x.at))) : steps.length
  return { steps, at }
}

// What makes a change merge with the one before: the same rule edited, or the
// same step's look changed. Anything else is its own step.
function mergeKey (before: Snap2, after: Snap2): string {
  const sameEdits = same(before.vis, after.vis) && same(before.moves, after.moves) && same(before.rules, after.rules) &&
    same(normalizeCharms2(before.charms), normalizeCharms2(after.charms)) &&
    same(normalizeGearRanks2(before.gearRanks), normalizeGearRanks2(after.gearRanks)) &&
    same(normalizeWeights2(before.weights), normalizeWeights2(after.weights))
  const sameLook = same(normalizeLook(before.look), normalizeLook(after.look))
  // A slider dragged, or one step's look changed bit by bit: one step.
  if (sameEdits && !sameLook && same(before.looks ?? {}, after.looks ?? {})) return 'look'
  if (sameEdits && sameLook) {
    const keys = [...new Set([...Object.keys(before.looks ?? {}), ...Object.keys(after.looks ?? {})])].filter(k => !same(before.looks?.[k], after.looks?.[k]))
    if (keys.length === 1) return `look:${keys[0]}`
  }
  if (same(before.vis, after.vis) && same(before.moves, after.moves) && before.rules.length === after.rules.length) {
    const changed = after.rules.filter((r, i) => !same(r, before.rules[i]))
    if (changed.length === 1 && before.rules[after.rules.indexOf(changed[0])]?.id === changed[0].id) return `rule:${changed[0].id}`
  }
  return `t${Math.random().toString(36).slice(2, 8)}`
}

// A change happened: drop what could be redone, add (or merge) the step.
export function record2 (h: History2, before: Snap2, after: Snap2, now = Date.now()): History2 {
  if (same(before, after)) return h
  const steps = h.steps.slice(0, h.at)
  const key = mergeKey(before, after)
  const last = steps[steps.length - 1]
  if (last && last.key === key && now - last.ts < HISTORY2_MERGE_MS) {
    steps[steps.length - 1] = { ...last, ts: now, after: snap2(after) }
  } else {
    steps.push({ ts: now, key, before: snap2(before), after: snap2(after) })
  }
  const kept = steps.slice(-HISTORY2_SIZE)
  return { steps: kept, at: kept.length }
}

// The edits as they were with `at` steps in effect.
export function snapAt (h: History2, at: number): Snap2 | null {
  if (at <= 0) return h.steps[0] ? snap2(h.steps[0].before) : null
  const s = h.steps[Math.min(at, h.steps.length) - 1]
  return s ? snap2(s.after) : null
}

// ---- words ----

export interface Change2 { where: string, what: string, item?: string }

// `stepName`: a step key (`type|tier`) as the editor names it.
export function changes2 (before: Snap2, after: Snap2, stepName: (key: string) => string): Change2[] {
  const out: Change2[] = []
  const keys = new Set([...Object.keys(before.vis), ...Object.keys(after.vis)])
  for (const k of [...keys].sort()) {
    const a = before.vis[k]
    const b = after.vis[k]
    if (a === b) continue
    out.push({ where: stepName(k), what: b === 'Hide' ? 'hidden' : b === 'Show' ? 'shown' : 'back to NeverSink' })
  }
  const moveKey = (m: Move2) => `${m.type}|${m.base}`
  const was = new Map(before.moves.map(m => [moveKey(m), m]))
  const now = new Map(after.moves.map(m => [moveKey(m), m]))
  for (const [k, m] of now) {
    if (was.get(k)?.to === m.to) continue
    out.push({ where: m.base, item: m.base, what: `moved to ${stepName(`${m.type}|${m.to}`)}` })
  }
  for (const [k, m] of was) {
    if (!now.has(k)) out.push({ where: m.base, item: m.base, what: 'back where NeverSink has it' })
  }
  const oldRules = new Map(before.rules.map(r => [r.id, r]))
  const newRules = new Map(after.rules.map(r => [r.id, r]))
  for (const r of after.rules) {
    const o = oldRules.get(r.id)
    if (!o) { out.push({ where: `Rule “${r.name}”`, what: 'added' }); continue }
    if (same(o, r)) continue
    out.push({ where: `Rule “${r.name}”`, what: ruleChange(o, r) })
  }
  for (const r of before.rules) {
    if (!newRules.has(r.id)) out.push({ where: `Rule “${r.name}”`, what: 'removed' })
  }
  const lb = before.looks ?? {}
  const la = after.looks ?? {}
  for (const k of [...new Set([...Object.keys(lb), ...Object.keys(la)])].sort()) {
    if (same(lb[k], la[k])) continue
    out.push({ where: stepName(k), what: la[k] ? 'look changed' : 'look back to NeverSink' })
  }
  const ob = normalizeLook(before.look)
  const oa = normalizeLook(after.look)
  if (!same(ob, oa)) out.push({ where: 'Style', what: lookChanges(oa) ? `text ${oa.size}%, background ${oa.background}%, colour ${oa.colour}%` : "back to NeverSink's look" })
  const cb = normalizeCharms2(before.charms)
  const ca = normalizeCharms2(after.charms)
  for (const k of [...new Set([...Object.keys(cb.bases), ...Object.keys(ca.bases)])].sort()) {
    if (cb.bases[k] === ca.bases[k]) continue
    out.push({ where: k, item: k, what: ca.bases[k] === 'Show' ? 'always shown' : ca.bases[k] === 'Hide' ? 'always hidden' : 'back to NeverSink' })
  }
  const gb = normalizeGearRanks2(before.gearRanks)
  const ga = normalizeGearRanks2(after.gearRanks)
  for (const k of [...new Set([...Object.keys(gb), ...Object.keys(ga)])].sort()) {
    if (gb[k] === ga[k]) continue
    out.push({ where: k, item: k, what: ga[k] != null ? `ranked ${rankName(ga[k])}` : "back to NeverSink's rank" })
  }
  const wb = normalizeWeights2(before.weights)
  const wa = normalizeWeights2(after.weights)
  if (!same(wb, wa)) out.push({ where: 'Weights', what: wa.on !== wb.on ? (wa.on ? 'switched on' : 'switched off') : `line ${wa.line}, points changed` })
  if (cb.quality !== ca.quality) out.push({ where: 'Flasks and charms', what: ca.quality != null ? `shown from ${ca.quality}% quality` : 'quality rule off' })
  if (!out.length && !same(before.rules.map(r => r.id), after.rules.map(r => r.id))) out.push({ where: 'Your rules', what: 'order changed' })
  return out
}

function ruleChange (o: OwnRule, r: OwnRule): string {
  const bits: string[] = []
  if (o.on !== r.on) bits.push(r.on ? 'switched on' : 'switched off')
  if (o.name !== r.name) bits.push(`renamed from “${o.name}”`)
  if (!same(o.conditions, r.conditions)) {
    const desc = r.conditions.filter(c => c.values.length).map(c => describeCondition(c, POE2_CONDITION_KINDS)).join(' · ')
    bits.push(desc ? `when ${desc}` : 'conditions changed')
  }
  if (o.visibility !== r.visibility) bits.push(r.visibility === 'Hide' ? 'hides' : 'shows')
  if (!same(o.patch, r.patch)) bits.push('look changed')
  return bits.join(', ') || 'changed'
}
