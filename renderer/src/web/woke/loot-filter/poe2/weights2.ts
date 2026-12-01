// PoE 2's Weights page (PoE 1's rare score, in what a PoE 2 filter can see):
// a rare's points from its base rank (the Gear page), its item level and its
// unidentified mod tier (PoE 2's UnidentifiedItemTier), against a line.
// Above the line it shows, louder the further above; below it, in maps, it
// hides. Off until you switch it on: NeverSink decides rares until then.
// Written as rules under your own rules and over NeverSink's.
import type { FilterAction, FilterBlock, FilterCondition } from '../parse'
import { addedBlock } from '../rules'

export const WEIGHTS_TYPE = 'woke->weights'

// Item level bands, best first: a rare at least this level gets the points.
export const ILVL_BANDS = [86, 84, 82, 78, 75, 1] as const
// Unidentified mod tiers 1..5 (0: identified or unknown).
export const UNID_TIERS = [0, 1, 2, 3, 4, 5] as const

export interface Weights2 {
  on: boolean
  // Points by base rank: [T1, T2, T3, T4, T5 (the rest)].
  rank: number[]
  // Points by item level band, in ILVL_BANDS order.
  ilvl: number[]
  // Points by unidentified mod tier, in UNID_TIERS order.
  unid: number[]
  // Rares at or over this many points show.
  line: number
  // In maps (area level 65 and up), rares under the line hide.
  hideBelow: boolean
}

export function defaultWeights2 (): Weights2 {
  return { on: false, rank: [10, 8, 6, 4, 2], ilvl: [5, 4, 3, 1, 0, -2], unid: [0, 0, 1, 2, 4, 6], line: 10, hideBelow: true }
}

const nums = (v: unknown, n: number, d: number[]) => Array.isArray(v) && v.length === n && v.every(x => Number.isFinite(x) && Math.abs(x as number) <= 99) ? (v as number[]).map(x => Math.round(x)) : [...d]

export function normalizeWeights2 (raw: unknown): Weights2 {
  const d = defaultWeights2()
  if (!raw || typeof raw !== 'object') return d
  const r = raw as Partial<Weights2>
  const line = Number(r.line)
  return {
    on: r.on === true,
    rank: nums(r.rank, 5, d.rank),
    ilvl: nums(r.ilvl, ILVL_BANDS.length, d.ilvl),
    unid: nums(r.unid, UNID_TIERS.length, d.unid),
    line: Number.isFinite(line) && Math.abs(line) <= 99 ? Math.round(line) : d.line,
    hideBelow: r.hideBelow !== false
  }
}

export const weightsOn = (w: Weights2 | undefined) => Boolean(w?.on)

export function bandOf (ilvl: number): number {
  const i = ILVL_BANDS.findIndex(b => ilvl >= b)
  return i < 0 ? ILVL_BANDS.length - 1 : i
}

export function score (w: Weights2, rank: number, ilvl: number, unid: number): number {
  return (w.rank[Math.max(1, Math.min(5, rank)) - 1] ?? 0) + w.ilvl[bandOf(ilvl)] + (w.unid[Math.max(0, Math.min(5, unid))] ?? 0)
}

// The steps above the line, as the PoE 1 score ruler draws them:
// Small from the line, then Normal, Big and Beam.
export function loudSteps (w: Weights2): [number, number, number] {
  return [w.line + 2, w.line + 5, w.line + 8]
}

// Which step a score is on: 0 hidden, 1 small .. 4 beam.
export function stepOf (w: Weights2, pts: number): number {
  if (pts < w.line) return 0
  const loud = loudSteps(w)
  return 1 + loud.filter(l => pts >= l).length
}

export interface WeightsInput {
  // Rare gear bases by rank (5: the rest), after your Gear page.
  basesByRank: Map<number, string[]>
  // The gear classes the hide rule covers.
  classes: string[]
  // Looks for steps 1..4 (NeverSink's own rare looks), index = step.
  looks: Array<FilterAction[] | null>
}

const cond = (key: string, op: string, values: string[]): FilterCondition => ({ key, op, count: null, values })

// One Show rule per base rank, item level band and step (the smallest
// unidentified tier that reaches it), best first; then the hide rule.
export function weightBlocks (w: Weights2 | undefined, input: WeightsInput): FilterBlock[] {
  if (!w?.on) return []
  const shows: Array<{ step: number, block: FilterBlock }> = []
  for (let rank = 1; rank <= 5; rank++) {
    const bases = input.basesByRank.get(rank) ?? []
    if (!bases.length) continue
    ILVL_BANDS.forEach((min, bi) => {
      const max = bi > 0 ? ILVL_BANDS[bi - 1] - 1 : null
      // For each step, the smallest unidentified tier that reaches it.
      let prevTier: number | null = null
      for (let step = 4; step >= 1; step--) {
        const tier = UNID_TIERS.find(t => stepOf(w, score(w, rank, min, t)) >= step)
        if (tier == null || tier === prevTier) continue
        prevTier = tier
        const c = [cond('Rarity', '==', ['Rare']), cond('BaseType', '==', bases), cond('ItemLevel', '>=', [String(min)])]
        if (max != null) c.push(cond('ItemLevel', '<=', [String(max)]))
        if (tier > 0) c.push(cond('UnidentifiedItemTier', '>=', [String(tier)]))
        const b = addedBlock(WEIGHTS_TYPE, `r${rank}i${min}s${step}`, `rares of rank ${rank}, item level ${min}+, ${step >= 4 ? 'beam' : 'shown'} by your weights`, c, 'Show', 'Weights')
        b.actions = (input.looks[step] ?? input.looks[1] ?? []).map(a => ({ key: a.key, args: [...a.args] }))
        shows.push({ step, block: b })
      }
    })
  }
  // Louder rules first: the first rule that takes a rare wins.
  const out = shows.sort((a, b) => b.step - a.step).map(s => s.block)
  if (w.hideBelow && input.classes.length) {
    out.push(addedBlock(WEIGHTS_TYPE, 'hide', 'rares under your weights line, in maps', [cond('Rarity', '==', ['Rare']), cond('Class', '==', input.classes), cond('AreaLevel', '>=', ['65'])], 'Hide', 'Weights'))
  }
  return out
}
