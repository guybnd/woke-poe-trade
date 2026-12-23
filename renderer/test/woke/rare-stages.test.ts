// Rare and magic gear by stage (Guy 2026-12-15: "a test set of items for just getting
// into maps, getting into yellow/reds, getting into high end blasting, to
// see what kinda stuff goes through"; "also magics with tiers"). For each
// game, tuning and Strictness level: the step Rare weights' defaults give an
// unidentified rare and a magic item of every base rank and drop tier at each
// stage's item level, and the share of each hidden (over a rough mix of ranks, drop tiers and sizes, see MIX).
//
// testing/fixtures/drops/rare-stages.json holds the result. A change that
// moves rares on purpose: WOKE_STAGES_ACCEPT=1 rewrites it, and the diff
// shows which moved. WOKE_STAGES_OUT=<file> writes it elsewhere for review.
//
// Scores, not the filter file: filter-weights.test.ts checks the compiled
// rules give every rare the step stepFor() says.
import fs from 'fs'
import path from 'path'
import { afterAll, describe, expect, it } from 'vitest'
import { TIER_KEPT_FROM, defaultWeights, stepFor, weightOf, withLine } from '@/web/woke/loot-filter/weights'
import type { RankKey, WeightItem } from '@/web/woke/loot-filter/weights'
import { lootGame } from '@/web/woke/loot-filter/loot-game'
import type { LootGame } from '@/web/woke/loot-filter/loot-game'
import { setTuning, TUNING_IDS } from '@/web/woke/loot-filter/tuning'
import type { TuningId } from '@/web/woke/loot-filter/tuning'
import { points } from '@/web/woke/loot-filter/weight-samples'

const FIXTURE = path.resolve(__dirname, '../../../testing/fixtures/drops/rare-stages.json')

// Item level of a typical drop at each stage.
const STAGES: Record<LootGame, Array<{ key: string, label: string, itemLevel: number }>> = {
  poe1: [
    { key: 'early', label: 'Just into maps (T1-T5)', itemLevel: 70 },
    { key: 'mid', label: 'Yellow and red maps', itemLevel: 78 },
    { key: 'high', label: 'High end (T16+)', itemLevel: 84 }
  ],
  poe2: [
    { key: 'early', label: 'Just into maps (tier 1-5)', itemLevel: 68 },
    { key: 'mid', label: 'Yellow and red maps', itemLevel: 76 },
    { key: 'high', label: 'High end (tier 15+)', itemLevel: 82 }
  ]
}
const RANKS: RankKey[] = ['x1', 'x2', 'r1', 'r2', 'r3', 'r0']
const TIERS = [1, 2, 3, 4, 5]
// A rough mix of what drops, for the share hidden: an estimate, not data.
const MIX = {
  rank: { x1: 0.01, x2: 0.03, r1: 0.1, r2: 0.15, r3: 0.2, r0: 0.51 } as Record<string, number>,
  tier: { 1: 0.4, 2: 0.25, 3: 0.18, 4: 0.11, 5: 0.06 } as Record<number, number>,
  size: [{ w: 2, h: 2, share: 0.6 }, { w: 2, h: 3, share: 0.4 }]
}

const RARITIES = ['Rare', 'Magic'] as const
type Rarity = typeof RARITIES[number]

function rare (rank: RankKey, tier: number, itemLevel: number, w = 2, h = 2, rarity: Rarity = 'Rare'): WeightItem {
  return { rarity, rank, tier, itemLevel, width: w, height: h, old: false, influenced: false, eldritch: false, quality: 0, fractured: false, synthesised: false, fated: false, mirrored: false, abyssal: false, strands: 0, enchanted: false, crucible: false, links: 0, rgb: false, corruption: 'no' }
}

interface StageOut { stage: string, label: string, itemLevel: number, levels: Array<{ level: number, hidden: Record<Rarity, number>, steps: Record<Rarity, Record<string, number[]>>, pts: Record<Rarity, Record<string, number[]>> }> }

function stagesFor (game: LootGame, tuning: TuningId): StageOut[] {
  lootGame.value = game
  setTuning(tuning)
  const w = defaultWeights()
  return STAGES[game].map(s => ({
    stage: s.key,
    label: s.label,
    itemLevel: s.itemLevel,
    levels: [0, 1, 2, 3, 4, 5, 6].map(level => {
      const ws = { ...withLine(w, level), level }
      const steps = {} as Record<Rarity, Record<string, number[]>>
      const pts = {} as Record<Rarity, Record<string, number[]>>
      const hidden = {} as Record<Rarity, number>
      for (const y of RARITIES) {
        steps[y] = {}
        pts[y] = {}
        let h = 0
        for (const r of RANKS) {
          steps[y][r] = TIERS.map(t => stepFor(rare(r, t, s.itemLevel, 2, 2, y), ws))
          pts[y][r] = TIERS.map(t => Math.round(points(weightOf(rare(r, t, s.itemLevel, 2, 2, y), ws.mult))))
          for (const t of TIERS) {
            for (const z of MIX.size) {
              if (stepFor(rare(r, t, s.itemLevel, z.w, z.h, y), ws) === 0) h += MIX.rank[r] * MIX.tier[t] * z.share
            }
          }
        }
        hidden[y] = Math.round(h * 100)
      }
      return { level, hidden, steps, pts }
    })
  }))
}

const now: Record<string, StageOut[]> = {}
for (const game of ['poe1', 'poe2'] as LootGame[]) {
  for (const t of TUNING_IDS) now[`${game}/${t}`] = stagesFor(game, t)
}
lootGame.value = 'poe1'
setTuning(null)

afterAll(() => {
  const out = process.env.WOKE_STAGES_OUT
  if (out) fs.writeFileSync(out, JSON.stringify(now, null, 1))
  if (process.env.WOKE_STAGES_ACCEPT === '1') fs.writeFileSync(FIXTURE, JSON.stringify(now, null, 1) + '\n')
})

describe('rare gear by stage', () => {
  it.each(Object.keys(now))('%s: every stage and level lands where the fixture holds it', key => {
    const held = fs.existsSync(FIXTURE) ? JSON.parse(fs.readFileSync(FIXTURE, 'utf8'))[key] : undefined
    if (process.env.WOKE_STAGES_ACCEPT === '1') return
    expect(now[key]).toEqual(held)
  })

  it('a better rank or drop tier never lands lower, and stricter never shows more', () => {
    for (const stages of Object.values(now)) {
      for (const s of stages) {
        for (const y of RARITIES) {
          for (const l of s.levels) {
            const st = l.steps[y]
            for (const r of RANKS) for (let i = 1; i < TIERS.length; i++) expect(st[r][i]).toBeGreaterThanOrEqual(st[r][i - 1])
            for (let i = 1; i < RANKS.length; i++) for (let t = 0; t < TIERS.length; t++) expect(st[RANKS[i - 1]][t]).toBeGreaterThanOrEqual(st[RANKS[i]][t])
          }
          for (let i = 1; i < s.levels.length; i++) expect(s.levels[i].hidden[y]).toBeGreaterThanOrEqual(s.levels[i - 1].hidden[y])
        }
      }
    }
  })

  // What Guy's own numbers (2026-12-23) show of a 2x2 rare or magic with
  // nothing else, in early and yellow/red maps (item level 82 adds its bonus).
  // Strict: rank 1 at any drop tier, rank 2 from Tier 2. Very strict: rank 1
  // from Tier 2, rank 2 from Tier 3 (Tier 4 at item level 68). The rest shows
  // from the drop tiers kept through Very strict.
  const rule = (level: number, r: RankKey, itemLevel: number): number => {
    if (r === 'x1' || r === 'x2') return 1
    if (r === 'r1') return level === 3 ? 1 : 2
    if (r === 'r2') return level === 3 ? 2 : itemLevel < 75 ? 4 : 3
    return 6
  }
  it.each(TUNING_IDS)('PoE 2, %s: Strict and Very strict show what Guy asked for', t => {
    for (const s of now[`poe2/${t}`].filter(s => s.stage !== 'high')) {
      for (const level of [3, 4]) {
        const l = s.levels[level]
        for (const y of RARITIES) {
          for (const r of RANKS) {
            const shown = TIERS.filter((_, i) => l.steps[y][r][i] > 0)
            // Guy 2026-12-16: rares of drop tier 3+ and magic of 4+ show through Very strict whatever the rank.
            expect(shown, `${s.stage} level ${level} ${y} ${r}`).toEqual(TIERS.filter(x => x >= Math.min(rule(level, r, s.itemLevel), TIER_KEPT_FROM[y])))
          }
        }
      }
    }
  })
  it.each(TUNING_IDS)('PoE 2, %s: Large (2x3) counts only from Very strict (Guy 2026-12-15)', t => {
    lootGame.value = 'poe2'
    setTuning(t)
    try {
      const w = defaultWeights()
      for (const level of [3, 4]) {
        const ws = { ...withLine(w, level), level }
        for (const r of RANKS) {
          for (const tier of TIERS) {
            const small = stepFor(rare(r, tier, 68), ws)
            const large = stepFor(rare(r, tier, 68, 2, 3), ws)
            if (level < 4) expect(large, `${r} T${tier}`).toBe(small)
            else expect(large, `${r} T${tier}`).toBeLessThanOrEqual(small)
          }
        }
      }
      // The Large row still costs at Very strict: a rank 1, tier 5 body armour is a step smaller than the helmet.
      expect(stepFor(rare('r1', 5, 68), { ...withLine(w, 4), level: 4 })).toBe(2)
      expect(stepFor(rare('r1', 5, 68, 2, 3), { ...withLine(w, 4), level: 4 })).toBe(1)
    } finally {
      lootGame.value = 'poe1'
      setTuning(null)
    }
  })
})
