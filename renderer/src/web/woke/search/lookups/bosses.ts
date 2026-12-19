// Boss cards (entry, drops, prices) and "where does this drop", from the
// Boss runs tool's table.
import { BOSSES } from '../../boss-runs/bosses'
import type { BossPrefs } from '../../boss-runs/calc'
import { nightmareDropSources } from './nightmare'
import type { Boss } from '../../boss-runs/bosses'
import { BOSS_RUNS_TYPE } from '../../boss-runs/widget'
import { matchRank } from '../search'
import { formatPrice } from '../../ui/format'
import type { Lookup, LookupAction, LookupCard, LookupContext, LookupRow } from './types'

const DROP_ROWS = 12
// "th" or "the" would list half the bosses.
const MIN_QUERY = 4

// Like Boss runs: the drop's variant, else the plain row, else the cheapest.
function dropPrice (ctx: LookupContext, name: string, variant?: string): number | null {
  return (variant != null ? ctx.price(name, variant) : null) ?? ctx.price(name)
}

// A rolled drop (a jewel) drops unidentified: its trade price when one was
// looked up, else poe.ninja's.
function unidPrice (ctx: LookupContext, name: string): number | null {
  return ctx.unid?.(name) ?? ctx.price(name)
}
function unidRow (ctx: LookupContext, name: string, label: string): LookupRow {
  const unid = unidPrice(ctx, name)
  return unid != null
    ? { label: `${label} · unidentified`, chaos: unid, item: { name }, bulk: true }
    : { label, value: 'Depends on the roll', item: { name } }
}

function percent (chance: number): string {
  const p = chance * 100
  return p >= 10 ? `${Math.round(p)}%` : `${+p.toPrecision(2)}%`
}

export function entryCost (boss: Boss, ctx: LookupContext): number | null {
  let sum = 0
  for (const e of boss.entry) {
    const each = ctx.price(e.name)
    if (each == null) return null
    sum += each * e.qty
  }
  return sum
}

// Chance x price over the drops with a known rate and a price; rolled jewels
// at their unidentified price. A floor: unknown rates count as nothing.
export function lootPerKill (boss: Boss, ctx: LookupContext): number | null {
  let sum = 0
  let any = false
  for (const d of boss.drops) {
    if (d.chance == null) continue
    const price = d.variable ? unidPrice(ctx, d.name) : dropPrice(ctx, d.name, d.variant)
    if (price == null) continue
    sum += d.chance * price * (d.qty ?? 1)
    any = true
  }
  return any ? sum : null
}

function bossActions (boss: Boss, ctx: LookupContext): LookupAction[] {
  const out: LookupAction[] = []
  if (ctx.tools.has(BOSS_RUNS_TYPE)) out.push({ label: 'Open Boss runs', tool: BOSS_RUNS_TYPE })
  if (boss.source) out.push({ label: 'Drop rate source', url: boss.source.url })
  out.push({ label: 'poedb', url: `https://www.google.com/search?q=${encodeURIComponent(`site:poedb.tw/us ${boss.name}`)}` })
  return out
}

export function bossCard (boss: Boss, ctx: LookupContext): LookupCard {
  const cost = entryCost(boss, ctx)
  const loot = lootPerKill(boss, ctx)
  const entry: LookupRow[] = boss.entry.map(e => {
    const each = ctx.price(e.name)
    return { label: `${e.qty} × ${e.name}`, chaos: each == null ? null : each * e.qty, item: { name: e.name } }
  })
  if (boss.entry.length > 1 || (boss.entry[0]?.qty ?? 0) > 1) entry.push({ label: 'Entry total', chaos: cost })
  if (!boss.entry.length) entry.push({ label: 'No entry item: found in the world', dim: true })
  const drops = [...boss.drops]
    .map(d => ({ d, price: d.variable ? unidPrice(ctx, d.name) : dropPrice(ctx, d.name, d.variant) }))
    .sort((a, b) => (b.price ?? 0) - (a.price ?? 0))
    .slice(0, DROP_ROWS)
    .map(({ d, price }): LookupRow => {
      const label = d.chance != null ? `${d.name} · ${percent(d.chance)}` : d.name
      if (!d.variable) return { label, chaos: price ?? null, item: { name: d.name }, bulk: true }
      return unidRow(ctx, d.name, label)
    })
  const summary: LookupRow[] = []
  if (loot != null) summary.push({ label: 'Loot per kill (known rates)', chaos: loot })
  if (loot != null && cost != null && boss.entry.length) summary.push({ label: 'After entry cost', chaos: loot - cost })
  const source = boss.source
    ? `Rates: ${boss.source.label}${boss.source.kills ? `, ${boss.source.kills.toLocaleString('en-US')} kills` : ''}. Jewels count at their unidentified price; unknown rates aren't counted.`
    : 'No public drop rates for this boss.'
  return {
    id: `boss:${boss.id}`,
    group: 'Bosses',
    name: boss.name,
    sub: cost != null && boss.entry.length ? `Boss · entry ${formatPrice(cost)}` : 'Boss',
    icon: 'fas fa-dragon',
    sections: [
      { label: 'Entry', rows: entry },
      ...(summary.length ? [{ rows: summary }] : []),
      ...(drops.length ? [{ label: boss.drops.length > DROP_ROWS ? `Top ${DROP_ROWS} drops by price` : 'Drops', rows: drops }] : []),
      { text: [source] }
    ],
    actions: bossActions(boss, ctx)
  }
}

// Bosses by name, and the boss an entry fragment opens.
export const bossLookup: Lookup = (query, ctx) => {
  if (query.trim().length < MIN_QUERY) return []
  const hits = BOSSES
    .map(boss => ({
      boss,
      rank: Math.min(
        ...[matchRank(boss.name, query), ...boss.entry.map(e => matchRank(e.name, query) === 0 ? 1 : -1)]
          .map(r => r < 0 ? 9 : r)
      )
    }))
    .filter(h => h.rank < 2)
    .sort((a, b) => a.rank - b.rank)
    .slice(0, 4)
  return hits.map(h => bossCard(h.boss, ctx))
}

// Every boss that drops each item.
const DROPPED_BY = new Map<string, Array<{ boss: Boss, chance: number | null, variant?: string, variable?: boolean }>>()
for (const boss of BOSSES) {
  for (const d of boss.drops) {
    const list = DROPPED_BY.get(d.name) ?? []
    if (!list.some(x => x.boss.id === boss.id)) list.push({ boss, chance: d.chance, variant: d.variant, variable: d.variable })
    DROPPED_BY.set(d.name, list)
  }
}

export function droppedBy (name: string) {
  return DROPPED_BY.get(name) ?? []
}

// `nightmare`: Boss runs' settings, so Nightmare (T17) maps are listed too
// (null: the Boss runs module is off).
export function dropLookupWith (nightmare: BossPrefs | null): Lookup {
  return (query, ctx) => {
    if (query.trim().length < MIN_QUERY) return []
    const out: LookupCard[] = []
    const nm = nightmare ? nightmareDropSources(nightmare, ctx) : new Map<string, Array<{ name: string, copies: number | null, estimate: boolean }>>()
    // The closest names first: "awakened enl" before every other Awakened gem.
    const names = [...new Set([...DROPPED_BY.keys(), ...nm.keys()])].filter(n => matchRank(n, query) === 0).sort((a, b) => a.length - b.length)
    for (const name of names) {
      const bosses = DROPPED_BY.get(name) ?? []
      const maps = nm.get(name) ?? []
      const { variant, variable } = bosses[0] ?? {}
      // Likeliest first; Nightmare maps by estimated copies a kill.
      const sources = [
        ...bosses.map(({ boss, chance }) => ({
          name: boss.name,
          sort: chance ?? -1,
          boss,
          row: (): LookupRow => {
            const cost = entryCost(boss, ctx)
            return {
              label: chance != null ? `${boss.name} · ${percent(chance)} of kills` : boss.name,
              value: cost != null && boss.entry.length ? `entry ${formatPrice(cost)}` : undefined
            }
          }
        })),
        ...maps.map(m => ({
          name: m.name,
          sort: m.copies ?? -1,
          boss: null,
          row: (): LookupRow => ({
            label: m.copies == null ? m.name : m.copies > 1 ? `${m.name} · ${m.estimate ? '~' : ''}${+m.copies.toFixed(1)} a kill${m.estimate ? ' (est.)' : ''}` : `${m.name} · ${m.estimate ? '~' : ''}${percent(m.copies)} a kill${m.estimate ? ' (est.)' : ''}`,
            value: 'Nightmare map'
          })
        }))
      ].sort((a, b) => b.sort - a.sort)
      const rows: LookupRow[] = sources.map(s => s.row())
      out.push({
        id: `drop:${name}`,
        group: 'Where it drops',
        name: `${name} drops from ${sources.length === 1 ? sources[0].name : `${sources.length} bosses`}`,
        sub: 'Boss drop',
        icon: 'fas fa-gift',
        tip: { name },
        sections: [
          { rows: [variable ? unidRow(ctx, name, name) : { label: name, chaos: dropPrice(ctx, name, variant), item: { name }, bulk: true }] },
          { label: 'Dropped by', rows }
        ],
        actions: [
          ...sources.slice(0, 3).map(s => ({ label: s.name, search: s.name })),
          ...(ctx.tools.has(BOSS_RUNS_TYPE) ? [{ label: 'Open Boss runs', tool: BOSS_RUNS_TYPE }] : [])
        ]
      })
      if (out.length >= 3) break
    }
    return out
  }
}

export const dropLookup = dropLookupWith(null)
