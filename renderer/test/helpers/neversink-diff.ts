// NeverSink's latest PoE 1 filter against ours, item by item (Guy
// 2026-12-01, WOKEPOET-857): the items his filter makes loud that ours
// hides, and the reverse, as a list for a person to read. A comparison
// only: nothing here changes our filter. The weekly job
// (.github/workflows/neversink-diff.yml) runs it through
// test/woke/neversink-diff.test.ts.
import { matchItem } from '@/web/woke/loot-filter/match'
import type { MatchResult } from '@/web/woke/loot-filter/match'
import type { FilterDoc } from '@/web/woke/loot-filter/parse'
import type { GroundItem } from './every-item'

export type Loudness = 'loud' | 'shown' | 'hidden'

// Loud: shown with a sound or a light beam, as both filters mark what's worth
// stopping for. Hidden: Hide, or Minimal.
export function loudness (m: MatchResult): Loudness {
  if (m.visibility !== 'Show') return 'hidden'
  const loud = m.actions.some(a => /^(PlayAlertSound|PlayAlertSoundPositional|CustomAlertSound|CustomAlertSoundOptional|PlayEffect)$/.test(a.key) && a.args[0] !== 'None')
  return loud ? 'loud' : 'shown'
}

// The rule that decided, as its file names it: "$type->x $tier->y".
function ruleName (m: MatchResult): string {
  const b = m.final?.block
  if (!b) return 'no rule'
  return b.type || b.tier ? `${b.type ?? '?'}/${b.tier ?? '?'}` : `line ${b.line}`
}

export interface DiffRow { label: string, cls: string, ns: string, ours: string }

export interface FilterDiff {
  // NeverSink loud, ours hides.
  nsLoudWeHide: DiffRow[]
  // Ours loud, NeverSink hides.
  weLoudNsHides: DiffRow[]
  checked: number
}

export function diffFilters (ns: FilterDoc, ours: FilterDoc, items: GroundItem[]): FilterDiff {
  // One row per base and pair of rules: a base whose white, blue and rare
  // copies land on the same rules is one row naming the rarities.
  const rows = [new Map<string, DiffRow & { rarities: string[] }>(), new Map<string, DiffRow & { rarities: string[] }>()]
  for (const g of items) {
    const a = matchItem(ns, g.facts, { brief: true })
    const b = matchItem(ours, g.facts, { brief: true })
    const la = loudness(a)
    const lb = loudness(b)
    const side = la === 'loud' && lb === 'hidden' ? 0 : lb === 'loud' && la === 'hidden' ? 1 : -1
    if (side < 0) continue
    const r = { cls: g.facts.itemClass ?? '?', ns: ruleName(a), ours: ruleName(b) }
    const key = [g.item.kind, g.item.name, r.ns, r.ours].join('|')
    const had = rows[side].get(key)
    if (had && g.rarity) had.rarities.push(g.rarity)
    else if (!had) rows[side].set(key, { ...r, label: g.rarity ? g.item.name : g.label, rarities: g.rarity ? [g.rarity] : [] })
  }
  const byClass = (x: DiffRow, y: DiffRow) => x.cls.localeCompare(y.cls) || x.label.localeCompare(y.label)
  const done = (m: Map<string, DiffRow & { rarities: string[] }>) => [...m.values()]
    .map(({ rarities, ...r }) => rarities.length ? { ...r, label: `${r.label} (${rarities.join(', ')})` } : r)
    .sort(byClass)
  return { nsLoudWeHide: done(rows[0]), weLoudNsHides: done(rows[1]), checked: items.length }
}

function table (title: string, why: string, rows: DiffRow[], max: number): string {
  let md = `### ${title} (${rows.length})\n\n${why}\n\n`
  if (!rows.length) return md + 'None.\n\n'
  md += '| Item | Class | NeverSink rule | Our rule |\n|---|---|---|---|\n'
  const cell = (s: string) => s.replace(/\|/g, '\\|')
  md += rows.slice(0, max).map(r => `| ${cell(r.label)} | ${cell(r.cls)} | \`${cell(r.ns)}\` | \`${cell(r.ours)}\` |`).join('\n') + '\n'
  if (rows.length > max) md += `\n…and ${rows.length - max} more.\n`
  return md + '\n'
}

export interface ReportInfo { version: string, level: string, league: string | null, areaLevel: number }

export function diffReport (d: FilterDiff, info: ReportInfo, max = 200): string {
  const prices = info.league ? `poe.ninja prices for ${info.league}` : 'our default prices (last league\'s guesses, before live prices load)'
  let md = `NeverSink ${info.version} (${info.level}) against our own filter at the same strictness, with ${prices}: ` +
    `${d.checked} items as they drop in an area of level ${info.areaLevel}. ` +
    'For us to read: nothing here changes our filter. A row is worth a look, not a bug: his tiers and ours price things differently.\n\n'
  md += table('NeverSink makes loud, we hide', 'He plays a sound or a beam for these; our filter hides them.', d.nsLoudWeHide, max)
  md += table('We make loud, NeverSink hides', 'Ours plays a sound or a beam for these; his filter hides them.', d.weLoudNsHides, max)
  return md
}
