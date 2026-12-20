// What a Soul Core does to a level 20 skill gem (PoE 1): the supports it can
// imbue, the chance of each, and what the result sells for.
//
// Which supports fit each skill comes from the game's own files
// (soul-cores.json, scripts/build-soul-cores.mjs). The odds don't: the server
// rolls them. The community estimate used here (Guy's pick, 2026-12-05): the
// twelve bad supports join the pool of supports that fit, and every outcome
// is equally likely. That gives about 1 in 3 bad for the colour cores (the one
// sample anyone has posted, 8 of 24) and about 1 in 8 for Instability on a
// skill that fits most supports.
//
// Prices: poe.ninja's imbued gem list, by skill and support. Most rows have
// one or two listings and some are joke asks, so a row needs MIN_LISTINGS to
// count; the rest count as 0.

export type CoreId = 'instability' | 'might' | 'finesse' | 'intellect'
export type GemColour = 'r' | 'g' | 'b' | 'w'

export interface SoulCoreData {
  patch: string
  supports: Array<{ name: string, colour: GemColour, bad?: true }>
  // Skill gem name (transfigured ones by their own name) -> its colour and
  // the supports (indexes into supports) that fit it.
  skills: Record<string, { c: GemColour, s: number[] }>
}

export const CORES: Array<{ id: CoreId, name: string, colour: GemColour | null }> = [
  { id: 'instability', name: 'Soul Core of Instability', colour: null },
  { id: 'might', name: 'Soul Core of Might', colour: 'r' },
  { id: 'finesse', name: 'Soul Core of Finesse', colour: 'g' },
  { id: 'intellect', name: 'Soul Core of Intellect', colour: 'b' }
]

export const MIN_LISTINGS = 3

// poe.ninja's imbued gem prices in chaos by `${skill}|${support without
// " Support"}`, only rows with MIN_LISTINGS: the rest count as 0 anyway, and
// leaving them out halves what the list holds.
export type ImbuedPrices = Map<string, number>

export const priceKey = (skill: string, support: string) => `${skill}|${support.replace(/ Support$/, '')}`

export interface ImbueOutcome {
  support: string
  colour: GemColour
  bad: boolean
  chance: number
  // null: no poe.ninja row with enough listings, counted as 0.
  chaos: number | null
}

export interface CoreResult {
  core: CoreId
  name: string
  // The core's own price, null when poe.ninja has none.
  cost: number | null
  // Outcomes, most valuable first, bad ones last.
  outcomes: ImbueOutcome[]
  good: number
  bad: number
  badChance: number
  // Average price of the result.
  average: number
  // Average minus the core and the clean gem; null without a core price.
  profit: number | null
  // Chance the result sells for more than the core and the clean gem.
  profitChance: number | null
  // Chance of outcomes with no usable price.
  unpriced: number
}

export interface ImbueInput {
  skill: string
  data: SoulCoreData
  prices: ImbuedPrices
  corePrices: Partial<Record<CoreId, number | null>>
  // The clean gem's price (what it sells for if you don't imbue it).
  cleanGem: number
}

export function coreResult (input: ImbueInput, core: typeof CORES[number]): CoreResult | null {
  const entry = input.data.skills[input.skill]
  if (!entry) return null
  const pool = entry.s
    .map(i => input.data.supports[i])
    .filter(s => s && (s.bad || core.colour == null || s.colour === core.colour))
  const good = pool.filter(s => !s.bad).length
  if (!good) return null
  const chance = 1 / pool.length
  const outcomes: ImbueOutcome[] = pool.map(s => {
    return {
      support: s.name.replace(/ Support$/, ''),
      colour: s.colour,
      bad: !!s.bad,
      chance,
      chaos: input.prices.get(priceKey(input.skill, s.name)) ?? null
    }
  })
  outcomes.sort((a, b) => Number(a.bad) - Number(b.bad) || (b.chaos ?? -1) - (a.chaos ?? -1) || a.support.localeCompare(b.support))
  const average = outcomes.reduce((sum, o) => sum + chance * (o.chaos ?? 0), 0)
  const cost = input.corePrices[core.id] ?? null
  const spend = cost == null ? null : cost + input.cleanGem
  return {
    core: core.id,
    name: core.name,
    cost,
    outcomes,
    good,
    bad: pool.length - good,
    badChance: (pool.length - good) / pool.length,
    average,
    profit: spend == null ? null : average - spend,
    profitChance: spend == null ? null : outcomes.filter(o => o.chaos != null && o.chaos > spend).length * chance,
    unpriced: outcomes.filter(o => o.chaos == null).length * chance
  }
}

/** Every core for a skill, best profit first (cores with no price last). */
export function imbueResults (input: ImbueInput): CoreResult[] {
  const out = CORES.map(c => coreResult(input, c)).filter((r): r is CoreResult => r != null)
  return out.sort((a, b) => (b.profit ?? -Infinity) - (a.profit ?? -Infinity))
}

interface NinjaImbuedLine { name?: unknown, variant?: unknown, chaosValue?: unknown, listingCount?: unknown }

/** poe.ninja's ImbuedGem overview lines, by skill and support. */
export function readImbuedLines (lines: NinjaImbuedLine[]): ImbuedPrices {
  const best = new Map<string, { chaos: number, listings: number }>()
  for (const l of lines) {
    if (typeof l.name !== 'string' || typeof l.variant !== 'string' || typeof l.chaosValue !== 'number') continue
    const listings = typeof l.listingCount === 'number' ? l.listingCount : 0
    const key = priceKey(l.name, l.variant)
    const had = best.get(key)
    // Two rows for one gem: keep the one with more listings.
    if (!had || listings > had.listings) best.set(key, { chaos: l.chaosValue, listings })
  }
  const out: ImbuedPrices = new Map()
  for (const [key, p] of best) if (p.listings >= MIN_LISTINGS) out.set(key, p.chaos)
  return out
}

export interface SkillRow {
  skill: string
  colour: GemColour
  // The clean level 20 gem's price; null when poe.ninja has none.
  clean: number | null
  // Without the outcome list: 504 of those add megabytes. coreResult gives
  // one gem's outcomes when it's opened.
  result: Omit<CoreResult, 'outcomes'>
}

/**
 * Every skill one core can imbue, best average profit first. A skill with no
 * clean gem price, or a core with no price, has no profit and goes last
 * (by average).
 */
export function rankSkills (
  base: Omit<ImbueInput, 'skill' | 'cleanGem'>,
  coreId: CoreId,
  clean: (skill: string) => number | null
): SkillRow[] {
  const core = CORES.find(c => c.id === coreId)!
  const rows: SkillRow[] = []
  for (const [skill, entry] of Object.entries(base.data.skills)) {
    const price = clean(skill)
    const result = coreResult({ ...base, skill, cleanGem: price ?? 0 }, core)
    if (!result) continue
    const summary: Omit<CoreResult, 'outcomes'> & { outcomes?: unknown } = result
    delete summary.outcomes
    if (price == null) { summary.profit = null; summary.profitChance = null }
    rows.push({ skill, colour: entry.c, clean: price, result: summary })
  }
  return rows.sort((a, b) =>
    (b.result.profit ?? -Infinity) - (a.result.profit ?? -Infinity) ||
    b.result.average - a.result.average ||
    a.skill.localeCompare(b.skill))
}

// An opened row's rolls (Guy's pick soul-rolls A, 2026-12-20): the first
// `shown` good supports, how many more sit in the fold (all of them shown
// when `open`), and the bad supports, which show as red chips.
export function rollGroups (outcomes: ImbueOutcome[], shown: number, open: boolean): { good: ImbueOutcome[], more: number, bad: ImbueOutcome[] } {
  const good = outcomes.filter(o => !o.bad)
  return {
    good: open ? good : good.slice(0, shown),
    more: Math.max(0, good.length - shown),
    bad: outcomes.filter(o => o.bad)
  }
}
