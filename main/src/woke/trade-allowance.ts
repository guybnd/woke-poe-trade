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
import type { WokeTradeAllowance, WokeTradeAllowanceKind, WokeTradeAllowanceWindow } from '../../../ipc/woke-ops'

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
  private listeners = new Set<Listener>()

  constructor (private now: () => number = Date.now) {}

  // One trade reply. Replies without rate headers (or exchange calls) change nothing.
  record (kind: TradeKind, status: number, headers: Headers): void {
    if (kind !== 'search' && kind !== 'fetch') return
    const rules = parseRateHeaders(headers).filter(r => r.windows.length)
    const now = this.now()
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
    return { at: now, search: this.kindAt('search', now), fetch: this.kindAt('fetch', now) }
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

  listen (fn: Listener): () => void {
    this.listeners.add(fn)
    return () => { this.listeners.delete(fn) }
  }
}

export const tradeAllowance = new TradeAllowance()
