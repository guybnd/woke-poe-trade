// A base's rank in Rare weights, as the Alt+F card reads and changes it.
import { EXTRA_MAX } from './weight-settings'
import { exoticBases, laneOf } from './gear'
import type { Lane } from './gear'
import type { GearMove } from './gear-drop'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { ItemFacts } from './item-facts'
import { baseRanks, filterBases, ilvlSteps } from './weights'
import type { BaseRow, RankKey, WeightItem } from './weights'
import { pastedRare } from './weight-samples'

// The item as the weights see it, or null when they don't decide it. An
// identified rare scores by its mods on top of its base (idRareTerms): only
// with `id`.
export function weightRow (store: LootFilterStore, config: LootFilterWidget, facts: ItemFacts, id = false): { row: BaseRow, it: WeightItem } | null {
  const w = config.presets.weights
  if (!w.on || (facts.itemLevel ?? 0) < ilvlSteps().i68) return null
  if (facts.rarity === 'Rare' && !!facts.identified !== id) return null
  const bases = store.weightBases.value.length ? store.weightBases.value : (store.doc.value ? filterBases(store.doc.value, w.ranks, w.extra) : [])
  return pastedRare(facts, bases)
}

// One rank list (Guy's pick, 2026-11-28): a move on Loot filter › Base ranks
// sets the base's rank on Equipment › Rare gear too. Exotic bases keep
// theirs.
function moveWeightRanks (store: LootFilterStore, config: LootFilterWidget, bases: readonly string[], lane: Lane) {
  const to: RankKey = lane === 'none' ? 'r0' : lane
  const doc = store.doc.value
  if (!doc) return
  const filter = new Map(filterBases(doc).map(r => [r.name, r.rank]))
  const moved = bases.filter(b => { const was = filter.get(b); return was && was !== 'x1' && was !== 'x2' })
  const rest = Object.entries(config.presets.weights.ranks).filter(([n]) => !moved.includes(n))
  config.presets.weights.ranks = Object.fromEntries([...rest, ...moved.filter(b => filter.get(b) !== to).map(b => [b, to])])
}

// A move on Base ranks. Never is a mode of its own on top of the base's rank;
// any other move takes it off again.
export function moveOnRanks (store: LootFilterStore, config: LootFilterWidget, bases: readonly string[], lane: GearMove) {
  const { gear, weights } = config.presets
  const modes = Object.entries(weights.bases ?? {}).filter(([b, m]) => !(bases.includes(b) && (lane === 'never' || m === 'never')))
  weights.bases = Object.fromEntries(lane === 'never' ? [...modes, ...bases.map(b => [b, 'never' as const] as const)] : modes)
  if (lane === 'never') return
  if (isExoticLane(lane)) {
    const exotic = exoticBases()
    moveExotics(store, config, bases.filter(b => exotic.has(b)), lane)
    return
  }
  gear.moves = Object.fromEntries([
    ...Object.entries(gear.moves).filter(([b]) => !bases.includes(b)),
    // Back at its own rank: no move to remember.
    ...bases.filter(b => laneOf({ moves: {} }, b) !== lane).map(b => [b, lane] as const)
  ])
  moveWeightRanks(store, config, bases, lane)
}

export const neverBases = (config: LootFilterWidget): string[] => Object.entries(config.presets.weights.bases ?? {}).filter(([, m]) => m === 'never').map(([b]) => b)

// The bases Reset ranks puts back.
export const movedBases = (config: LootFilterWidget): string[] => [...new Set([...Object.keys(config.presets.gear.moves), ...neverBases(config)])]

export function resetRanks (config: LootFilterWidget) {
  const { gear, weights } = config.presets
  weights.bases = Object.fromEntries(Object.entries(weights.bases ?? {}).filter(([, m]) => m !== 'never'))
  // With the rank a move set in the score. A base only in Never has none from
  // here: one set on Rare gear stays.
  weights.ranks = Object.fromEntries(Object.entries(weights.ranks).filter(([b]) => !(b in gear.moves)))
  gear.moves = {}
}

// Your rank for this base (back to the filter's when it's the same).
export function setWeightRank (config: LootFilterWidget, row: BaseRow, to: RankKey) {
  const w = config.presets.weights
  const orig = row.was ?? row.rank
  const rest = Object.fromEntries(Object.entries(w.ranks).filter(([n]) => n !== row.name))
  w.ranks = to === orig ? rest : { ...rest, [row.name]: to }
}

// The extra score of these bases or whole classes, in points (0 takes it off). A whole new object, so
// it's one undo step however many bases it covers.
export function setExtra (config: LootFilterWidget, names: readonly string[], points: number) {
  if (Number.isFinite(points)) writeExtra(config, names, () => points)
}

// Each of them moved by this many points.
export function stepExtra (config: LootFilterWidget, names: readonly string[], by: number) {
  writeExtra(config, names, now => now + by)
}

function writeExtra (config: LootFilterWidget, names: readonly string[], to: (now: number) => number) {
  const w = config.presets.weights
  const next = new Map(Object.entries(w.extra ?? {}))
  for (const n of names) {
    const p = Math.max(-EXTRA_MAX, Math.min(EXTRA_MAX, Math.round(to(next.get(n) ?? 0))))
    if (p) next.set(n, p)
    else next.delete(n)
  }
  // None left: no key, as in a filter saved before extra scores.
  w.extra = next.size ? Object.fromEntries(next) : undefined
}

// Valuable exotic bases (Guy, 2026-11-28): Base ranks splits its Exotic lane
// into the ones worth about a divine or more (rank x1: NeverSink's top two
// exotic tiers, which it sets from trade prices) and the rest (x2). A move
// between the two lanes is your own x1/x2 rank, so Rare gear's score and
// the exotic text colour follow it.
export type ExoticLane = 'exotichi' | 'exotic'
export const isExoticLane = (lane: string): lane is ExoticLane => lane === 'exotichi' || lane === 'exotic'

export function valuableExotics (own: Record<string, RankKey>, exotics: Iterable<string>): Set<string> {
  const top = new Set(baseRanks().x1)
  return new Set([...exotics].filter(b => (own[b] ?? (top.has(b) ? 'x1' : 'x2')) === 'x1'))
}

export function moveExotics (store: LootFilterStore, config: LootFilterWidget, bases: readonly string[], lane: ExoticLane) {
  const doc = store.doc.value
  if (!doc) return
  const top = new Set(baseRanks().x1)
  const to: RankKey = lane === 'exotichi' ? 'x1' : 'x2'
  const w = config.presets.weights
  const rest = Object.entries(w.ranks).filter(([n]) => !bases.includes(n))
  w.ranks = Object.fromEntries([...rest, ...bases.filter(b => (top.has(b) ? 'x1' : 'x2') !== to).map(b => [b, to])])
}
