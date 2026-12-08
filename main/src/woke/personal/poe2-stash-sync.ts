// PoE 2 stash sync (experimental, off until turned on): GGG has no PoE 2 stash
// API, and the PoE 1 stash pages ignore PoE 2. What does work is the PoE 2
// trade site, searched by your own account with your login: it lists every
// item in your PUBLIC tabs, with its tab name, place and price note. Private
// tabs aren't seen at all.
//
// A search returns at most 100 ids, so the stash is listed in buckets (item
// category, then sale type, then price band, then sub-category and rarity),
// each split again while it holds more than 100. Only ids not read before are
// fetched (10 a call); ids no longer listed are dropped once a listing ends
// complete. Calls share the trade site's allowance with price checks: they use
// a third of every window the site announces, wait while a price check is
// under way, stop on any 429, and fetch at most MAX_FETCHES per sync (the
// rest comes on the next one).
import path from 'path'
import { gameDataDir, leagueName, readJson, writeAtomic, writeQueue } from '../data-files'
import { RateLimiter } from './rate-limit'
import type { LimiterOptions } from './rate-limit'
import { POE_SITE } from './stash-reader'
import type { Fetcher, HttpReply } from './stash-reader'
import { itemFields } from './trade-history'
import type { ItemFields } from './trade-history'
import type { TradeKind } from '../trade-traffic'

export type Poster = (url: string, body: string) => Promise<HttpReply>

export interface Poe2StashItem extends ItemFields {
  id: string
  tab: string
  x: number
  y: number
  // The listing's price note; null when the tab or item has none.
  ask: { amount: number, currency: string } | null
  indexed: number
  readAt: number
}

export interface Poe2StashCache {
  version: 1
  league: string
  account: string
  items: Poe2StashItem[]
  // When a listing last ended complete, and how many items the site listed.
  listedAt: number | null
  listed: number | null
  // Last sync's end.
  readAt: number | null
}

export interface Poe2SyncError {
  kind: 'signed-out' | 'rate-limited' | 'failed' | 'busy'
  message: string
  retryAt?: number
}

export interface Poe2SyncStatus {
  running: boolean
  phase: 'listing' | 'reading' | null
  // listing: searches made; reading: items read of those to read this sync.
  progress: { done: number, total: number } | null
  // Listed on the site but not read yet (the per-sync cap, a stop).
  waiting: number
  // The last listing couldn't split a bucket under 100: this many not seen.
  unseen: number
  error: Poe2SyncError | null
}

export interface Poe2StashReply extends Poe2StashCache, Poe2SyncStatus {
  // When Sync now is allowed again; null: now.
  nextSyncAt: number | null
}


export type SyncMode = 'manual' | 'auto' | 'none'

export interface SyncDeps {
  get: Fetcher
  post: Poster
  now: () => number
  sleep: (ms: number) => Promise<void>
  // ms until the overlay's own trade calls leave room (trade-traffic.ts).
  busyFor?: () => number
  onStatus?: (r: Poe2StashReply) => void
  dir?: () => string
  log?: (line: string) => void
  signedOut?: () => void
  searchLimiter?: RateLimiter
  fetchLimiter?: RateLimiter
  // Each of the sync's own replies, for the shared allowance (trade-allowance.ts).
  report?: (kind: TradeKind, status: number, headers: HttpReply['headers']) => void
}

// Quiet syncs (between maps) at most this often: about 13% of the 3-hour
// search allowance for a big stash.
export const AUTO_EVERY_MS = 60 * 60 * 1000
// Sync now waits this long after the last sync of any kind (its start or its
// end, whichever is later; the end is kept in the file, so a restart keeps it).
export const MANUAL_GAP_MS = 15 * 60 * 1000
// Fetch calls (10 items each) per sync at most.
export const MAX_FETCHES = 100
// Searches per sync at most: a stash that won't split stops here.
export const MAX_SEARCHES = 80
// Stop rather than wait longer than this for the limit.
export const MAX_WAIT_MS = 3 * 60 * 1000
// Stop when price checks keep the site busy this long in a row.
export const MAX_BUSY_MS = 3 * 60 * 1000
// A search's page of ids.
export const PAGE = 100
const FETCH_IDS = 10
// Items read longer ago than this are read again when the sync has calls left
// (a price note or tab changed without a new id).
export const REFRESH_MS = 24 * 60 * 60 * 1000

// A third of each window the site sent when this was written; the replies'
// own headers replace these after the first call.
export const SEARCH_LIMITS: LimiterOptions = {
  minGapMs: 5000,
  share: 1 / 3,
  assumed: [
    { max: 3, period: 5, penalty: 60 },
    { max: 8, period: 10, penalty: 60 },
    { max: 15, period: 60, penalty: 120 },
    { max: 60, period: 300, penalty: 1800 },
    { max: 600, period: 10800, penalty: 3600 }
  ]
}
export const FETCH_LIMITS: LimiterOptions = {
  minGapMs: 1000,
  share: 1 / 3,
  assumed: [
    { max: 6, period: 4, penalty: 10 },
    { max: 12, period: 4, penalty: 60 },
    { max: 16, period: 12, penalty: 60 },
    { max: 100, period: 300, penalty: 1800 },
    { max: 1000, period: 10800, penalty: 3600 }
  ]
}

// The PoE 2 trade site's item categories (its /api/trade2/data/filters).
export const CATEGORIES = ['weapon', 'armour', 'accessory', 'gem', 'jewel', 'flask', 'map', 'card', 'sanctum.relic', 'currency']
export const SUB_CATEGORIES: Record<string, string[]> = {
  weapon: ['weapon.onemelee', 'weapon.unarmed', 'weapon.twomelee', 'weapon.ranged', 'weapon.caster', 'weapon.talisman'],
  armour: ['armour.helmet', 'armour.chest', 'armour.gloves', 'armour.boots', 'armour.quiver', 'armour.shield', 'armour.focus', 'armour.buckler'],
  accessory: ['accessory.amulet', 'accessory.belt', 'accessory.ring'],
  gem: ['gem.activegem', 'gem.supportgem', 'gem.metagem'],
  flask: ['flask.life', 'flask.mana', 'flask.charm'],
  map: ['map.waystone', 'map.fragment', 'map.logbook', 'map.breachstone', 'map.barya', 'map.bosskey', 'map.ultimatum', 'map.tablet'],
  currency: ['currency.omen', 'currency.socketable', 'currency.rune', 'currency.soulcore', 'currency.idol']
}
const RARITIES = ['normal', 'magic', 'rare', 'unique']
// Price bands, in exalted orb equivalent (the site's default unit).
export const PRICE_CUTS = [0, 1, 3, 10, 30, 100, 300, 1000, 5000]

// buyout: the site's default sale type (buyout or fixed price), the only one
// its price filter can split.
export type SaleType = 'buyout' | 'priced_with_info' | 'unpriced'
export interface Bucket {
  category?: string
  // The category is one of SUB_CATEGORIES (split from its parent).
  sub?: boolean
  sale?: SaleType
  price?: { min: number, max?: number }
  rarity?: string
}

export function searchBody (account: string, b: Bucket): string {
  const trade: Record<string, unknown> = { account: { input: account } }
  // Left out: buyout or fixed price only.
  if (b.sale !== 'buyout') trade.sale_type = { option: b.sale ?? 'any' }
  if (b.price) trade.price = b.price.max == null ? { min: b.price.min } : { min: b.price.min, max: b.price.max }
  const type: Record<string, unknown> = {}
  if (b.category) type.category = { option: b.category }
  if (b.rarity) type.rarity = { option: b.rarity }
  const filters: Record<string, unknown> = { trade_filters: { filters: trade } }
  if (Object.keys(type).length) filters.type_filters = { filters: type }
  return JSON.stringify({ query: { status: { option: 'any' }, filters }, sort: { price: 'asc' } })
}

const round = (n: number) => Math.round(n * 100) / 100

// The buckets a bucket of more than PAGE items splits into; none: it can't
// split further (its first PAGE ids are all it shows).
export function splitBucket (b: Bucket): Bucket[] {
  if (!b.category) return CATEGORIES.map(category => ({ category }))
  if (!b.sale) return (['buyout', 'priced_with_info', 'unpriced'] as const).map(sale => ({ ...b, sale }))
  if (b.sale === 'buyout' && !b.price) {
    return PRICE_CUTS.map((min, i) => ({ ...b, price: i + 1 < PRICE_CUTS.length ? { min, max: PRICE_CUTS[i + 1] } : { min } }))
  }
  if (b.price) {
    const { min, max } = b.price
    const mid = round(max == null ? Math.max(1, min) * 4 : min > 0 ? Math.sqrt(min * max) : max / 2)
    // Narrow enough: many items at one price. Split by kind instead.
    const narrow = max != null && (max - min < 0.02 || mid <= min || mid >= max)
    if (!narrow) return [{ ...b, price: { min, max: mid } }, { ...b, price: max == null ? { min: mid } : { min: mid, max } }]
  }
  if (!b.sub && b.category && SUB_CATEGORIES[b.category]) return SUB_CATEGORIES[b.category].map(category => ({ ...b, category, sub: true }))
  if (!b.rarity && b.category !== 'currency' && !b.category?.startsWith('currency.')) return RARITIES.map(rarity => ({ ...b, rarity }))
  return []
}

export function describeBucket (b: Bucket): string {
  const parts = [b.category ?? 'all', b.sale ?? '', b.price ? `${b.price.min}-${b.price.max ?? ''}ex` : '', b.rarity ?? '']
  return parts.filter(Boolean).join(' ')
}

type Raw = Record<string, unknown>
const num = (v: unknown) => typeof v === 'number' && Number.isFinite(v) ? v : undefined
const str = (v: unknown) => typeof v === 'string' ? v : ''

export function parseSearch (body: string): { id: string, total: number, result: string[] } | null {
  let j: unknown
  try { j = JSON.parse(body) } catch { return null }
  const r = j as Raw | null
  if (!r || typeof r.id !== 'string' || !Array.isArray(r.result)) return null
  const result = r.result.filter((x): x is string => typeof x === 'string')
  return { id: r.id, total: num(r.total) ?? result.length, result }
}

// One fetch result: the item, where it sits and its note. Null when it isn't one.
export function parseListing (e: unknown, readAt: number): Poe2StashItem | null {
  if (!e || typeof e !== 'object') return null
  const r = e as Raw
  const item = (r.item && typeof r.item === 'object' ? r.item : null) as Raw | null
  const listing = (r.listing && typeof r.listing === 'object' ? r.listing : null) as Raw | null
  const id = str(r.id) || str(item?.id)
  if (!item || !listing || !id) return null
  const stash = (listing.stash && typeof listing.stash === 'object' ? listing.stash : {}) as Raw
  const price = (listing.price && typeof listing.price === 'object' ? listing.price : null) as Raw | null
  const amount = num(price?.amount)
  const currency = str(price?.currency)
  const indexed = Date.parse(str(listing.indexed))
  return {
    id,
    ...itemFields(item),
    tab: str(stash.name),
    x: num(stash.x) ?? 0,
    y: num(stash.y) ?? 0,
    ask: amount != null && amount > 0 && currency ? { amount, currency } : null,
    indexed: Number.isFinite(indexed) ? indexed : 0,
    readAt
  }
}

export function parseFetch (body: string, readAt: number): Poe2StashItem[] | null {
  let j: unknown
  try { j = JSON.parse(body) } catch { return null }
  const list = j && typeof j === 'object' ? (j as Raw).result : null
  if (!Array.isArray(list)) return null
  return list.map(e => parseListing(e, readAt)).filter((x): x is Poe2StashItem => x != null)
}

// Client.txt: a hideout or a town, between maps.
const BETWEEN_MAPS = /Generating level \d+ area "(Hideout[^"]*|[^"]*_town)"/i
export function entersHubArea (lines: string[]): boolean {
  return lines.some(l => BETWEEN_MAPS.test(l))
}

class Stop extends Error {
  constructor (readonly error: Poe2SyncError) { super(error.message) }
}

const SIGNED_OUT: Poe2SyncError = { kind: 'signed-out', message: 'Signed out of pathofexile.com. Sign in again in Settings › Game & league.' }
const SLOW: Poe2SyncError = { kind: 'rate-limited', message: 'The trade site asked to slow down. The rest is read on the next sync.' }
const OFF: Poe2SyncError = { kind: 'failed', message: 'PoE 2 stash sync is off.' }

const defaultDir = () => path.join(gameDataDir('woke-personal'), 'poe2-stash')
const queued = writeQueue()

const emptyCache = (league: string, account: string): Poe2StashCache => ({ version: 1, league, account, items: [], listedAt: null, listed: null, readAt: null })

export class Poe2StashSync {
  readonly search: RateLimiter
  readonly fetchLimit: RateLimiter
  private running: Promise<Poe2StashReply> | null = null
  private runningLeague: string | null = null
  private status: Poe2SyncStatus = { running: false, phase: null, progress: null, waiting: 0, unseen: 0, error: null }
  private statusLeague: string | null = null
  private lastTry = 0
  private lastAuto = 0
  private stopped = false

  constructor (private deps: SyncDeps) {
    this.search = deps.searchLimiter ?? new RateLimiter(SEARCH_LIMITS)
    this.fetchLimit = deps.fetchLimiter ?? new RateLimiter(FETCH_LIMITS)
  }

  stop () { this.stopped = true }

  // The switch turned off: a sync under way ends at its next call.
  cancel () { this.cancelled = true }
  private cancelled = false

  // The overlay's own trade calls tell the limiters what the site counts.
  onTrade (kind: TradeKind, status: number, headers: HttpReply['headers']) {
    const now = this.deps.now()
    if (kind === 'search') this.search.update(status, headers, now)
    else if (kind === 'fetch') this.fetchLimit.update(status, headers, now)
  }

  private file (league: string) {
    return path.join((this.deps.dir ?? defaultDir)(), `${leagueName(league)}.json`)
  }

  async cache (league: string, account: string | null): Promise<Poe2StashCache | null> {
    const c = await readJson<Poe2StashCache>(this.file(league))
    if (!c || c.version !== 1 || !Array.isArray(c.items)) return null
    // Another account's stash isn't yours.
    return account && c.account !== account ? null : c
  }

  private async reply (league: string, account: string | null): Promise<Poe2StashReply> {
    const c = await this.cache(league, account) ?? emptyCache(league, account ?? '')
    const status = this.statusLeague === league ? this.status : { running: false, phase: null, progress: null, waiting: 0, unseen: 0, error: null }
    const e = status.error
    const now = this.deps.now()
    const over = e?.kind === 'rate-limited' && e.retryAt != null && e.retryAt <= now
    const next = this.nextSync(c)
    return { ...c, ...status, error: over ? null : e, nextSyncAt: next > now ? next : null }
  }

  // Sync now's cooldown: MANUAL_GAP_MS after the last sync started or ended.
  private nextSync (c: Poe2StashCache | null) {
    return Math.max(this.lastTry, c?.readAt ?? 0) + MANUAL_GAP_MS
  }

  private set (league: string, patch: Partial<Poe2SyncStatus>, cache?: Poe2StashCache) {
    this.status = { ...(this.statusLeague === league ? this.status : { running: false, phase: null, progress: null, waiting: 0, unseen: 0, error: null }), ...patch }
    this.statusLeague = league
    if (cache) {
      const next = this.nextSync(cache)
      this.deps.onStatus?.({ ...cache, ...this.status, nextSyncAt: next > this.deps.now() ? next : null })
    }
  }

  // 'none' answers from the file; 'auto' syncs when the last quiet one is
  // AUTO_EVERY_MS old; 'manual' when the last sync of any kind started and
  // ended MANUAL_GAP_MS ago (the cooldown, enforced here, not only in the UI).
  // A sync can take many minutes: this answers when it ends.
  // 'none' answers at once, a sync under way included (its status says so).
  async read (league: string, account: string | null, mode: SyncMode): Promise<Poe2StashReply> {
    if (mode === 'none' || this.stopped || !account) return await this.reply(league, account)
    if (this.running) return this.runningLeague === league ? await this.running : await this.reply(league, account)
    const now = this.deps.now()
    if (mode === 'auto' && now - this.lastAuto < AUTO_EVERY_MS) return await this.reply(league, account)
    if (mode === 'manual' && now < this.nextSync(await this.cache(league, account))) return await this.reply(league, account)
    const e = this.statusLeague === league ? this.status.error : null
    if (mode === 'auto' && e?.retryAt != null && e.retryAt > now) return await this.reply(league, account)
    this.lastTry = now
    this.lastAuto = now
    this.cancelled = false
    this.runningLeague = league
    this.set(league, { running: true, phase: 'listing', progress: null, error: null })
    this.running = this.run(league, account).finally(() => { this.running = null; this.runningLeague = null })
    return await this.running
  }

  get busy () { return this.running != null }

  // Waits for the limiter and for the overlay's trade calls, then asks.
  private async call (limiter: RateLimiter, send: () => Promise<HttpReply>): Promise<HttpReply> {
    let busySince: number | null = null
    for (;;) {
      if (this.stopped || this.cancelled) throw new Stop(OFF)
      const now = this.deps.now()
      const limit = limiter.delay(now)
      if (limit > MAX_WAIT_MS) throw new Stop({ ...SLOW, retryAt: now + limit })
      const busy = this.deps.busyFor?.() ?? 0
      if (busy > 0) {
        busySince ??= now
        if (now - busySince > MAX_BUSY_MS) throw new Stop({ kind: 'busy', message: 'Price checks kept the trade site busy. The rest is read on the next sync.' })
      }
      const wait = Math.max(limit, busy)
      if (wait <= 0) break
      await this.deps.sleep(Math.min(wait, 5000))
    }
    limiter.record(this.deps.now())
    const r = await send()
    limiter.update(r.status, r.headers, this.deps.now())
    this.deps.report?.(limiter === this.search ? 'search' : 'fetch', r.status, r.headers)
    if (this.stopped) throw new Stop(OFF)
    if (r.status === 429) throw new Stop({ ...SLOW, retryAt: limiter.blockedUntil || undefined })
    if (r.status === 401 || (r.status >= 300 && r.status < 400)) throw new Stop(SIGNED_OUT)
    if (r.status !== 200) {
      this.deps.log?.(`warn [poe2-stash] HTTP ${r.status}`)
      throw new Stop({ kind: 'failed', message: `The trade site answered ${r.status}.` })
    }
    return r
  }

  private async run (league: string, account: string): Promise<Poe2StashReply> {
    const old = await this.cache(league, account)
    const known = new Map((old?.items ?? []).map(i => [i.id, i]))
    const cache: Poe2StashCache = old ? { ...old, items: [...old.items] } : emptyCache(league, account)
    // Ids the site lists now, and the search each came from (a fetch names it).
    const seen = new Map<string, string>()
    const fresh = new Map<string, Poe2StashItem>()
    let searches = 0
    let fetches = 0
    let unseen = 0
    let rootTotal = null as number | null
    let complete = true as boolean
    let saved = false
    const searchUrl = `${POE_SITE}/api/trade2/search/poe2/${encodeURIComponent(league)}`

    const save = async () => {
      if (saved || this.stopped) return
      saved = true
      // Dropped only when every item the site counts was seen.
      const whole = complete && rootTotal != null && seen.size >= rootTotal
      cache.items = mergeItems(cache.items, fresh, whole ? seen : null)
      if (whole) cache.listedAt = this.deps.now()
      if (rootTotal != null && complete) cache.listed = rootTotal
      cache.readAt = this.deps.now()
      await queued(async () => { await writeAtomic(this.file(league), JSON.stringify(cache)) })
    }
    const waiting = () => [...seen.keys()].filter(id => !known.has(id) && !fresh.has(id)).length

    // Reads ids not read before, 10 a call, while the sync has calls left.
    const readIds = async (ids: string[], query: string) => {
      for (let i = 0; i < ids.length; i += FETCH_IDS) {
        if (fetches >= MAX_FETCHES) return
        const group = ids.slice(i, i + FETCH_IDS)
        const url = `${POE_SITE}/api/trade2/fetch/${group.join(',')}?query=${encodeURIComponent(query)}&realm=poe2`
        const r = await this.call(this.fetchLimit, async () => await this.deps.get(url))
        fetches++
        const items = parseFetch(r.body, this.deps.now())
        if (!items) throw new Stop({ kind: 'failed', message: "The trade site's reply wasn't items." })
        for (const it of items) fresh.set(it.id, it)
        this.set(league, { phase: 'reading', progress: { done: fresh.size, total: fresh.size + waiting() } }, cache)
      }
    }

    const visit = async (b: Bucket): Promise<void> => {
      if (searches >= MAX_SEARCHES) { complete = false; return }
      const r = await this.call(this.search, async () => await this.deps.post(searchUrl, searchBody(account, b)))
      searches++
      const s = parseSearch(r.body)
      if (!s) throw new Stop({ kind: 'failed', message: "The trade site's reply wasn't a search." })
      if (rootTotal == null) rootTotal = s.total
      this.set(league, { phase: 'listing', progress: { done: searches, total: Math.max(searches, 1 + CATEGORIES.length) } }, cache)
      if (s.total > s.result.length) {
        const parts = splitBucket(b)
        if (parts.length) {
          for (const p of parts) await visit(p)
          return
        }
        unseen += s.total - s.result.length
        this.deps.log?.(`info [poe2-stash] ${describeBucket(b)}: ${s.total} items, ${s.result.length} seen`)
      }
      for (const id of s.result) if (!seen.has(id)) seen.set(id, s.id)
      // Read this bucket's new items now, while its search is fresh.
      await readIds(s.result.filter(id => !known.has(id) && !fresh.has(id)), s.id)
    }

    this.set(league, { running: true, phase: 'listing', progress: null, waiting: 0, unseen: 0, error: null }, cache)
    let error: Poe2SyncError | null = null
    try {
      await visit({})
      // Calls left: read again what was read longest ago, a day or more back.
      const now = this.deps.now()
      const stale = [...seen.keys()].map(id => known.get(id)).filter((i): i is Poe2StashItem => !!i && now - i.readAt > REFRESH_MS && !fresh.has(i.id))
        .sort((a, b) => a.readAt - b.readAt)
      const byQuery = new Map<string, string[]>()
      for (const i of stale) {
        const q = seen.get(i.id)!
        byQuery.set(q, [...byQuery.get(q) ?? [], i.id])
      }
      for (const [q, ids] of byQuery) await readIds(ids, q)
    } catch (e) {
      complete = false
      error = e instanceof Stop ? e.error : { kind: 'failed', message: e instanceof Error ? e.message : String(e) }
      if (error.kind === 'signed-out') this.deps.signedOut?.()
    }
    try {
      await save()
    } catch (e) {
      this.deps.log?.(`warn [poe2-stash] couldn't save: ${String(e)}`)
      error ??= { kind: 'failed', message: "Couldn't save the stash file. Try again in a moment." }
    }
    // Items the site counts that no bucket showed (too many alike, no category).
    if (complete && rootTotal != null) unseen = Math.max(unseen, rootTotal - seen.size)
    this.set(league, { running: false, phase: null, progress: null, waiting: waiting(), unseen, error }, cache)
    return { ...cache, ...this.status, nextSyncAt: this.nextSync(cache) > this.deps.now() ? this.nextSync(cache) : null }
  }
}

// Old items, then fresh ones in their place; with a complete listing, items
// the site no longer lists are dropped.
export function mergeItems (old: Poe2StashItem[], fresh: Map<string, Poe2StashItem>, listed: Map<string, unknown> | null): Poe2StashItem[] {
  const out = new Map(old.map(i => [i.id, i]))
  for (const [id, i] of fresh) out.set(id, i)
  return [...out.values()].filter(i => !listed || listed.has(i.id))
}
