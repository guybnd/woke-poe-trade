// PoE 2 1.0 before NeverSink has a 1.0 filter: what the written filter adds
// so 1.0's gear follows Strictness (Guy's picks `newbases` and `newweapons`).
//
// - New gear bases: NeverSink 0.10.4a ranks none of 1.0's new rare bases, so
//   they all fall to its bottom rank and hide at Strict in maps. Each takes its
//   rank from NeverSink 2 1.0.0 (scripts/poe2-seed-base-ranks.mjs; before that
//   file, its nearest 0.5 base's, scripts/poe2-launch-base-ranks.mjs), kept in
//   shadow/base-ranks2.json under "estimated", applied like a Gear page rank
//   under yours.
// - New weapon classes: 0.10.4a names no swords, daggers, axes or flails, so
//   their drops fall to its "unknown item" rule at every Strictness. They join
//   every class list that names maces, one-handed beside One Hand Maces and
//   two-handed beside Two Hand Maces, so they show and hide as maces do.
//
// NeverSink's own answers win: a base it ranks keeps its rank, a class it
// names is left to it, and a filter that already knows 1.0's classes gets
// neither. Pure, for the tests.
import type { FilterDoc } from '../parse'
import { nsRanks } from './gear2'
import RANKS2 from './shadow/base-ranks2.json'

interface Estimates { estimated?: string[], estimatedFrom?: Record<string, string>, r1: string[], r2: string[], r3: string[], r4: string[] }
const R = RANKS2 as unknown as Estimates

export interface Estimate2 { rank: number, from: string | null }

// Every estimate in the app, base → rank and the 0.5 base it took it from.
export const ESTIMATES2: ReadonlyMap<string, Estimate2> = new Map((R.estimated ?? []).flatMap(base => {
  const rank = [R.r1, R.r2, R.r3, R.r4].findIndex(l => l.includes(base)) + 1
  return rank > 0 ? [[base, { rank, from: R.estimatedFrom?.[base] ?? null }] as const] : []
}))

// Classes only 1.0 has (0.5's Shields split in three; swords, daggers and
// axes came back). A NeverSink file that names one knows 1.0.
const CLASSES_1_0 = ['Tower Shields', 'Targes', 'Crest Shields', 'Daggers', 'One Hand Swords', 'Two Hand Swords', 'One Hand Axes', 'Two Hand Axes']

const classLists = (doc: FilterDoc) => doc.blocks.flatMap(b => b.conditions.filter(c => c.key === 'Class'))

// Read on NeverSink's file as it came (before 0.5's "Shields" is swapped for
// 1.0's three shield classes).
export function knowsV1 (doc: FilterDoc): boolean {
  return classLists(doc).some(c => c.values.some(v => CLASSES_1_0.includes(v)))
}

// The estimates this file takes: none once NeverSink knows 1.0, and never for
// a base NeverSink ranks (in any rank list, off at this strictness or not).
export function launchRanks2 (doc: FilterDoc, nsKnowsV1 = knowsV1(doc)): Map<string, Estimate2> {
  const out = new Map<string, Estimate2>()
  if (nsKnowsV1) return out
  const ns = nsRanks(doc)
  for (const [base, e] of ESTIMATES2) if (!ns.has(base)) out.set(base, e)
  return out
}

// Weapon classes that drop in 1.0 and NeverSink 0.10.4a never names, by the
// mace class they go beside.
export const NEW_WEAPON_CLASSES: Readonly<Record<string, readonly string[]>> = {
  'One Hand Maces': ['Daggers', 'One Hand Swords', 'One Hand Axes', 'Flails'],
  'Two Hand Maces': ['Two Hand Swords', 'Two Hand Axes']
}

// Adds them to every class list that names maces (rules that are off at this
// strictness too, so another level reads the same). Only classes the game
// knows (`known`; none without the game's list) and NeverSink names nowhere.
// Mutates `doc` (a copy); returns how many lists changed.
export function addNewWeaponClasses (doc: FilterDoc, known: (cls: string) => boolean, nsKnowsV1 = knowsV1(doc)): number {
  if (nsKnowsV1) return 0
  const named = new Set(classLists(doc).flatMap(c => c.values))
  const add = Object.fromEntries(Object.entries(NEW_WEAPON_CLASSES).map(([mace, list]) => [mace, list.filter(c => !named.has(c) && known(c))]))
  let changed = 0
  for (const b of doc.blocks) {
    if (b.added) continue
    let touched = false
    b.conditions = b.conditions.map(c => {
      if (c.key !== 'Class' || !['', '=', '=='].includes(c.op)) return c
      const extra = Object.entries(add).flatMap(([mace, list]) => c.values.includes(mace) ? list : []).filter(v => !c.values.includes(v))
      if (!extra.length) return c
      touched = true
      return { ...c, values: [...c.values, ...extra].sort() }
    })
    if (touched) { b.dirty = true; changed++ }
  }
  return changed
}
