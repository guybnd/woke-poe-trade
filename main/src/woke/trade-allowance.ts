// The trade site's allowance as its own replies report it: every trade and
// trade2 search and fetch reply (price checks through the proxy, PoE 1 and
// PoE 2, and the PoE 2 stash sync) carries X-Rate-Limit-Rules, and per rule
// X-Rate-Limit-<Rule> (max:period:penalty) and X-Rate-Limit-<Rule>-State
// (hits:period:penalty left). This keeps the latest of each per kind and
// sends it to the overlay (woke-event topic 'trade-allowance', op
// 'trade-allowance'), for an allowance meter. Pure apart from the clock.
//
// A window's hits are what the site said at the last reply; with no reply
// since, they count as gone once that window's period has passed (the site
// doesn't say how its hits spread inside the window, so nothing finer).
import { parseRateHeaders, parseRetryAfter } from './personal/rate-limit'
import type { TradeKind } from './trade-traffic'
import type { WokeTradeAllowance, WokeTradeAllowanceKind, WokeTradeAllowanceWindow, WokeTradeCalls, WokeTradeUsage } from '../../../ipc/woke-ops'

export type TradeSource = 'overlay' | 'stash-sync'
// tool: which overlay tool (the stash sync is its own); category: the stash
// sync's trade category, or the price check's item type ("Rare belts").
export interface CallInfo { source: TradeSource, tool?: 'price-check' | 'other', category?: string | null }
type Tool = 'price-check' | 'other' | 'stash-sync'
// The longest window the site has (3 hours) and some slack; calls older drop.
const KEEP_MS = 3 * 60 * 60 * 1000 + 60_000
const MAX_CALLS = 20_000

type Headers = Record<string, string | string[] | undefined>
type Kind = 'search' | 'fetch'
type Listener = (snapshot: WokeTradeAllowance) => void

interface Stored {
  at: number
  policy: string | null
  rules: Array<{ name: string, windows: Array<{ max: number, period: number, penalty: number, hits: number, active: number }> }>
  blockedUntil: number
}

function header (headers: Headers, name: string): string | undefined {
  for (const key of Object.keys(headers)) {
    if (key.toLowerCase() !== name) continue
    const v = headers[key]
    return Array.isArray(v) ? v[0] : v
  }
  return undefined
}

export class TradeAllowance {
  private kinds: Partial<Record<Kind, Stored>> = {}
  private calls: Array<{ at: number, kind: Kind, source: TradeSource, tool: Tool, category: string | null }> = []
  private listeners = new Set<Listener>()

  constructor (private now: () => number = Date.now) {}

  // One trade reply. Replies without rate headers (or exchange calls) change nothing.
  record (kind: TradeKind, status: number, headers: Headers, info: CallInfo = { source: 'overlay' }): void {
    if (kind !== 'search' && kind !== 'fetch') return
    const rules = parseRateHeaders(headers).filter(r => r.windows.length)
    const now = this.now()
    this.calls.push({ at: now, kind, source: info.source, tool: info.source === 'stash-sync' ? 'stash-sync' : info.tool ?? 'other', category: info.category ?? null })
    if (this.calls.length > MAX_CALLS || (this.calls[0] && now - this.calls[0].at > KEEP_MS)) this.calls = this.calls.filter(c => now - c.at <= KEEP_MS).slice(-MAX_CALLS)
    const old = this.kinds[kind]
    let blockedUntil = old && old.blockedUntil > now ? old.blockedUntil : 0
    if (!rules.length && status !== 429) return
    const stored: Stored = {
      at: now,
      policy: header(headers, 'x-rate-limit-policy') ?? old?.policy ?? null,
      rules: rules.length
        ? rules.map(r => ({
          name: r.name,
          windows: r.windows.map(w => {
            const s = r.state.find(x => x.period === w.period)
            if (s && s.active > 0) blockedUntil = Math.max(blockedUntil, now + s.active * 1000)
            return { ...w, hits: s?.hits ?? 0, active: s?.active ?? 0 }
          })
        }))
        : old?.rules ?? [],
      blockedUntil
    }
    if (status === 429) {
      const retry = parseRetryAfter(header(headers, 'retry-after'), now)
      stored.blockedUntil = Math.max(stored.blockedUntil, retry ?? now + 60_000)
    }
    this.kinds[kind] = stored
    const snap = this.snapshot()
    for (const fn of this.listeners) {
      try { fn(snap) } catch {}
    }
  }

  snapshot (): WokeTradeAllowance {
    const now = this.now()
    const search = this.kindAt('search', now)
    const fetch = this.kindAt('fetch', now)
    return { at: now, search, fetch, usage: this.usage(now, [search, fetch]) }
  }

  // Our calls over each window length the site announced.
  private usage (now: number, kinds: Array<WokeTradeAllowanceKind | null>): WokeTradeUsage[] {
    const periods = [...new Set(kinds.flatMap(k => k?.windows.map(w => w.period) ?? []))].sort((a, b) => a - b)
    const add = (to: WokeTradeCalls, kind: Kind) => { if (kind === 'search') to.searches++; else to.fetches++ }
    return periods.map(period => {
      const u: WokeTradeUsage = {
        period,
        bySource: { overlay: { searches: 0, fetches: 0 }, 'stash-sync': { searches: 0, fetches: 0 } },
        byCategory: {},
        byTool: { 'price-check': { searches: 0, fetches: 0 }, 'stash-sync': { searches: 0, fetches: 0 }, other: { searches: 0, fetches: 0 } },
        byType: []
      }
      const types = new Map<string, WokeTradeUsage['byType'][number]>()
      for (const c of this.calls) {
        if (now - c.at >= period * 1000) continue
        add(u.bySource[c.source], c.kind)
        add(u.byTool[c.tool], c.kind)
        if (c.source === 'stash-sync') add(u.byCategory[c.category ?? 'all'] ??= { searches: 0, fetches: 0 }, c.kind)
        // Item types: the sync's categories and the price check's items.
        if (c.tool === 'other' || !c.category || (c.tool === 'stash-sync' && c.category === 'all')) continue
        const id = `${c.tool}:${c.category}`
        let t = types.get(id)
        if (!t) { t = { tool: c.tool, key: c.category, searches: 0, fetches: 0 }; types.set(id, t) }
        add(t, c.kind)
      }
      u.byType = [...types.values()].sort((a, b) => (b.searches + b.fetches) - (a.searches + a.fetches))
      return u
    })
  }

  private kindAt (kind: Kind, now: number): WokeTradeAllowanceKind | null {
    const s = this.kinds[kind]
    if (!s) return null
    const windows: WokeTradeAllowanceWindow[] = s.rules.flatMap(r => r.windows.map(w => {
      const expired = now - s.at >= w.period * 1000
      return { rule: r.name, max: w.max, period: w.period, penalty: w.penalty, hits: expired ? 0 : w.hits, share: w.max > 0 ? (expired ? 0 : w.hits) / w.max : 0 }
    }))
    const fullest = windows.reduce<WokeTradeAllowanceWindow | null>((a, w) => !a || w.share > a.share || (w.share === a.share && w.period > a.period) ? w : a, null)
    return { policy: s.policy, readAt: s.at, windows, fullest, blockedUntil: s.blockedUntil > now ? s.blockedUntil : null }
  }

  // Forgets every reply and call (the fake-game specs share one app).
  clear (): void {
    this.kinds = {}
    this.calls = []
  }

  listen (fn: Listener): () => void {
    this.listeners.add(fn)
    return () => { this.listeners.delete(fn) }
  }
}

export const tradeAllowance = new TradeAllowance()
