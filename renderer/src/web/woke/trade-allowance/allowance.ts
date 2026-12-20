// The trade allowance card's words and numbers (Guy's picks, 2026-12-08:
// hover D2 by tool + item types, act A2 advice with buttons plus his item type
// chart with Exclude, lock L2 the error says why). Pure: the snapshot comes
// from main (main/src/woke/trade-allowance.ts).
import type { WokeTradeAllowance, WokeTradeAllowanceKind, WokeTradeAllowanceWindow, WokeTradeCalls, WokeTradeUsage } from '@ipc/woke-ops'

export type AllowanceKind = 'search' | 'fetch'
export type Level = 'ok' | 'warn' | 'bad'

// Amber from half the window, red from 80% (placement B).
export const WARN_SHARE = 0.5
export const BAD_SHARE = 0.8

export const KIND_LABEL: Record<AllowanceKind, string> = { search: 'Searches', fetch: 'Item reads' }
const UNIT: Record<AllowanceKind, [string, string]> = { search: ['search', 'searches'], fetch: ['read', 'reads'] }
export const TOOL_LABEL = { 'price-check': 'Price check', 'stash-sync': 'Stash sync', 'other': 'Other tools' } as const
export type Tool = keyof typeof TOOL_LABEL

export function levelOf (share: number): Level {
  return share >= BAD_SHARE ? 'bad' : share >= WARN_SHARE ? 'warn' : 'ok'
}

export function periodLabel (sec: number): string {
  if (sec < 60) return `${sec} s`
  if (sec < 3600) return `${Math.round(sec / 60)} min`
  return `${+(sec / 3600).toFixed(1)} h`
}

export function waitLabel (ms: number): string {
  const s = Math.max(1, Math.ceil(ms / 1000))
  if (s < 60) return `${s} s`
  const m = Math.floor(s / 60)
  const r = s % 60
  if (m < 60) return r ? `${m} min ${r} s` : `${m} min`
  const h = Math.floor(m / 60)
  return m % 60 ? `${h} h ${m % 60} min` : `${h} h`
}

// "3m", "40s", "2h": the card head's clock beside the ring.
export function shortWait (ms: number): string {
  const s = Math.max(1, Math.ceil(ms / 1000))
  if (s < 60) return `${s}s`
  const m = Math.ceil(s / 60)
  return m < 60 ? `${m}m` : `${Math.ceil(m / 60)}h`
}

const count = (c: WokeTradeCalls | undefined, kind: AllowanceKind) => c ? (kind === 'search' ? c.searches : c.fetches) : 0
export const unit = (kind: AllowanceKind, n: number) => UNIT[kind][n === 1 ? 0 : 1]

// The kind to show first: a blocked one, else the fuller one.
export function worstKind (a: WokeTradeAllowance | null): AllowanceKind | null {
  if (!a) return null
  const s = a.search
  const f = a.fetch
  if (!s && !f) return null
  if (s?.blockedUntil && !f?.blockedUntil) return 'search'
  if (f?.blockedUntil && !s?.blockedUntil) return 'fetch'
  return (s?.fullest?.share ?? -1) >= (f?.fullest?.share ?? -1) ? 'search' : 'fetch'
}

export function topShare (a: WokeTradeAllowance | null): number {
  if (!a) return 0
  const blocked = !!a.search?.blockedUntil || !!a.fetch?.blockedUntil
  return blocked ? 1 : Math.max(a.search?.fullest?.share ?? 0, a.fetch?.fullest?.share ?? 0)
}

export function usageFor (a: WokeTradeAllowance, period: number): WokeTradeUsage | null {
  return a.usage.find(u => u.period === period) ?? null
}

// "13/60 · 5 min": the window most used.
export function meterLine (k: WokeTradeAllowanceKind | null): string {
  const w = k?.fullest
  if (!w) return '—'
  return `${w.hits}/${w.max} · ${periodLabel(w.period)}`
}

export interface ToolRow { tool: Tool, label: string, n: number }
export interface TypeRow { tool: 'price-check' | 'stash-sync', key: string, label: string, item: string | null, n: number, searches: number, canExclude: boolean, excluded: boolean }
export interface Card {
  kind: AllowanceKind
  label: string
  window: WokeTradeAllowanceWindow
  level: Level
  // When the window's count runs out with no new call (its period since the last reply).
  clearsIn: number
  blockedFor: number
  tools: ToolRow[]
  types: TypeRow[]
  advice: string[]
  // The same advice for the card's chips (round-2 polish ta-card): a short
  // text, the sentence for the hover, and the sync's top type to Exclude.
  tips: AdviceTip[]
  syncShare: number
}
export interface AdviceTip {
  kind: 'sync' | 'top' | 'clears'
  line: string
  short: string
  // sync: the stash sync type most used, when it can still be left out.
  exclude: { key: string, label: string } | null
}

// The stash sync's trade category keys and their names (main's options).
export type Labels = Record<string, string>

function typeLabel (row: WokeTradeUsage['byType'][number], labels: Labels): { label: string, item: string | null } {
  if (row.tool === 'stash-sync') return { label: labels[row.key] ?? row.key, item: null }
  // "=Name": one item (a unique), shown with its tooltip.
  if (row.key.startsWith('=')) return { label: row.key.slice(1), item: row.key.slice(1) }
  return { label: row.key, item: null }
}

// excluded: the sync's types already left out (no Exclude on them).
export function cardFor (a: WokeTradeAllowance, kind: AllowanceKind, labels: Labels, now: number, syncOn: boolean, excluded: string[] = []): Card | null {
  const k = a[kind]
  const w = k?.fullest
  if (!k || !w) return null
  const u = usageFor(a, w.period)
  const tools: ToolRow[] = (Object.keys(TOOL_LABEL) as Tool[])
    .map(tool => ({ tool, label: TOOL_LABEL[tool], n: count(u?.byTool?.[tool], kind) }))
    .filter(r => r.n > 0 || (r.tool === 'stash-sync' && syncOn) || r.tool === 'price-check')
  const types: TypeRow[] = (u?.byType ?? [])
    .map(t => ({ ...typeLabel(t, labels), tool: t.tool, key: t.key, n: count(t, kind), searches: t.searches, canExclude: t.tool === 'stash-sync' && t.key in labels && !excluded.includes(t.key), excluded: t.tool === 'stash-sync' && excluded.includes(t.key) }))
    .filter(t => t.n > 0)
    .sort((x, y) => y.n - x.n)
    .slice(0, 6)
  const level = k.blockedUntil ? 'bad' : levelOf(w.share)
  const clearsIn = Math.max(0, k.readAt + w.period * 1000 - now)
  const blockedFor = k.blockedUntil ? Math.max(0, k.blockedUntil - now) : 0
  const sync = tools.find(t => t.tool === 'stash-sync')?.n ?? 0
  const ours = tools.reduce((s, t) => s + t.n, 0)
  const tips: AdviceTip[] = []
  if (level !== 'ok') {
    const top = types[0]
    const syncTop = types.find(t => t.tool === 'stash-sync')
    if (sync > 0 && sync * 3 >= ours) {
      tips.push({
        kind: 'sync',
        line: `Stash sync used ${sync} of these ${w.hits}${syncTop ? `, most on ${syncTop.label.toLowerCase()} (${syncTop.n})` : ''}. Exclude a type below, or pause the sync.`,
        short: `sync ${sync}${syncTop ? ` · ${syncTop.label.toLowerCase()} ${syncTop.n}` : ''}`,
        exclude: syncTop?.canExclude ? { key: syncTop.key, label: syncTop.label } : null
      })
    }
    if (top && top.tool === 'price-check') {
      tips.push({
        kind: 'top',
        line: kind === 'fetch'
          ? `${top.label}: ${top.n} ${unit(kind, top.n)} from ${top.searches} price ${top.searches === 1 ? 'check' : 'checks'}.`
          : `${top.label}: ${top.n} ${unit(kind, top.n)}.`,
        short: `${top.label} ${top.n}`,
        exclude: null
      })
    }
    if (!blockedFor && clearsIn > 0) tips.push({ kind: 'clears', line: `The ${periodLabel(w.period)} window clears within ${waitLabel(clearsIn)}.`, short: shortWait(clearsIn), exclude: null })
  }
  const advice = tips.map(t => t.line)
  return { kind, label: KIND_LABEL[kind], window: w, level, clearsIn, blockedFor, tools, types, advice, tips, syncShare: ours ? sync / ours : 0 }
}

// The lockout's why (pick L2): "16 searches in 60 s (limit 15): 11 price
// checks, 4 stash sync, 1 other." Null when nothing's known.
export function lockWhy (a: WokeTradeAllowance | null): { line: string, sync: number } | null {
  const kind = worstKind(a)
  if (!a || !kind) return null
  const k = a[kind]!
  const w = k.fullest
  if (!w) return null
  const u = usageFor(a, w.period)
  const parts: string[] = []
  let sync = 0
  for (const tool of Object.keys(TOOL_LABEL) as Tool[]) {
    const n = count(u?.byTool?.[tool], kind)
    if (!n) continue
    if (tool === 'stash-sync') sync = n
    // Searches by price check ("12 price checks"); reads by what read them.
    parts.push(tool === 'price-check'
      ? (kind === 'search' ? `${n} price ${n === 1 ? 'check' : 'checks'}` : `${n} by price check`)
      : tool === 'stash-sync' ? `${n} stash sync` : `${n} other`)
  }
  const head = `${w.hits} ${unit(kind, w.hits)} in ${periodLabel(w.period)} (limit ${w.max})`
  return { line: parts.length ? `${head}: ${parts.join(', ')}.` : `${head}.`, sync }
}
