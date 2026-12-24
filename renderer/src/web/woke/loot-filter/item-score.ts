// What Gear does with one item: its score, part by part, against the line,
// and the step each rank of its base would get.
import { computed } from 'vue'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { ItemFacts } from './item-facts'
import type { MatchResult } from './match'
import { EXTRA_LABEL, GEAR_CLASSES, RANK_KEYS, WEIGHT_GROUPS, WEIGHT_LABEL, countedTerms, idRareParts, lineOf, liveMult, loudOf, pinnedKeys, stepFor, stepOf, termsOf, weightLabel, weightOf } from './weights'
import type { WeightKey } from './weights'
import { fitPoints, points, pointsText } from './weight-samples'
import { setWeightRank, weightRow } from './weight-rank'
import { affixTable, itemMods } from './id-mods'
import { driverSeed } from '../price-insight/seed'
import { isPoe2Loot } from './loot-game'
import { FLASK_RANKS, FLASK_RANK_LABEL, flaskIlvlMult, flaskLine, flaskLoud, flaskQualMult, flaskRank, flaskRankMult, flaskSetOf, flaskSettings, flaskWeight } from './flask-weights'
import type { FlaskRank, RankKey } from './weight-settings'

interface Part { label: string, pts: number }
interface RankStep { key: RankKey, label: string, step: number }
interface ItemScore {
  flask: boolean
  // The base the rank is for, and its rank (none: a magic item scored by its mods).
  base: string | null
  rank: RankKey | null
  ranks: RankStep[]
  pts: number
  line: number
  // Where the score lands, and what it's made of, adding up to `pts`.
  step: number
  parts: Part[]
  // A mark that always shows it, though its score is under the line.
  pinned: string | null
}

const RANK_SET = new Set<string>(RANK_KEYS)
const rankPart = (r: RankKey) => /rank/i.test(WEIGHT_LABEL[r]) ? `${WEIGHT_LABEL[r]} base` : WEIGHT_LABEL[r]
// Rows named by a bare number take their group's name along ("Item level 86").
const GROUP_LABEL = Object.fromEntries(WEIGHT_GROUPS.flatMap(g => g.rows.map(r => [r.key, g.label]))) as Record<WeightKey, string>
function partLabel (k: WeightKey): string {
  const label = weightLabel(k)
  if (/^\d/.test(label)) return `${GROUP_LABEL[k]} ${label}`
  return /^Tier \d/.test(label) ? `Drop ${label.toLowerCase()}` : label
}

export function useItemScore (store: LootFilterStore, config: LootFilterWidget, facts: () => ItemFacts, match: () => MatchResult) {
  const w = computed(() => config.presets.weights)
  const level = computed(() => store.lineLevel.value)
  // Identified gear scores by its mods. PoE 2 doesn't (no affix table of its own yet).
  const byMods = computed(() => {
    const f = facts()
    if (isPoe2Loot() || !w.value.on || !f.identified || (f.itemLevel ?? 0) < 68 || !f.itemClass || !GEAR_CLASSES.includes(f.itemClass)) return null
    if (f.rarity === 'Rare') return 'Rare' as const
    // Magic decided by its mods (it may go on to its base's rule instead).
    return f.rarity === 'Magic' && /: identified magic/.test(match().final?.block.comment ?? '') ? 'Magic' as const : null
  })
  const got = computed(() => weightRow(store, config, facts(), byMods.value === 'Rare'))
  // Your extra score for the base, and for its class.
  const extraParts = (it: { extra?: number, extraCls?: number }): Part[] => {
    const cls = it.extraCls ?? 0
    return [{ label: EXTRA_LABEL, pts: (it.extra ?? 0) - cls }, { label: `${EXTRA_LABEL}, its class`, pts: cls }].filter(p => p.pts)
  }
  const whole = (parts: Part[], total: number) => {
    const fit = fitPoints(parts.map(p => p.pts), total)
    return parts.map((p, i) => ({ label: p.label, pts: fit[i] }))
  }

  const score = computed<ItemScore | null>(() => {
    const f = facts()
    const need = lineOf(w.value, level.value)
    const loud = loudOf(w.value.loud, level.value)
    const mult = liveMult({ ...w.value, level: level.value })
    const line = points(need)
    if (byMods.value) {
      if (!affixTable.value) return null
      const bonus: WeightKey = byMods.value === 'Rare' ? 'idr' : 'idm'
      const mods = itemMods(affixTable.value, f.itemClass!, f.explicitModNames, driverSeed.value, mult)
      const modsW = mods.reduce((x, d) => x * (d.key ? mult[d.key] : 1), 1)
      const it = byMods.value === 'Rare' ? got.value?.it ?? null : null
      // A rare: its base rank, plus its mods or its mark, whichever is more.
      const by = it ? idRareParts(it, modsW, mult) : null
      const weight = by ? by.weight : mult[bonus] * modsW
      const parts: Part[] = [
        ...(it ? [{ label: rankPart(it.rank), pts: points(mult[it.rank]) }, ...extraParts(it)] : []),
        { label: WEIGHT_LABEL[bonus], pts: points(mult[bonus]) },
        ...(by?.mark && by.byMark ? [{ label: partLabel(by.mark), pts: points(mult[by.mark]) }] : mods.flatMap(d => d.key ? [{ label: d.name, pts: points(mult[d.key]) }] : []))
      ]
      return {
        flask: false,
        base: it ? got.value!.row.name : null,
        rank: it?.rank ?? null,
        ranks: it ? RANK_KEYS.map(key => ({ key, label: WEIGHT_LABEL[key], step: stepOf(idRareParts({ ...it, rank: key }, modsW, mult).weight, need, loud) })) : [],
        pts: points(weight),
        line,
        step: stepOf(weight, need, loud),
        parts: whole(parts, points(weight)),
        pinned: null
      }
    }
    if (got.value) {
      const { it, row } = got.value
      const ws = { mult, need, always: w.value.always, loud, off: w.value.off, level: level.value }
      const counted = new Set(countedTerms(it, mult))
      const pts = points(weightOf(it, mult))
      const step = stepFor(it, ws)
      const has = new Set(termsOf(it))
      const pin = step === 1 && pts < line ? pinnedKeys({ ...w.value, level: level.value }).find(k => has.has(k)) : undefined
      return {
        flask: false,
        base: row.name,
        rank: it.rank,
        ranks: RANK_KEYS.map(key => ({ key, label: WEIGHT_LABEL[key], step: stepFor({ ...it, rank: key }, ws) })),
        pts,
        line,
        step,
        parts: whole([{ label: rankPart(it.rank), pts: points(mult[it.rank]) }, ...extraParts(it), ...termsOf(it).filter(k => !RANK_SET.has(k) && counted.has(k)).map(k => ({ label: partLabel(k), pts: points(mult[k]) }))], pts),
        // The pins the filter writes at this level (6-links always, 5-links through Strict).
        pinned: pin ? weightLabel(pin) : null
      }
    }
    // A utility flask, a tincture or a charm: rank × quality × item level.
    if (!match().final?.block.tier?.startsWith('flask')) return null
    const base = f.baseType ?? f.name
    const set = flaskSettings(w.value, flaskSetOf(base))
    const flaskNeed = flaskLine(set, level.value)
    const flaskLouder = flaskLoud(set, flaskNeed)
    const quality = f.quality ?? 0
    const ilvl = f.itemLevel ?? 0
    const at = (r: RankKey) => flaskWeight({ flasks: w.value.flasks, ranks: { ...w.value.ranks, [base]: r } }, base, quality, ilvl)
    const rank = flaskRank(w.value, base)
    const pts = points(at(rank))
    return {
      flask: true,
      base,
      rank,
      ranks: FLASK_RANKS.map(key => ({ key, label: FLASK_RANK_LABEL[key as FlaskRank], step: stepOf(at(key), flaskNeed, flaskLouder) })),
      pts,
      line: points(flaskNeed),
      step: stepOf(at(rank), flaskNeed, flaskLouder),
      parts: whole([
        { label: FLASK_RANK_LABEL[rank as FlaskRank], pts: points(flaskRankMult(set, rank as FlaskRank)) },
        { label: `quality ${quality}%`, pts: points(flaskQualMult(set, quality)) },
        { label: `item level ${f.itemLevel ?? '?'}`, pts: points(flaskIlvlMult(set, ilvl)) }
      ], pts),
      pinned: null
    }
  })

  function setRank (to: RankKey) {
    if (got.value) setWeightRank(config, got.value.row, to)
    else if (score.value?.base) w.value.ranks = { ...w.value.ranks, [score.value.base]: to }
  }
  // Its base back on the rank it has with none of yours.
  function dropRank () {
    w.value.ranks = Object.fromEntries(Object.entries(w.value.ranks).filter(([n]) => n !== score.value?.base))
  }
  return { score, setRank, dropRank }
}

// "+12 points, shows from +5: Top base +6, Drop tier 3 +6".
export function scoreLine (s: ItemScore): string {
  const parts = s.parts.map(p => `${p.label} ${pointsText(p.pts)}`).join(', ')
  return `${pointsText(s.pts)} points, shows from ${pointsText(s.line)}${parts ? `: ${parts}` : ''}`
}

// The rank that brings this item to a step: the nearest to the one it has.
export function rankForStep (s: ItemScore, step: number): RankStep | null {
  const at = s.ranks.findIndex(r => r.key === s.rank)
  return s.ranks
    .map((r, i) => ({ r, far: Math.abs(i - at) }))
    .filter(x => x.r.step === step)
    .sort((a, b) => a.far - b.far)[0]?.r ?? null
}
