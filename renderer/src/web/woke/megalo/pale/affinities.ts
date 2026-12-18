// Pale Sovereign's Demand (PoE 2's unique Diamond): it rolls 1 Lesser,
// 1 Moderate and 0 or 1 Greater Affinity out of 97. Each Affinity has one tag
// (Fire, Attack, Minion...), and its lines unlock with the number of equipped
// items carrying that tag. The list is data/poe2/affinities.json, built from the
// game's own tables by scripts/game-data/poe2-affinities.mjs.
//
// Each Affinity is searched on trade2 by its own stat, "Grants Lesser Assault
// Affinity" (an option id, "explicit.stat_…|N", from stats.ndjson).
//
// The pure parts take their data as arguments so the tests load them alone.

export const PALE_NAME = "Pale Sovereign's Demand"
export const PALE_BASE = 'Diamond'

export type Tier = 'Lesser' | 'Moderate' | 'Greater'
export const TIERS: readonly Tier[] = ['Lesser', 'Moderate', 'Greater']
export const TIER_LETTER: Record<Tier, string> = { Lesser: 'L', Moderate: 'M', Greater: 'G' }

export interface Affinity { tier: Tier, name: string, tag: string, lines: string[] }
export interface AffinityFile { built: string, tiers: Array<{ tier: Tier, lines: number }>, list: Affinity[] }

// The tool's tag order: damage kinds, then defences, then the rest.
export const TAG_ORDER = ['Attack', 'Caster', 'Physical', 'Fire', 'Cold', 'Lightning', 'Chaos', 'Minion', 'Critical', 'Speed', 'Ailment', 'Curse', 'Aura', 'Life', 'Mana', 'Armour', 'Evasion', 'Energy Shield', 'Resistance']

/** The search: Affinities whose name or a line has every typed word (case
 *  ignored), and their tags in the list's order, to show them across tags. */
export function searchAffinities (list: readonly Affinity[], query: string): { list: Affinity[], tags: string[] } {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean)
  const hit = list.filter(a => { const t = `${a.name}\n${a.lines.join('\n')}`.toLowerCase(); return words.every(w => t.includes(w)) })
  return { list: hit, tags: TAG_ORDER.filter(tag => hit.some(a => a.tag === tag)) }
}

// A row's drilldown: each line with the number of equipped items carrying the
// Affinity's tag that unlocks it (the game's lines are in unlock order, one per
// item: Lesser 3, Moderate 5, Greater 7).
export function unlockSteps (a: Affinity): Array<{ items: number, line: string }> {
  return a.lines.map((line, i) => ({ items: i + 1, line }))
}

// A pick's key: "Moderate|Crushing".
export function pickKey (tier: Tier, name: string): string { return `${tier}|${name}` }
export function parseKey (key: string): { tier: Tier, name: string } | null {
  const [tier, name] = key.split('|')
  return TIERS.includes(tier as Tier) && name ? { tier: tier as Tier, name } : null
}

// The stat line the jewel shows and the trade site lists.
export function affinityRef (tier: Tier, name: string): string { return `Grants ${tier} ${name} Affinity` }

// One row per name under each picked tag, with the tiers that name comes in.
export interface NameRow { name: string, tag: string, tiers: Partial<Record<Tier, Affinity>> }
export interface TagGroup { tag: string, rows: NameRow[] }
export function groupByTag (list: readonly Affinity[], tags: readonly string[]): TagGroup[] {
  const want = TAG_ORDER.filter(t => tags.includes(t))
  return want.map(tag => {
    const rows = new Map<string, NameRow>()
    for (const a of list) {
      if (a.tag !== tag) continue
      const row = rows.get(a.name) ?? { name: a.name, tag, tiers: {} }
      row.tiers[a.tier] = a
      rows.set(a.name, row)
    }
    // Names with a Lesser or Greater first (the ones every tier has), then A to Z.
    const sorted = [...rows.values()].sort((a, b) => Number(!a.tiers.Lesser) - Number(!b.tiers.Lesser) || a.name.localeCompare(b.name))
    return { tag, rows: sorted }
  }).filter(g => g.rows.length)
}

// How many Affinities each tag has, for the chips.
export function tagCounts (list: readonly Affinity[]): Map<string, number> {
  const n = new Map<string, number>()
  for (const a of list) n.set(a.tag, (n.get(a.tag) ?? 0) + 1)
  return n
}

export type PaleMode = 'tier' | 'any'

export interface PalePick { tier: Tier, statId: string }
interface StatFilter { id: string, disabled: false }
type StatGroup = { type: 'count', value: { min: number }, filters: StatFilter[] }

// The trade2 query for the ticked Affinities.
// 'tier': a jewel has one Affinity per tier, so each tier you ticked in needs
// one of your ticks there (a "Count, at least 1" group per tier).
// 'any': one count group over every tick, at least `need` of them.
export function paleQuery (picks: readonly PalePick[], opts: { mode: PaleMode, need: number, maxDiv: number | null }) {
  const filter = (p: PalePick): StatFilter => ({ id: p.statId, disabled: false })
  let stats: StatGroup[]
  if (opts.mode === 'any') {
    stats = picks.length ? [{ type: 'count', value: { min: Math.max(1, Math.min(opts.need, picks.length, 3)) }, filters: picks.map(filter) }] : []
  } else {
    stats = TIERS.map(tier => picks.filter(p => p.tier === tier))
      .filter(g => g.length)
      .map(g => ({ type: 'count', value: { min: 1 }, filters: g.map(filter) }))
  }
  return {
    name: PALE_NAME,
    type: PALE_BASE,
    stats,
    ...(opts.maxDiv != null && opts.maxDiv > 0
      ? { filters: { trade_filters: { filters: { price: { max: opts.maxDiv, option: 'divine' } } } } }
      : {})
  }
}

// "Pale Sovereign's Demand with Crushing or Subdual (Moderate) and Assault (Greater)."
export function paleSummary (picks: ReadonlyArray<{ tier: Tier, name: string }>, mode: PaleMode, need: number): string {
  if (!picks.length) return 'Tick at least one Affinity to search.'
  if (mode === 'any') {
    const n = Math.max(1, Math.min(need, picks.length, 3))
    return `Jewels with at least ${n} of these ${picks.length} Affinities.`
  }
  const parts = TIERS.map(tier => ({ tier, names: picks.filter(p => p.tier === tier).map(p => p.name) }))
    .filter(p => p.names.length)
    .map(p => `${p.names.join(' or ')} (${p.tier})`)
  return `Jewels with ${parts.join(' and ')}.`
}
