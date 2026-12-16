// Alt+F on an identified rare (Guy's E, 2026-12-16): the base as an
// unidentified drop the player sets up (drop tier, item level, quality,
// links or an extra socket, marks), scored the way Rare weights scores it.
// Trying a drop changes nothing; the base rank is the player's to change.
import { RANK_KEYS, countedTerms, ilvlSteps, lineOf, liveMult, loudAt, loudOf, rowInGame, stepFor, weightLabel, weightOf } from './weights'
import type { RankKey, Step, WeightItem, WeightKey, WeightSettings } from './weights'
import { points } from './weight-samples'

// The marks a drop can have, each with its row in Rare weights.
export type Mark = 'influenced' | 'eldritch' | 'fractured' | 'synthesised' | 'fated' | 'enchanted' | 'extraSocket' | 'crucible' | 'abyssal' | 'mirrored' | 'rgb' | 'corrupted'
const MARKS: ReadonlyArray<{ mark: Mark, key: WeightKey }> = [
  { mark: 'influenced', key: 'infl' },
  { mark: 'eldritch', key: 'eld' },
  { mark: 'fractured', key: 'fract' },
  { mark: 'synthesised', key: 'synth' },
  { mark: 'fated', key: 'fated' },
  { mark: 'extraSocket', key: 'xsock' },
  { mark: 'enchanted', key: 'ench' },
  { mark: 'crucible', key: 'cruc' },
  { mark: 'abyssal', key: 'abyss' },
  { mark: 'rgb', key: 'rgb' },
  { mark: 'mirrored', key: 'mirr' },
  { mark: 'corrupted', key: 'cp' }
]
// This game's marks (PoE 2 has no links, influence...; PoE 1 no extra socket).
export const marksInGame = () => MARKS.filter(m => rowInGame(m.key))
export const hasLinks = () => rowInGame('l6')
// Quality only scores over 20%, which PoE 2's gear can't reach.
export const hasQuality = () => rowInGame('q21') && hasLinks()

export function hasMark (it: WeightItem, m: Mark): boolean {
  return m === 'corrupted' ? it.corruption !== 'no' : !!it[m]
}
export function withMark (it: WeightItem, m: Mark, on: boolean): WeightItem {
  return m === 'corrupted' ? { ...it, corruption: on ? 'plain' : 'no' } : { ...it, [m]: on }
}

// The drop to start from: the copied item as it would drop, unidentified.
export function unidDrop (it: WeightItem): WeightItem {
  return { ...it, rarity: 'Rare' }
}

export const TIERS = [0, 1, 2, 3, 4, 5] as const
export const tierLabel = (t: number) => t === 0 ? 'None' : weightLabel(`t${t}` as WeightKey).replace(/^Tier /, 'T')
export const ilvlRange = () => ({ min: ilvlSteps().i68, max: ilvlSteps().i86 })
export const LINKS = [0, 4, 5, 6] as const
export const linksLabel = (l: number) => l === 0 ? '0–3' : `${l}L`

export interface Tried {
  pts: number
  line: number
  loud: number[]
  step: Step
  // Each mark's own points, and whether it counts (only the biggest mark does).
  counted: ReadonlySet<WeightKey>
  ranks: Array<{ key: RankKey, pts: number, step: Step }>
}

// Its score and step where Strictness puts the line, as the filter writes it.
export function tryDrop (w: WeightSettings, level: number, it: WeightItem): Tried {
  const need = lineOf(w, level)
  const ws = { mult: liveMult({ ...w, level }), need, always: w.always, loud: loudOf(w.loud, level), off: w.off, level }
  const at = (x: WeightItem) => ({ pts: points(weightOf(x, ws.mult)), step: stepFor(x, ws) })
  return {
    ...at(it),
    line: points(need),
    loud: loudAt(need, ws.loud).map(points),
    counted: new Set(countedTerms(it, ws.mult)),
    ranks: RANK_KEYS.map(key => ({ key, ...at({ ...it, rank: key }) }))
  }
}

// A row's points as the card shows them (the live multiplier).
export function rowPts (w: WeightSettings, level: number, key: WeightKey): number {
  return points(liveMult({ ...w, level })[key])
}
