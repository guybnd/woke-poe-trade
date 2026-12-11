// Ctrl+Space in PoE 2: boss cards (entry, drops, loot and profit a kill) and
// "where does this drop", from Boss runs' PoE 2 table (bosses.ts). Mirrors
// PoE 1's search/lookups/bosses.ts cards. search.ts feeds it to the palette.
import { matchRank } from '../../search/search'
import type { Lookup, LookupCard, LookupRow } from '../../search/lookups/types'
import { BOSS_RUNS_TYPE } from '../widget'
import { smallLabel, toSmall } from '../../ui/small-unit'
import type { Boss } from '../bosses'

// An entry cost in chaos as the card writes it: "40 ex" once the exalt rate is
// known (PoE 2's small unit), "40 c" before prices load.
const entryText = (chaos: number) => `${Math.round(toSmall(chaos))} ${smallLabel()}`

const DROP_ROWS = 12
const MIN_QUERY = 4

type PriceOf = (name: string) => number | null

function percent (chance: number): string {
  const p = chance * 100
  return p >= 10 ? `${Math.round(p)}%` : `${+p.toPrecision(2)}%`
}

export function poe2EntryCost (boss: Boss, price: PriceOf): number | null {
  if (boss.entryUnknown) return null
  let sum = 0
  for (const e of boss.entry) {
    const each = price(e.name)
    if (each == null) return null
    sum += each * e.qty
  }
  return sum
}

// Estimated chance x price over the priced drops. Null with nothing priced.
export function poe2LootPerKill (boss: Boss, price: PriceOf): number | null {
  let sum = 0
  let any = false
  for (const d of boss.drops) {
    const pct = boss.estimates?.[d.name]
    const p = price(d.name)
    if (pct == null || p == null) continue
    sum += pct / 100 * p
    any = true
  }
  return any ? sum : null
}

function bossCard (boss: Boss, price: PriceOf, tools: ReadonlySet<string>): LookupCard {
  const cost = poe2EntryCost(boss, price)
  const loot = poe2LootPerKill(boss, price)
  const entry: LookupRow[] = boss.entryUnknown
    ? [{ label: 'Not known yet', dim: true }]
    : boss.entry.map(e => {
        const each = price(e.name)
        return { label: `${e.qty} × ${e.name}`, chaos: each == null ? null : each * e.qty, item: { name: e.name } }
      })
  if (boss.entry.length > 1) entry.push({ label: 'Entry total', chaos: cost })
  const drops = boss.drops
    .map(d => ({ d, p: price(d.name) }))
    .sort((a, b) => (b.p ?? 0) - (a.p ?? 0))
    .slice(0, DROP_ROWS)
    .map(({ d, p }): LookupRow => {
      const pct = boss.estimates?.[d.name]
      return { label: pct != null ? `${d.name} · ~${percent(pct / 100)}` : d.name, chaos: p, item: { name: d.name }, bulk: true }
    })
  const summary: LookupRow[] = []
  if (loot != null) summary.push({ label: 'Loot per kill (estimate)', chaos: loot })
  if (loot != null && cost != null) summary.push({ label: 'After entry cost', chaos: loot - cost })
  return {
    id: `poe2-boss:${boss.id}`,
    group: 'Bosses',
    name: boss.name,
    sub: cost != null ? `Boss · entry ${entryText(cost)}` : 'Boss',
    icon: 'fas fa-dragon',
    sections: [
      { label: 'Entry', rows: entry },
      ...(summary.length ? [{ rows: summary }] : []),
      ...(drops.length ? [{ label: boss.drops.length > DROP_ROWS ? `Top ${DROP_ROWS} drops by price` : 'Drops', rows: drops }] : []),
      {
        text: [
        `No public drop rates for this boss. ~ is ${boss.estimateSource?.label ?? 'an estimate'}.`,
        ...(boss.arenaUnknown ? ['Arena unknown: Boss runs can\'t tell when you fight it, so log kills by hand.'] : [])
        ]
      }
    ],
    actions: [
      ...(tools.has(BOSS_RUNS_TYPE) ? [{ label: 'Open Boss runs', tool: BOSS_RUNS_TYPE }] : []),
      ...(boss.source ? [{ label: 'poe2wiki', url: boss.source.url }] : [])
    ]
  }
}

export function poe2BossLookup (bosses: Boss[], price: PriceOf): Lookup {
  return (query, ctx) => {
    if (query.trim().length < MIN_QUERY) return []
    const tools = ctx?.tools ?? new Set<string>()
    const rank = (r: number) => r < 0 ? 9 : r
    const hits = bosses
      .map(boss => ({ boss, rank: Math.min(rank(matchRank(boss.name, query)), ...boss.entry.map(e => matchRank(e.name, query) === 0 ? 1 : 9)) }))
      .filter(h => h.rank < 2)
      .sort((a, b) => a.rank - b.rank)
      .slice(0, 4)
    const out = hits.map(h => bossCard(h.boss, price, tools))
    // Where it drops: the closest names first.
    const names = [...new Set(bosses.flatMap(b => b.drops.map(d => d.name)))]
      .filter(n => matchRank(n, query) === 0)
      .sort((a, b) => a.length - b.length)
      .slice(0, 3)
    for (const name of names) {
      const from = bosses.filter(b => b.drops.some(d => d.name === name))
      out.push({
        id: `poe2-drop:${name}`,
        group: 'Where it drops',
        name: `${name} drops from ${from.length === 1 ? from[0].name : `${from.length} bosses`}`,
        sub: 'Boss drop',
        icon: 'fas fa-gift',
        tip: { name },
        sections: [
          { rows: [{ label: name, chaos: price(name), item: { name }, bulk: true }] },
          {
            label: 'Dropped by',
            rows: from.map(b => {
              const pct = b.estimates?.[name]
              const cost = poe2EntryCost(b, price)
              return { label: pct != null ? `${b.name} · ~${percent(pct / 100)} of kills` : b.name, value: cost != null ? `entry ${entryText(cost)}` : undefined }
            })
          }
        ],
        actions: [
          ...from.slice(0, 3).map(b => ({ label: b.name, search: b.name })),
          ...(tools.has(BOSS_RUNS_TYPE) ? [{ label: 'Open Boss runs', tool: BOSS_RUNS_TYPE }] : [])
        ]
      })
    }
    return out
  }
}
