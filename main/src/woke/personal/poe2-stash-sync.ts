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
import { gameDataDir, leagueName, readJson, readJsonStrict, writeAtomic, writeQueue } from '../data-files'
import { RateLimiter } from './rate-limit'
import { addPoint, cleanPoint, readHistory } from './poe2-stash-history'
import type { Poe2History } from './poe2-stash-history'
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
  // The trade site's top category it was listed under (CATEGORIES); missing
  // on items read before exclusions came in.
  category?: string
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
  // The start of the last sync that searched for changed items (or read
  // everything new): the next one asks for what changed since then.
  changedFrom?: number | null
  // The categories left out when a sync last read everything it listed; null:
  // none has yet, so what the next one reads may have been there all along.
  // Files from before this lack it.
  readOnce?: string[] | null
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
  // A sync paused for its share of the allowance: when it carries on by
  // itself. Missing or null: not paused.
  resumeAt?: number | null
  // The last (or current) sync's calls by top category ('all': the first
  // search over everything).
  requests: Record<string, { searches: number, fetches: number }>
}

export interface Poe2StashReply extends Poe2StashCache, Poe2SyncStatus {
  // When Sync now is allowed again; null: now.
  nextSyncAt: number | null
  // Categories left out (never searched or read, not in items or totals).
  excluded: string[]
}


// While a sync runs: no items (they change only at its end).
export interface Poe2StashProgress extends Poe2SyncStatus {
  league: string
  statusOnly: true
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
  // The whole reply when a sync ends; its status only while it runs.
  onStatus?: (r: Poe2StashReply | Poe2StashProgress) => void
  dir?: () => string
  log?: (line: string) => void
  signedOut?: () => void
  searchLimiter?: RateLimiter
  fetchLimiter?: RateLimiter
  // Top categories (CATEGORIES) the player left out.
  exclude?: () => string[]
  // Each of the sync's own replies, for the shared allowance (trade-allowance.ts).
  report?: (kind: TradeKind, status: number, headers: HttpReply['headers'], category?: string) => void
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
// Stop rather than wait longer than this for the limit (pick A, 2026-12-23):
// the site's 5-minute window, so a sync that used its third of it carries on.
export const MAX_WAIT_MS = 5 * 60 * 1000
// Price checks made during a pause use the same window and push its end out:
// the sync stops once a pause has gone on this long.
export const MAX_PAUSE_MS = 15 * 60 * 1000
// A wait worth telling (resumeAt): the usual gap between calls is shorter.
export const TELL_WAIT_MS = 15 * 1000
// Stop when price checks keep the site busy this long in a row.
export const MAX_BUSY_MS = 3 * 60 * 1000
// A search's page of ids.
export const PAGE = 100
const FETCH_IDS = 10
// Items read longer ago than this are read again when the sync has calls left
// (a price note or tab changed without a new id).
export const REFRESH_MS = 24 * 60 * 60 * 1000
// Items with a price note (Net worth's Listed) are read again every sync, so a
// reprice or a note taken off shows on the next one: one fetch per 10 of them,
// under the same fetch limiter and MAX_FETCHES. A note put on an item read
// before waits for REFRESH_MS (nothing tells it apart without a fetch).
export const isListedItem = (i: Pick<Poe2StashItem, 'ask'>): boolean => i.ask != null
// Currency and other stacks: spent or added to without a new id.
export const isStackItem = (i: Pick<Poe2StashItem, 'stack' | 'category'>): boolean => i.stack > 1 || i.category === 'currency'
// Fetches a sync for reading stacks again in turn, besides the changed ones.
export const STACK_FETCHES = 10
// Searches for changed items allowed past MAX_SEARCHES (one per category held).
const CHANGED_SEARCHES = 10
// The first items, in order, that fit in `max` fetches when read 10 at a
// time per search they came from.
export function capFetches<T> (items: T[], query: (i: T) => string, max: number): T[] {
  const per = new Map<string, number>()
  let fetches = 0
  const out: T[] = []
  for (const i of items) {
    const q = query(i)
    const n = per.get(q) ?? 0
    if (n % FETCH_IDS === 0) {
      if (fetches >= max) continue
      fetches++
    }
    per.set(q, n + 1)
    out.push(i)
  }
  return out
}
// The trade site's "indexed within" choices, and the search for what changed
// since the last sync: the shortest that covers the gap, plus the site's lag.
export const INDEXED_WINDOWS: Array<[string, number]> = [['1hour', 1], ['3hours', 3], ['12hours', 12], ['1day', 24], ['3days', 72], ['1week', 168], ['2weeks', 336], ['1month', 720], ['2months', 1440]]
const INDEX_LAG_MS = 20 * 60 * 1000
export function changedWindow (sinceMs: number): string | null {
  const h = (sinceMs + INDEX_LAG_MS) / 3_600_000
  return INDEXED_WINDOWS.find(([, hours]) => hours >= h)?.[0] ?? null
}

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
// The order they are listed in: currency first, so a search cap reached on
// an over-full gear bucket never leaves the stacks that change most unlisted.
export const LIST_ORDER = ['currency', ...CATEGORIES.filter(c => c !== 'currency')]
// What each top category is called (the exclusion picker).
export const CATEGORY_LABELS: Record<string, string> = {
  weapon: 'Weapons',
  armour: 'Armour',
  accessory: 'Jewellery',
  gem: 'Gems',
  jewel: 'Jewels',
  flask: 'Flasks and charms',
  map: 'Waystones and fragments',
  card: 'Cards',
  'sanctum.relic': 'Relics',
  currency: 'Currency'
}
// Not a category: weapons, armour, jewellery and jewels count their uniques
// only. Their rare, magic and normal items are most of a big stash's reads
// and seldom worth much; it is the default (app-prefs.ts).
export const NON_UNIQUE = 'nonunique'
export const GEAR = ['weapon', 'armour', 'accessory', 'jewel']
CATEGORY_LABELS[NON_UNIQUE] = 'Rare and magic gear'
// The exclusion picker's keys, in order.
export const EXCLUSIONS = [NON_UNIQUE, ...CATEGORIES]
export const cleanExclusions = (v: unknown): string[] => Array.isArray(v) ? [...new Set(v.filter((x): x is string => typeof x === 'string' && EXCLUSIONS.includes(x)))] : []
// Unique and foil unique.
const UNIQUE_FRAMES = [3, 9]
// An item the left-out list keeps out of the sync and the totals.
export function leftOut (i: { category?: string, frameType?: number }, excluded: string[]): boolean {
  if (!i.category) return false
  if (excluded.includes(i.category)) return true
  return excluded.includes(NON_UNIQUE) && GEAR.includes(i.category) && !UNIQUE_FRAMES.includes(i.frameType ?? -1)
}
// Currency has none: its plain orbs aren't in any sub-category, so splitting
// by them would lose those.
export const SUB_CATEGORIES: Record<string, string[]> = {
  weapon: ['weapon.onemelee', 'weapon.unarmed', 'weapon.twomelee', 'weapon.ranged', 'weapon.caster', 'weapon.talisman'],
  armour: ['armour.helmet', 'armour.chest', 'armour.gloves', 'armour.boots', 'armour.quiver', 'armour.shield', 'armour.focus', 'armour.buckler'],
  accessory: ['accessory.amulet', 'accessory.belt', 'accessory.ring'],
  gem: ['gem.activegem', 'gem.supportgem', 'gem.metagem'],
  flask: ['flask.life', 'flask.mana', 'flask.charm'],
  map: ['map.waystone', 'map.fragment', 'map.logbook', 'map.breachstone', 'map.barya', 'map.bosskey', 'map.ultimatum', 'map.tablet']
}
const RARITIES = ['normal', 'magic', 'rare', 'unique']
// Price bands, in exalted orb equivalent (the site's default unit).
export const PRICE_CUTS = [0, 1, 3, 10, 30, 100, 300, 1000, 5000]
// When kinds and prices are used up (an unpriced bucket, or many at one
// price): currency splits by stack size, everything else by item level, each
// band halved again while it holds more than 100. Whole numbers, both ends
// included, so bands never overlap.
export const STACK_CUTS = [1, 2, 5, 10, 20, 50, 100, 1000]
export const ILVL_CUTS = [1, 65, 75, 80, 81, 82, 84]
const ILVL_TOP = 100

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
  stack?: { min: number, max?: number }
  ilvl?: { min: number, max?: number }
  // Only what the site indexed within this (INDEXED_WINDOWS): what changed.
  indexed?: string
}

export function searchBody (account: string, b: Bucket): string {
  const trade: Record<string, unknown> = { account: { input: account } }
  // Left out: buyout or fixed price only.
  if (b.sale !== 'buyout') trade.sale_type = { option: b.sale ?? 'any' }
  if (b.indexed) trade.indexed = { option: b.indexed }
  if (b.price) trade.price = b.price.max == null ? { min: b.price.min } : { min: b.price.min, max: b.price.max }
  const type: Record<string, unknown> = {}
  if (b.category) type.category = { option: b.category }
  if (b.rarity) type.rarity = { option: b.rarity }
  if (b.ilvl) type.ilvl = range(b.ilvl)
  const filters: Record<string, unknown> = { trade_filters: { filters: trade } }
  if (Object.keys(type).length) filters.type_filters = { filters: type }
  if (b.stack) filters.misc_filters = { filters: { stack_size: range(b.stack) } }
  return JSON.stringify({ query: { status: { option: 'any' }, filters }, sort: { price: 'asc' } })
}

const round = (n: number) => Math.round(n * 100) / 100
const range = (r: { min: number, max?: number }) => r.max == null ? { min: r.min } : { min: r.min, max: r.max }

const bands = (cuts: number[], top?: number) => cuts.map((min, i) => i + 1 < cuts.length ? { min, max: cuts[i + 1] - 1 } : top == null ? { min } : { min, max: top })
// A whole-number band in two; none: one value already.
function halve (r: { min: number, max?: number }): Array<{ min: number, max?: number }> {
  if (r.max == null) return [{ min: r.min, max: r.min * 4 - 1 }, { min: r.min * 4 }]
  if (r.max <= r.min) return []
  const mid = Math.floor((r.min + r.max) / 2)
  return [{ min: r.min, max: mid }, { min: mid + 1, max: r.max }]
}
const isCurrency = (b: Bucket) => b.category === 'currency' || !!b.category?.startsWith('currency.')

// The last resort for a bucket of more than PAGE: stack size (currency) or
// item level (the rest). Items without one (a stack size on gear) fall out
// of every band: the listing then counts them as unseen, never as gone.
function lastSplit (b: Bucket): Bucket[] {
  if (isCurrency(b)) {
    if (!b.stack) return bands(STACK_CUTS).map(stack => ({ ...b, stack }))
    return halve(b.stack).map(stack => ({ ...b, stack }))
  }
  if (!b.ilvl) return bands(ILVL_CUTS, ILVL_TOP).map(ilvl => ({ ...b, ilvl }))
  return halve(b.ilvl).map(ilvl => ({ ...b, ilvl }))
}

// The buckets a bucket of more than PAGE items splits into; none: it can't
// split further (its first PAGE ids are all it shows). Kinds first (category,
// sale type, sub-category, rarity), then price bands for buyouts: the site's
// price filter includes both ends, so a round price sits in two bands, and
// visit() stops a band that didn't shrink.
export function splitBucket (b: Bucket): Bucket[] {
  if (!b.category) return LIST_ORDER.map(category => ({ category }))
  if (!b.sale) return (['buyout', 'priced_with_info', 'unpriced'] as const).map(sale => ({ ...b, sale }))
  if (!b.sub && SUB_CATEGORIES[b.category]) return SUB_CATEGORIES[b.category].map(category => ({ ...b, category, sub: true }))
  if (!b.rarity && !isCurrency(b)) return RARITIES.map(rarity => ({ ...b, rarity }))
  if (b.sale !== 'buyout' || b.stack || b.ilvl) return lastSplit(b)
  if (!b.price) return PRICE_CUTS.map((min, i) => ({ ...b, price: i + 1 < PRICE_CUTS.length ? { min, max: PRICE_CUTS[i + 1] } : { min } }))
  const { min, max } = b.price
  const mid = round(max == null ? Math.max(1, min) * 4 : min > 0 ? Math.sqrt(min * max) : max / 2)
  // Narrow enough: many items at one price.
  if (max != null && (max - min < 0.02 || mid <= min || mid >= max)) return lastSplit(b)
  return [{ ...b, price: { min, max: mid } }, { ...b, price: max == null ? { min: mid } : { min: mid, max } }]
}

// A top category's first search: gear asks for uniques only while rare and
// magic gear are left out (rarity set, so splitBucket never splits by it).
export const startBucket = (category: string, excluded: string[]): Bucket =>
  excluded.includes(NON_UNIQUE) && GEAR.includes(category) ? { category, rarity: 'unique' } : { category }

// The top category a bucket is under; undefined: everything.
export function topCategory (b: Bucket): string | undefined {
  if (!b.category) return undefined
  return CATEGORIES.find(c => b.category === c || b.category!.startsWith(`${c}.`)) ?? b.category
}

export function describeBucket (b: Bucket): string {
  const parts = [b.category ?? 'all', b.sale ?? '', b.price ? `${b.price.min}-${b.price.max ?? ''}ex` : '', b.rarity ?? '',
    b.stack ? `stack ${b.stack.min}-${b.stack.max ?? ''}` : '', b.ilvl ? `ilvl ${b.ilvl.min}-${b.ilvl.max ?? ''}` : '']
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
// The sync's own pacing (a share of the site's limit), with no "slow down" from the site.
const PACED: Poe2SyncError = { kind: 'busy', message: 'Paused to leave room for price checks. The rest is read on the next sync.' }
const OFF: Poe2SyncError = { kind: 'failed', message: 'PoE 2 stash sync is off.' }
const PAUSED: Poe2SyncError = { kind: 'busy', message: 'Stash sync is paused, so price checks get the trade allowance. The rest is read on the next sync.' }

const defaultDir = () => path.join(gameDataDir('woke-personal'), 'poe2-stash')
const queued = writeQueue()

const emptyCache = (league: string, account: string): Poe2StashCache => ({ version: 1, league, account, items: [], listedAt: null, listed: null, readAt: null })

export class Poe2StashSync {
  readonly search: RateLimiter
  readonly fetchLimit: RateLimiter
  private running: Promise<Poe2StashReply> | null = null
  private runningLeague: string | null = null
  private status: Poe2SyncStatus = { running: false, phase: null, progress: null, waiting: 0, unseen: 0, error: null, requests: {} }
  private statusLeague: string | null = null
  private lastAuto = 0
  private stopped = false
  // Set while begin() checks the files: a second Sync now in that moment is turned down.
  private starting = false

  constructor (private deps: SyncDeps) {
    this.search = deps.searchLimiter ?? new RateLimiter(SEARCH_LIMITS)
    this.fetchLimit = deps.fetchLimiter ?? new RateLimiter(FETCH_LIMITS)
  }

  stop () { this.stopped = true }

  // The switch turned off: a sync under way ends at its next call. Back on
  // before that: it carries on.
  cancel () { this.cancelled = true }
  resume () { this.cancelled = false }
  private cancelled = false

  // Signed out in the app: a sync under way (it can be minutes into a pause)
  // ends at its next call, rather than go on without your login.
  signedOut () { this.loggedOut = true }
  private loggedOut = false

  // Paused for a while (the trade allowance card's Pause sync): no sync
  // starts before then, and one under way stops at its next call.
  private pauseEnd = 0
  pause (until: number) {
    // call() checks pausedUntil itself, so the off switch's cancel is left alone.
    this.pauseEnd = until
  }
  get pausedUntil (): number | null { return this.pauseEnd > this.deps.now() ? this.pauseEnd : null }

  // The overlay's own trade calls tell the limiters what the site counts.
  onTrade (kind: TradeKind, status: number, headers: HttpReply['headers']) {
    const now = this.deps.now()
    if (kind === 'search') this.search.update(status, headers, now)
    else if (kind === 'fetch') this.fetchLimit.update(status, headers, now)
  }

  private dir () { return (this.deps.dir ?? defaultDir)() }
  private file (league: string) {
    return path.join(this.dir(), `${leagueName(league)}.json`)
  }

  // Every league and account's last sync and the site's last "slow down", in
  // one file: the site counts per account and address, not per league, and a
  // restart keeps both.
  private gateFile () { return path.join(this.dir(), '_last-sync.json') }
  private gate: { at: number, retryAt: number } | null = null
  // The last sync's time before the one under way (put back when it can't start).
  private gateBefore = 0
  private async readGate (): Promise<{ at: number, retryAt: number }> {
    if (!this.gate) {
      const g = await readJson<{ at?: unknown, retryAt?: unknown }>(this.gateFile())
      this.gate = { at: typeof g?.at === 'number' ? g.at : 0, retryAt: typeof g?.retryAt === 'number' ? g.retryAt : 0 }
    }
    return this.gate
  }
  private async writeGate (patch: Partial<{ at: number, retryAt: number }>) {
    this.gate = { ...await this.readGate(), ...patch }
    const g = this.gate
    await queued(async () => { await writeAtomic(this.gateFile(), JSON.stringify(g)) }).catch(() => {})
  }

  // Net worth's history: one point per sync, priced by the overlay
  // (poe2-stash-history.ts). With `point`, it is added first.
  async history (league: string, point?: unknown): Promise<Poe2History> {
    const file = path.join(this.dir(), `${leagueName(league)}.history.json`)
    return await queued(async () => {
      // Strict: a file locked for a moment must not read as empty and be saved over.
      const h = readHistory(await readJsonStrict<unknown>(file, null), league)
      const p = point === undefined ? null : cleanPoint(point)
      if (!p) return h
      const next = addPoint(h, p)
      await writeAtomic(file, JSON.stringify(next))
      return next
    })
  }

  async cache (league: string, account: string | null): Promise<Poe2StashCache | null> {
    const c = await readJson<Poe2StashCache>(this.file(league))
    if (!c || c.version !== 1 || !Array.isArray(c.items)) return null
    // Another account's stash isn't yours.
    return account && c.account !== account ? null : c
  }

  private async reply (league: string, account: string | null): Promise<Poe2StashReply> {
    // The status first: a sync ending during the file read then shows as
    // still running, never as old items marked done.
    const status = this.statusLeague === league ? this.status : { running: false, phase: null, progress: null, waiting: 0, unseen: 0, error: null, requests: {} }
    const c = await this.cache(league, account) ?? emptyCache(league, account ?? '')
    const e = status.error
    const now = this.deps.now()
    const over = e?.kind === 'rate-limited' && e.retryAt != null && e.retryAt <= now
    return this.shown({ ...c, ...status, error: over ? null : e, nextSyncAt: this.nextSyncAt(c, await this.readGate(), now) })
  }

  // Items of left-out categories never reach the overlay.
  private shown (r: Omit<Poe2StashReply, 'excluded'>): Poe2StashReply {
    const excluded = cleanExclusions(this.deps.exclude?.())
    if (!excluded.length) return { ...r, excluded }
    return { ...r, items: r.items.filter(i => !leftOut(i, excluded)), excluded }
  }

  // Sync now's cooldown: MANUAL_GAP_MS after the last sync of any league
  // started or ended, and not before the site's "slow down" ends.
  private nextSync (c: Poe2StashCache | null, g: { at: number, retryAt: number }, now: number) {
    // A time still to come was saved while the PC's clock was ahead: no sync is due to it.
    // One under way counts to now: with its pauses it can outlast the gap from its start.
    const last = this.status.running ? now : Math.max(0, ...[g.at, c?.readAt ?? 0].filter(t => t <= now))
    return Math.max(last + MANUAL_GAP_MS, g.retryAt)
  }
  private nextSyncAt (c: Poe2StashCache | null, g: { at: number, retryAt: number }, now: number) {
    const next = this.nextSync(c, g, now)
    return next > now ? next : null
  }

  private set (league: string, patch: Partial<Poe2SyncStatus>) {
    this.status = { ...(this.statusLeague === league ? this.status : { running: false, phase: null, progress: null, waiting: 0, unseen: 0, error: null, requests: {} }), ...patch }
    this.statusLeague = league
  }

  // Progress while a sync runs: the status only (the items change at its end).
  private progress (league: string, patch: Partial<Poe2SyncStatus>) {
    this.set(league, patch)
    this.deps.onStatus?.({ league, statusOnly: true, ...this.status, nextSyncAt: this.gate ? this.nextSyncAt(null, this.gate, this.deps.now()) : null })
  }

  // Starts a sync when it's due, and says so at once (before it calls the
  // site); null: not due. 'auto' when the last quiet one is AUTO_EVERY_MS
  // old; 'manual' after the cooldown (enforced here, not only in the UI).
  // The run comes wrapped: an async function's answer can't be a promise itself.
  async begin (league: string, account: string | null, mode: 'manual' | 'auto'): Promise<{ done: Promise<Poe2StashReply> } | null> {
    if (this.stopped || !account || this.running || this.starting) return null
    if (this.pausedUntil != null) return null
    if (mode === 'auto' && this.deps.now() - this.lastAuto < AUTO_EVERY_MS) return null
    this.starting = true
    try {
      const [c, g] = await Promise.all([this.cache(league, account), this.readGate()])
      const now = this.deps.now()
      if (this.stopped || this.running) return null
      if (now < g.retryAt) return null
      if (mode === 'manual' && now < this.nextSync(c, g, now)) return null
      // After a restart: the hour runs from the last sync the file knows
      // (nextSync: a time still to come doesn't count).
      if (mode === 'auto' && !this.lastAuto && g.at <= now && now - g.at < AUTO_EVERY_MS) return null
      this.lastAuto = now
      this.cancelled = false
      this.loggedOut = false
      this.runningLeague = league
      this.gateBefore = g.at
      this.gate = { ...g, at: now }
      this.set(league, { running: true, phase: 'listing', progress: null, waiting: 0, unseen: 0, error: null, requests: {} })
      this.running = this.run(league, account).finally(() => { this.running = null; this.runningLeague = null })
      this.writeGate({ at: now }).catch(() => {})
      this.progress(league, {})
      return { done: this.running }
    } finally {
      this.starting = false
    }
  }

  // 'none' answers from the file at once, a sync under way included (its
  // status says so); 'manual'/'auto' start one when due and answer when it ends.
  async read (league: string, account: string | null, mode: SyncMode): Promise<Poe2StashReply> {
    if (mode !== 'none') {
      const p = this.running && this.runningLeague === league ? this.running : (await this.begin(league, account, mode))?.done
      if (p) return await p
    }
    return await this.reply(league, account)
  }

  get busy () { return this.running != null || this.starting }

  // Writes what the sync under way has read so far: a pause takes minutes, and
  // quitting during one would lose it all.
  private keepRead: (() => void) | null = null

  // Waits for the limiter and for the overlay's trade calls, then asks.
  private async call (limiter: RateLimiter, send: () => Promise<HttpReply>, category?: string): Promise<HttpReply> {
    let busySince: number | null = null
    let pausedSince: number | null = null
    const tellResume = (at: number | null) => {
      const league = this.runningLeague
      if (league == null || at === (this.status.resumeAt ?? null)) return
      this.progress(league, { resumeAt: at })
      if (at != null) this.keepRead?.()
    }
    for (;;) {
      if (this.pausedUntil != null) throw new Stop(PAUSED)
      if (this.stopped || this.cancelled) throw new Stop(OFF)
      if (this.loggedOut) throw new Stop(SIGNED_OUT)
      const now = this.deps.now()
      const limit = limiter.delay(now)
      if (limit > 0) pausedSince ??= now
      if (limit > MAX_WAIT_MS || (limit > 0 && now + limit - pausedSince! > MAX_PAUSE_MS)) throw new Stop(limiter.blockedUntil > now ? { ...SLOW, retryAt: now + limit } : PACED)
      const busy = this.deps.busyFor?.() ?? 0
      if (busy <= 0 || limit > 0) busySince = null
      else {
        busySince ??= now
        if (now - busySince > MAX_BUSY_MS) throw new Stop({ kind: 'busy', message: 'Price checks kept the trade site busy. The rest is read on the next sync.' })
      }
      const wait = Math.max(limit, busy)
      if (wait <= 0) break
      if (limit <= 0) tellResume(null)
      else if (limit >= TELL_WAIT_MS) tellResume(now + limit)
      await this.deps.sleep(Math.min(wait, 5000))
    }
    tellResume(null)
    limiter.record(this.deps.now())
    const r = await send()
    limiter.update(r.status, r.headers, this.deps.now())
    this.deps.report?.(limiter === this.search ? 'search' : 'fetch', r.status, r.headers, category)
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
    // A file that can't be read now (locked, half written) stops the sync
    // rather than start from nothing and write that over it.
    let old: Poe2StashCache | null
    try {
      const raw = await readJsonStrict<Poe2StashCache | null>(this.file(league), null)
      old = raw && raw.version === 1 && Array.isArray(raw.items) && raw.account === account ? raw : null
    } catch (e) {
      this.deps.log?.(`warn [poe2-stash] couldn't read the stash file: ${String(e)}`)
      const error: Poe2SyncError = { kind: 'failed', message: "Couldn't read the stash file. Try again in a moment." }
      this.set(league, { running: false, phase: null, progress: null, error })
      // Nothing was asked of the site: no cooldown from this one.
      await this.writeGate({ at: this.gateBefore })
      const c = await this.cache(league, account) ?? emptyCache(league, account)
      const done = this.shown({ ...c, ...this.status, nextSyncAt: this.nextSyncAt(c, await this.readGate(), this.deps.now()) })
      this.deps.onStatus?.(done)
      return done
    }
    const known = new Map((old?.items ?? []).map(i => [i.id, i]))
    const cache: Poe2StashCache = old ? { ...old, items: [...old.items] } : emptyCache(league, account)
    // Ids the site lists now, and the search each came from (a fetch names it).
    const seen = new Map<string, string>()
    // The top category each listed id came under (undefined: only the first search).
    const catOf = new Map<string, string | undefined>()
    const fresh = new Map<string, Poe2StashItem>()
    let searches = 0
    let fetches = 0
    let unseen = 0
    let rootTotal = null as number | null
    let complete = true as boolean
    // Per top category: the site's count, whether its listing ran to the end,
    // and whether any bucket under it showed less than it held. A category
    // listed whole drops its items the site no longer lists, even while
    // another category can't be (one over-full bucket used to keep every
    // spent or moved stack for good).
    const catTotal = new Map<string, number>()
    const catDone = new Set<string>()
    const catShort = new Set<string>()
    let saved = false
    const startedAt = this.deps.now()
    let changedDone = false
    // The listing ran to its end. A stop after it (reading priced items and
    // stacks again) leaves nothing new unread.
    let listingDone = false
    const searchUrl = `${POE_SITE}/api/trade2/search/poe2/${encodeURIComponent(league)}`
    const excluded = cleanExclusions(this.deps.exclude?.())
    const requests: Record<string, { searches: number, fetches: number }> = {}
    const count = (cat: string | undefined, kind: 'searches' | 'fetches') => {
      const key = cat ?? 'other'
      requests[key] ??= { searches: 0, fetches: 0 }
      requests[key][kind]++
    }

    const save = async () => {
      if (saved || this.stopped) return
      saved = true
      // Dropped only when every item the site counts was seen.
      const whole = complete && rootTotal != null && seen.size >= rootTotal
      // Items read before categories were kept get theirs from this listing.
      cache.items = cache.items.map(i => !i.category && catOf.get(i.id) ? { ...i, category: catOf.get(i.id) } : i)
      // Left-out categories weren't listed: their items stay in the file, so
      // counting them again needs no new reads.
      const keep = whole ? new Map<string, unknown>(seen) : null
      if (keep) for (const i of cache.items) if (leftOut(i, excluded)) keep.set(i.id, true)
      cache.items = mergeItems(cache.items, fresh, keep)
      const listedWhole = wholeCategories()
      // Left-out kinds (rare gear under a uniques-only search) weren't asked for: kept.
      if (listedWhole.size) cache.items = cache.items.filter(i => seen.has(i.id) || !i.category || !listedWhole.has(i.category) || leftOut(i, excluded))
      if (whole) cache.listedAt = this.deps.now()
      if (rootTotal != null && complete) cache.listed = rootTotal
      cache.readAt = this.deps.now()
      if (changedDone) cache.changedFrom = startedAt
      cache.readOnce = listingDone && waiting() === 0 ? excluded : cache.readOnce ?? null
      await queued(async () => { await writeAtomic(this.file(league), JSON.stringify(cache)) })
    }
    let kept = 0
    this.keepRead = () => {
      if (saved || this.stopped || fresh.size === kept) return
      kept = fresh.size
      // Read, not done: the last sync's time and what it covered stay.
      const part: Poe2StashCache = { ...cache, items: mergeItems(cache.items, fresh, null), ...(old ? {} : { readOnce: null }) }
      queued(async () => { await writeAtomic(this.file(league), JSON.stringify(part)) }).catch((e) => { this.deps.log?.(`warn [poe2-stash] couldn't save: ${String(e)}`) })
    }
    const wholeCategories = () => {
      const out = new Set<string>()
      for (const [cat, total] of catTotal) {
        if (!catDone.has(cat) || catShort.has(cat)) continue
        let n = 0
        for (const c of catOf.values()) if (c === cat) n++
        if (n >= total) out.add(cat)
      }
      return out
    }
    const waiting = () => [...seen.keys()].filter(id => !known.has(id) && !fresh.has(id)).length

    // Reads ids not read before, 10 a call, while the sync has calls left.
    const readIds = async (ids: string[], query: string, cat: string | undefined) => {
      for (let i = 0; i < ids.length; i += FETCH_IDS) {
        if (fetches >= MAX_FETCHES) return
        const group = ids.slice(i, i + FETCH_IDS)
        const url = `${POE_SITE}/api/trade2/fetch/${group.join(',')}?query=${encodeURIComponent(query)}&realm=poe2`
        const r = await this.call(this.fetchLimit, async () => await this.deps.get(url), cat)
        fetches++
        count(cat, 'fetches')
        const items = parseFetch(r.body, this.deps.now())
        if (!items) throw new Stop({ kind: 'failed', message: "The trade site's reply wasn't items." })
        for (const it of items) fresh.set(it.id, cat ? { ...it, category: cat } : it)
        this.progress(league, { phase: 'reading', progress: { done: fresh.size, total: fresh.size + waiting() }, requests })
      }
    }

    const visit = async (b: Bucket, parentTotal: number | null = null, flat = 0): Promise<number> => {
      const cat = topCategory(b)
      if (searches >= MAX_SEARCHES) { complete = false; if (cat) catShort.add(cat); return 0 }
      const r = await this.call(this.search, async () => await this.deps.post(searchUrl, searchBody(account, b)), cat)
      searches++
      count(cat ?? 'all', 'searches')
      const s = parseSearch(r.body)
      if (!s) throw new Stop({ kind: 'failed', message: "The trade site's reply wasn't a search." })
      if (!b.category) rootTotal = s.total
      // A top category's own first search: its count, and its listing done
      // once every bucket under it was asked.
      const top = cat != null && b.category === cat && !b.sale && !b.sub
      if (top) catTotal.set(cat, s.total)
      const done = () => { if (top) catDone.add(cat); return s.total }
      this.progress(league, { phase: 'listing', progress: { done: searches, total: Math.max(searches, 1 + CATEGORIES.length) }, requests })
      // The first search is always split by category, small stashes too, so
      // every item is read under its category (left-out categories, request
      // counts by item type).
      if (s.total > s.result.length || (!b.category && s.total > 0)) {
        // Price bands that kept every item three halvings running: they sit
        // at one price (a round ask in two bands). The narrow check in
        // splitBucket ends it too; this only saves searches.
        const same = b.price != null && !b.stack && !b.ilvl && parentTotal != null && s.total >= parentTotal
        const flatNow = same ? flat + 1 : 0
        // Price bands that stopped shrinking go on by stack size or item level.
        const parts = (flatNow >= 3 ? lastSplit(b) : splitBucket(b)).filter(p => !p.category || !excluded.includes(p.category))
        if (parts.length) {
          for (const p of parts) await visit(p, s.total, flatNow)
          // A small stash's first search lists every id: any no category
          // showed (a kind not in CATEGORIES) is read from it.
          if (!b.category && s.total <= s.result.length && !excluded.length) {
            const left = s.result.filter(id => !seen.has(id))
            for (const id of left) { seen.set(id, s.id); catOf.set(id, undefined) }
            await readIds(left.filter(id => !known.has(id) && !fresh.has(id)), s.id, undefined)
          }
          return done()
        }
        unseen += s.total - s.result.length
        if (cat) catShort.add(cat)
        this.deps.log?.(`info [poe2-stash] ${describeBucket(b)}: ${s.total} items, ${s.result.length} seen`)
      }
      for (const id of s.result) if (!seen.has(id)) { seen.set(id, s.id); catOf.set(id, cat) }
      // Read this bucket's new items now, while its search is fresh.
      await readIds(s.result.filter(id => !known.has(id) && !fresh.has(id)), s.id, cat)
      return done()
    }

    let error: Poe2SyncError | null = null
    try {
      if (!excluded.length) await visit({})
      else {
        // Left-out categories are never asked for: the rest one by one, and
        // their own totals (exact, apart) stand for the whole.
        let total = 0
        for (const category of LIST_ORDER) if (!excluded.includes(category)) total += await visit(startBucket(category, excluded))
        rootTotal = complete ? total : null
      }
      listingDone = true
      // Items read before that changed since the last sync (a stack spent or
      // added to keeps its id): a search for what the site indexed again
      // since then, in each category you have items in, read first.
      // Measured from the last sync that got this far (a sync stopped before
      // it leaves the window where it was), from its start.
      const since = old?.changedFrom ?? old?.readAt ?? null
      const window = since != null ? changedWindow(this.deps.now() - since) : null
      const held = new Set([...known.values()].filter(i => i.category && !leftOut(i, excluded)).map(i => i.category!))
      const asks = window ? LIST_ORDER.filter(c => held.has(c) && !excluded.includes(c)) : []
      // Past the search cap: skipped, and the window stays where it was.
      const capped = searches + asks.length > MAX_SEARCHES + CHANGED_SEARCHES
      for (const category of capped ? [] : asks) {
        const r = await this.call(this.search, async () => await this.deps.post(searchUrl, searchBody(account, { ...startBucket(category, excluded), indexed: window! })), category)
        searches++
        count(category, 'searches')
        const s = parseSearch(r.body)
        if (!s) throw new Stop({ kind: 'failed', message: "The trade site's reply wasn't a search." })
        await readIds(s.result.filter(id => seen.has(id) && known.has(id) && !fresh.has(id)), s.id, category)
      }
      changedDone = !capped
      // Calls left: read again your priced items (every sync), then stacks
      // (oldest read first, STACK_FETCHES a sync, in case the site's indexed
      // time missed a change), then what was read a day or more back.
      const now = this.deps.now()
      const due = [...seen.keys()].map(id => known.get(id)).filter((i): i is Poe2StashItem => !!i && !fresh.has(i.id))
      const listed = due.filter(isListedItem)
      const stacks = capFetches(due.filter(i => !isListedItem(i) && isStackItem(i)).sort((a, b) => a.readAt - b.readAt), i => seen.get(i.id)!, STACK_FETCHES)
      const picked = new Set([...listed, ...stacks].map(i => i.id))
      const old24 = due.filter(i => !picked.has(i.id) && now - i.readAt > REFRESH_MS).sort((a, b) => a.readAt - b.readAt)
      const byQuery = new Map<string, string[]>()
      for (const i of [...listed, ...stacks, ...old24]) {
        const q = seen.get(i.id)!
        byQuery.set(q, [...byQuery.get(q) ?? [], i.id])
      }
      for (const [q, ids] of byQuery) await readIds(ids.filter(id => !fresh.has(id)), q, catOf.get(ids[0]) ?? known.get(ids[0])?.category)
    } catch (e) {
      complete = false
      error = e instanceof Stop ? e.error : { kind: 'failed', message: e instanceof Error ? e.message : String(e) }
      if (error.kind === 'signed-out') this.deps.signedOut?.()
    }
    this.keepRead = null
    try {
      await save()
    } catch (e) {
      this.deps.log?.(`warn [poe2-stash] couldn't save: ${String(e)}`)
      error ??= { kind: 'failed', message: "Couldn't save the stash file. Try again in a moment." }
    }
    // Items the site counts that no bucket showed (too many alike, no category).
    // Overlapping price bands count some twice: the site's own total is exact.
    if (rootTotal != null) unseen = Math.max(0, complete ? rootTotal - seen.size : Math.min(unseen, rootTotal - seen.size))
    const end = this.deps.now()
    if (error?.kind === 'rate-limited') await this.writeGate({ at: end, retryAt: error.retryAt ?? end + 60 * 60 * 1000 })
    else await this.writeGate({ at: end })
    this.set(league, { running: false, phase: null, progress: null, waiting: waiting(), unseen, error, resumeAt: null, requests })
    const done = this.shown({ ...cache, ...this.status, nextSyncAt: this.nextSyncAt(cache, await this.readGate(), end) })
    this.deps.onStatus?.(done)
    return done
  }
}

// Old items, then fresh ones in their place; with a complete listing, items
// the site no longer lists are dropped.
export function mergeItems (old: Poe2StashItem[], fresh: Map<string, Poe2StashItem>, listed: Map<string, unknown> | null): Poe2StashItem[] {
  const out = new Map(old.map(i => [i.id, i]))
  for (const [id, i] of fresh) out.set(id, i)
  return [...out.values()].filter(i => !listed || listed.has(i.id))
}
