// The overlay's own trade site calls (price check, trade searches), as the
// proxy (proxy.ts) passes them on. The PoE 2 stash sync
// (personal/poe2-stash-sync.ts) waits while one is under way or just ended,
// so price checks keep the allowance first, and reads the rate-limit headers
// they bring back. Nothing here changes those calls.

export type TradeKind = 'search' | 'fetch' | 'other'
type Headers = Record<string, string | string[] | undefined>
// Who in the overlay made a call, as its X-Woke-Trade header said
// ("price-check;<item type>" or "other"); the proxy takes the header off.
export interface TradeTag { tool: 'price-check' | 'other', type: string | null }
type Listener = (kind: TradeKind, status: number, headers: Headers, tag: TradeTag) => void

export const TRADE_TAG_HEADER = 'x-woke-trade'
export function parseTradeTag (raw: string | string[] | undefined): TradeTag {
  const v = Array.isArray(raw) ? raw[0] : raw
  if (!v) return { tool: 'other', type: null }
  const [tool, type] = v.split(';')
  let label: string | null = null
  try { label = type ? decodeURIComponent(type).slice(0, 60) : null } catch {}
  return { tool: tool === 'price-check' ? 'price-check' : 'other', type: label }
}

// /api/trade/search/<league>, /api/trade2/search/poe2/<league>, .../fetch/<ids>, .../exchange/...
const TRADE_PATH = /^\/api\/trade2?\/(search|fetch|exchange)\//

export function tradeKind (path: string): TradeKind | null {
  const m = TRADE_PATH.exec(path)
  if (!m) return null
  return m[1] === 'fetch' ? 'fetch' : m[1] === 'search' ? 'search' : 'other'
}

// A trade call ended this recently still counts as busy: a price check
// often follows a search with its fetches.
export const QUIET_MS = 8000
const STUCK_MS = 60_000

export class TradeTraffic {
  // When each call under way started (oldest first).
  private starts: Array<{ token: number, at: number }> = []
  private lastEnd = -Infinity
  private listeners = new Set<Listener>()

  constructor (private now: () => number = Date.now) {}

  // Returns the call's token for ended()/failed().
  started (): number {
    const token = ++this.last
    this.starts.push({ token, at: this.now() })
    return token
  }
  private last = 0
  private drop (token?: number) {
    if (token == null) this.starts.shift()
    else this.starts = this.starts.filter(s => s.token !== token)
  }

  ended (kind: TradeKind, status: number, headers: Headers, token?: number, tag: TradeTag = { tool: 'other', type: null }) {
    this.drop(token)
    this.lastEnd = this.now()
    for (const fn of this.listeners) {
      try { fn(kind, status, headers, tag) } catch {}
    }
  }

  // A call that failed before any reply.
  failed (token?: number) {
    this.drop(token)
    this.lastEnd = this.now()
  }

  // How long until the overlay's trade calls leave room (0 = now).
  busyFor (): number {
    // A call that never ended (dropped somewhere) stops counting after a minute.
    const now = this.now()
    this.starts = this.starts.filter(s => now - s.at < STUCK_MS)
    if (this.starts.length) return QUIET_MS
    return Math.max(0, this.lastEnd + QUIET_MS - this.now())
  }

  listen (fn: Listener): () => void {
    this.listeners.add(fn)
    return () => { this.listeners.delete(fn) }
  }
}

export const tradeTraffic = new TradeTraffic()
