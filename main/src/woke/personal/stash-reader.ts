// Reads your own stash tabs from pathofexile.com with your login, in main only.
// The login cookie stays in Electron's cookie store: nothing here reads its
// value, and requests just ask Electron to send the session's cookies.
//
// The first call lists the tabs and returns tab 0. A manual read then reads
// every tab; a quiet read (entering your hideout) reads the tabs read longest
// ago, a few at a time. The endpoint says nothing about which tabs changed.
//
// A map tab comes back empty from that endpoint, so it is read through
// /api/stash (same login, its own rate limit): one call lists its sections
// with how many maps each holds, and only the special map sections (Nightmare,
// Valdo, guardians...) are read, each only when its count changed.
import path from 'path'
import { dataDir, gameDataDir, leagueName, readJson, readJsonStrict, writeAtomic, writeQueue } from '../data-files'
import { RateLimiter } from './rate-limit'
import { StashApiError, apiStashId, isRemoveOnly, parseApiStash, parseStashReply, specialSections } from './stash-parse'
import type { MapSection, StashItem, StashTabInfo } from './stash-parse'
import type { LimiterOptions } from './rate-limit'
import { chosenTabs } from './tab-choice'
import type { TabChoice } from './tab-choice'

export const POE_SITE = 'https://www.pathofexile.com'

export interface HttpReply {
  status: number
  headers: Record<string, string | string[] | undefined>
  body: string
}
export type Fetcher = (url: string) => Promise<HttpReply>

export type ReadMode = 'manual' | 'auto'

export interface CachedSection extends MapSection {
  items: StashItem[]
  // When its items were read; -1 count: not read yet.
  readAt?: number
}

// A section whose count stayed the same is read again after this long anyway:
// one map swapped for another keeps the count.
export const SECTION_FRESH_MS = 24 * 60 * 60 * 1000

export interface CachedTab extends StashTabInfo {
  readAt: number | null
  items: StashItem[]
  // A map tab: the special map sections read, each with its own items.
  sections?: CachedSection[]
}

export interface StashCache {
  version: 1
  league: string
  account: string
  listedAt: number
  // The chosen tabs only (tab-choice.ts).
  tabs: CachedTab[]
  // Remove-only tabs left out.
  skipped?: number
  // Tabs listed, remove-only ones aside; the cache holds the chosen ones.
  listed?: number
}

export interface ReaderError {
  // pick-tabs: no tabs chosen for this league yet; nothing is read until then.
  kind: 'signed-out' | 'rate-limited' | 'failed' | 'pick-tabs'
  message: string
  retryAt?: number
}

export interface ReaderStatus {
  running: boolean
  progress: { done: number, total: number } | null
  league: string | null
  account: string | null
  lastReadAt: number | null
  // Tabs not read in the last read (it stopped early, or a quiet read's budget).
  waiting: number
  // Remove-only tabs, always left out of reads and totals.
  skipped: number
  // Tabs listed (remove-only aside) and how many of them are chosen.
  listed: number
  chosen: number
  error: ReaderError | null
}

export interface ReaderDeps {
  fetch: Fetcher
  now: () => number
  sleep: (ms: number) => Promise<void>
  onStatus: (s: ReaderStatus) => void
  limiter?: RateLimiter
  // /api/stash's own limit ("stash-request-limit"), apart from get-stash-items'.
  apiLimiter?: RateLimiter
  // Which tabs to read in a league; null: not chosen yet. Unset: every tab.
  choice?: (league: string) => Promise<TabChoice | null>
}

// A quiet read reads this many tabs at most (the first call included).
export const AUTO_TABS = 12
// Quiet reads at most this often.
export const AUTO_EVERY_MS = 10 * 60 * 1000
// Stop rather than wait longer than this between calls.
export const MAX_WAIT_MS = 90 * 1000

const STOPPED: ReaderError = { kind: 'failed', message: 'The stash reader is off.' }
const PICK_TABS: ReaderError = { kind: 'pick-tabs', message: 'Choose which tabs to read first.' }
const SIGNED_OUT: ReaderError = { kind: 'signed-out', message: 'Signed out of pathofexile.com. Sign in again in Settings › Game & league.' }

const cacheFile = (league: string) => path.join(gameDataDir('woke-personal'), 'stash', `${leagueName(league)}.json`)
// One pathofexile.com account for both games: kept in PoE 1's folder.
const accountFile = () => path.join(dataDir('woke-personal'), 'account.json')
const queued = writeQueue()

const validCache = (c: StashCache | null) => c && c.version === 1 && Array.isArray(c.tabs) ? c : null

export async function readCache (league: string): Promise<StashCache | null> {
  return validCache(await readJson<StashCache>(cacheFile(league)))
}

export async function readSavedAccount (): Promise<string | null> {
  const a = await readJson<{ account?: unknown }>(accountFile())
  return typeof a?.account === 'string' && a.account ? a.account : null
}

export async function saveAccount (account: string | null) {
  await queued(async () => { await writeAtomic(accountFile(), JSON.stringify({ account })) })
}

// /api/stash/<league>/<stash id>[/<child id>]: the map tab and its sections.
export const API_LIMITS: LimiterOptions = {
  minGapMs: 2000,
  share: 0.6,
  assumed: [{ max: 15, period: 10, penalty: 60 }, { max: 30, period: 300, penalty: 300 }]
}

export const MAP_TAB = 'MapStash'

function apiUrl (league: string, stashId: string, childId?: string) {
  const parts = [league, stashId, ...(childId ? [childId] : [])].map(encodeURIComponent)
  return `${POE_SITE}/api/stash/${parts.join('/')}`
}

function stashUrl (league: string, account: string, index: number, withTabs: boolean) {
  const q = new URLSearchParams({ league, realm: 'pc', accountName: account, tabIndex: String(index), tabs: withTabs ? '1' : '0' })
  return `${POE_SITE}/character-window/get-stash-items?${q.toString()}`
}

class Stop extends Error {
  constructor (readonly error: ReaderError) { super(error.message) }
}

// Signed out: 401, a redirect (to the login page), or a 403 from the site
// itself. A 403 page from Cloudflare (HTML) or a 5xx says nothing about it.
export function isSignedOut (reply: HttpReply) {
  if (reply.status === 401 || (reply.status >= 300 && reply.status < 400)) return true
  return reply.status === 403 && !/^\s*</.test(reply.body)
}

const ENTITIES: Record<string, string> = { amp: '&', lt: '<', gt: '>', quot: '"', '#39': "'", '#x27': "'" }

// The signed-in account from the /my-account page: its title is
// "View Profile - Path of Exile - Name#1234". Null when it isn't that page.
export function profileName (html: string): string | null {
  const m = /<title>\s*View Profile - Path of Exile - ([^<]+?)\s*<\/title>/i.exec(html) ??
    /property="og:title"\s+content="View Profile - Path of Exile - ([^"]+)"/i.exec(html)
  const name = m?.[1].replace(/&(amp|lt|gt|quot|#39|#x27);/g, (_, e: string) => ENTITIES[e]).trim()
  return name || null
}

// The account name, null when signed out, undefined when the site didn't say
// (busy, down, rate-limited, a page we don't know): keep what we knew.
// GGG removed /character-window/get-account-name (404 since 2026), so this
// reads the account page instead; signed out, it redirects to the login.
export async function fetchAccountName (fetch: Fetcher, limiter?: RateLimiter, now = Date.now): Promise<string | null | undefined> {
  const r = await fetch(`${POE_SITE}/my-account`)
  limiter?.update(r.status, r.headers, now())
  if (isSignedOut(r)) return null
  if (r.status !== 200) return undefined
  return profileName(r.body) ?? undefined
}

export class StashReader {
  private limiter: RateLimiter
  private apiLimiter: RateLimiter
  private running: Promise<ReaderStatus> | null = null
  private status: ReaderStatus = { running: false, progress: null, league: null, account: null, lastReadAt: null, waiting: 0, skipped: 0, listed: 0, chosen: 0, error: null }
  league: string | null = null
  // The app's Account name setting, used when the site doesn't say.
  fallbackAccount: string | null = null
  account: string | null = null
  // Quiet reads count from the last try, so a failing one isn't retried at every hideout.
  private lastQuietTry = 0
  // A sign-out during a read must not be undone by that read finishing.
  private signOutCount = 0
  // Turned off by the player: no more calls, a read under way ends at its next one.
  private stopped = false

  constructor (private deps: ReaderDeps) {
    this.limiter = deps.limiter ?? new RateLimiter()
    this.apiLimiter = deps.apiLimiter ?? new RateLimiter(API_LIMITS)
  }

  get current (): ReaderStatus { return { ...this.status } }

  private set (patch: Partial<ReaderStatus>) {
    this.status = { ...this.status, ...patch }
    this.deps.onStatus(this.current)
  }

  // A league switch shows that league's last read.
  async setLeague (league: string | null) {
    if (league === this.league) return
    this.league = league
    const cache = league ? await readCache(league) : null
    const last = cache?.tabs.reduce<number | null>((m, t) => t.readAt != null && (m == null || t.readAt > m) ? t.readAt : m, null) ?? null
    this.set({ league, lastReadAt: last, waiting: 0, skipped: cache?.skipped ?? 0, listed: cache?.listed ?? 0, chosen: cache?.tabs.length ?? 0, error: null })
  }

  // Used before the first status, from the saved account.
  restoreAccount (account: string) {
    if (this.account) return
    this.account = account
    this.set({ account })
  }

  signedOut () {
    this.account = null
    this.signOutCount++
    this.set({ account: null, error: SIGNED_OUT })
  }

  stop () {
    this.stopped = true
    this.signOutCount++
  }

  signedIn (account: string) {
    if (this.stopped) return
    this.account = account
    this.set({ account, error: this.status.error?.kind === 'signed-out' ? null : this.status.error })
  }

  // Waits for the rate limiter, then asks; turns refusals into a Stop.
  // api: an /api/stash call, where a 403 refuses that tab, not the login.
  private async get (url: string, limiter = this.limiter, api = false): Promise<HttpReply> {
    if (this.stopped) throw new Stop(STOPPED)
    const wait = limiter.delay(this.deps.now())
    if (wait > MAX_WAIT_MS) {
      throw new Stop({ kind: 'rate-limited', message: 'pathofexile.com asked us to slow down. The rest is read later.', retryAt: this.deps.now() + wait })
    }
    if (wait > 0) await this.deps.sleep(wait)
    if (this.stopped) throw new Stop(STOPPED)
    limiter.record(this.deps.now())
    const reply = await this.deps.fetch(url)
    limiter.update(reply.status, reply.headers, this.deps.now())
    if (reply.status === 429) {
      throw new Stop({ kind: 'rate-limited', message: 'pathofexile.com asked us to slow down. The rest is read later.', retryAt: limiter.blockedUntil })
    }
    if (isSignedOut(reply) && !(api && reply.status === 403)) throw new Stop(SIGNED_OUT)
    if (reply.status !== 200) throw new Stop({ kind: 'failed', message: `pathofexile.com answered ${reply.status}.` })
    return reply
  }

  private parse (body: string) {
    try {
      return parseStashReply(body)
    } catch (e) {
      // Code 6: forbidden (logged out, or another account's stash).
      if (e instanceof StashApiError && e.code === 6) throw new Stop(SIGNED_OUT)
      throw new Stop({ kind: 'failed', message: e instanceof Error ? e.message : String(e) })
    }
  }

  private parseApi (body: string) {
    try {
      return parseApiStash(body)
    } catch (e) {
      if (e instanceof StashApiError && e.code === 6) throw new Stop(SIGNED_OUT)
      throw new Stop({ kind: 'failed', message: e instanceof Error ? e.message : String(e) })
    }
  }

  // A map tab: one call for its sections, then each special map section whose
  // count changed (or that wasn't read for a day, or never). The tab's
  // sections and items are updated after each section, so a read stopped
  // half way (rate limit) goes on from there next time.
  private async readMapTab (league: string, tab: CachedTab) {
    const id = apiStashId(tab.id)
    if (!id) throw new Stop({ kind: 'failed', message: `Can't read the map tab "${tab.name}".` })
    const root = this.parseApi((await this.get(apiUrl(league, id), this.apiLimiter, true)).body)
    const old = new Map((tab.sections ?? []).map(s => [s.id, s]))
    const now = this.deps.now()
    const sections: CachedSection[] = []
    const todo: number[] = []
    for (const s of specialSections(root.children)) {
      const before = old.get(s.id)
      if (s.count === 0) {
        sections.push({ ...s, items: [], readAt: now })
      } else if (before && before.count === s.count && before.readAt != null && now - before.readAt < SECTION_FRESH_MS) {
        sections.push({ ...s, items: before.items, readAt: before.readAt })
      } else {
        // Until it's read: what we had, marked unread so it's read next time.
        sections.push({ ...s, count: -1, items: before?.items ?? [] })
        todo.push(sections.length - 1)
      }
    }
    const commit = () => {
      tab.sections = sections.map(s => ({ ...s }))
      tab.items = sections.flatMap(s => s.items)
    }
    commit()
    for (const at of todo) {
      const s = sections[at]
      const reply = this.parseApi((await this.get(apiUrl(league, id, s.id), this.apiLimiter, true)).body)
      sections[at] = { ...s, count: root.children.find(c => c.id === s.id)!.count, items: reply.items, readAt: this.deps.now() }
      commit()
    }
  }

  // The league's tab list, remove-only tabs aside: one call, through the same
  // rate limit as reads. Leaves the status alone; says why when it can't.
  async listTabs (): Promise<{ league: string, tabs: StashTabInfo[] } | { error: string }> {
    const league = this.league
    if (!league) return { error: 'No league set.' }
    if (this.stopped) return { error: STOPPED.message }
    let account = this.account
    if (!account) {
      const signOuts = this.signOutCount
      account = await fetchAccountName(this.deps.fetch, this.limiter, this.deps.now) ?? null
      if (this.signOutCount !== signOuts) return { error: SIGNED_OUT.message }
      if (account) this.signedIn(account)
    }
    account ??= this.fallbackAccount
    if (!account) return { error: SIGNED_OUT.message }
    try {
      const first = this.parse((await this.get(stashUrl(league, account, 0, true))).body)
      return { league, tabs: (first.tabs ?? []).filter(t => !isRemoveOnly(t)) }
    } catch (e) {
      if (!(e instanceof Stop)) throw e
      if (e.error.kind === 'signed-out') this.signedOut()
      if (e.error.kind === 'rate-limited' && e.error.retryAt) {
        return { error: `pathofexile.com asked us to slow down. Try again in ${Math.max(1, Math.ceil((e.error.retryAt - this.deps.now()) / 60_000))} min.` }
      }
      return { error: e.error.message }
    }
  }

  read (mode: ReadMode): Promise<ReaderStatus> {
    if (this.stopped) return Promise.resolve(this.current)
    if (this.running) return this.running
    const run = this.run(mode).finally(() => { this.running = null })
    this.running = run
    return run
  }

  // A quiet read when one is due (entering the hideout).
  readIfDue (): Promise<ReaderStatus> | null {
    if (!this.league || this.running) return null
    if (this.status.error?.kind === 'signed-out') return null
    const now = this.deps.now()
    const last = Math.max(this.status.lastReadAt ?? 0, this.lastQuietTry)
    if (now - last < AUTO_EVERY_MS) return null
    if (this.status.error?.retryAt != null && this.status.error.retryAt > now) return null
    this.lastQuietTry = now
    return this.read('auto')
  }

  private async run (mode: ReadMode): Promise<ReaderStatus> {
    const league = this.league
    if (!league) {
      this.set({ error: { kind: 'failed', message: 'No league set.' } })
      return this.current
    }
    this.set({ running: true, progress: null, error: null })
    const signOuts = this.signOutCount
    // Switched league or signed out meanwhile: this run's result isn't news.
    const stale = () => this.league !== league || this.signOutCount !== signOuts
    const report = (patch: Partial<ReaderStatus>) => {
      this.set(stale() ? { running: false, progress: null } : patch)
    }
    let cache: StashCache | null = null
    let changed = false
    let waiting = 0
    // Written before the done status goes out: the overlay reads the cache
    // as soon as it hears a read finished.
    let saved = false
    const save = async () => {
      if (saved || !cache || !changed || this.stopped) return
      saved = true
      const toSave = cache
      await queued(async () => { await writeAtomic(cacheFile(league), JSON.stringify(toSave)) })
    }
    try {
      // No tabs chosen yet: no call at all.
      const choice = this.deps.choice ? await this.deps.choice(league) : { template: 'league' as const, ids: [] }
      if (!choice) throw new Stop(PICK_TABS)
      let account = this.account
      if (!account) {
        account = await fetchAccountName(this.deps.fetch, this.limiter, this.deps.now) ?? null
        if (this.signOutCount !== signOuts) throw new Stop(SIGNED_OUT)
        if (account) this.signedIn(account)
      }
      account ??= this.fallbackAccount
      if (!account) throw new Stop(SIGNED_OUT)

      // Strict: tabs this read doesn't get to keep what the file has, so a
      // file that can't be read right now (locked) stops it.
      const old = await readJsonStrict<StashCache | null>(cacheFile(league), null).then(validCache, () => {
        throw new Error("Couldn't read your saved stash. Try again in a moment.")
      })
      const kept = old && old.account === account ? old : null
      const now = this.deps.now()

      const first = this.parse((await this.get(stashUrl(league, account, 0, true))).body)
      // No tab list in the reply: keep the one we had.
      const all = first.tabs ?? kept?.tabs.map(({ readAt: _r, items: _i, ...t }) => t) ?? []
      const listedTabs = all.filter(t => !isRemoveOnly(t))
      const skipped = (all.length - listedTabs.length) + (first.tabs ? 0 : kept?.skipped ?? 0)
      const listed = first.tabs ? listedTabs.length : kept?.listed ?? listedTabs.length
      const byId = new Map((kept?.tabs ?? []).map(t => [t.id, t]))
      const tabs: CachedTab[] = chosenTabs(choice, listedTabs).map(t => {
        const was = byId.get(t.id)
        return { ...t, readAt: was?.readAt ?? null, items: was?.items ?? [], ...(was?.sections ? { sections: was.sections } : {}) }
      })
      cache = { version: 1, league, account, listedAt: now, tabs, skipped, listed }
      changed = true
      if (!stale()) this.set({ skipped, listed, chosen: tabs.length })
      // The first call also brings tab 0's items; kept only if tab 0 is chosen.
      // A map tab's items never come with it.
      const zero = tabs.find(t => t.index === 0 && t.type !== MAP_TAB)
      if (zero) {
        zero.items = first.items
        zero.readAt = this.deps.now()
      }

      let todo = tabs.filter(t => t !== zero)
      if (mode === 'auto') {
        todo = todo
          .filter(t => t.readAt == null || !isRemoveOnly(t))
          .sort((a, b) => (a.readAt ?? 0) - (b.readAt ?? 0))
        waiting = Math.max(0, todo.length - (AUTO_TABS - 1))
        todo = todo.slice(0, AUTO_TABS - 1)
      }
      const total = todo.length + 1
      this.set({ progress: { done: 1, total } })
      for (let i = 0; i < todo.length; i++) {
        const tab = todo[i]
        try {
          if (tab.type === MAP_TAB) {
            // Its own rate limit: a map tab that is slowed down or can't be
            // read doesn't stop the other tabs. Signed out or turned off does.
            let done = false
            let failed = false
            try {
              await this.readMapTab(league, tab)
              done = true
            } catch (e) {
              if (this.stopped || (e instanceof Stop && e.error.kind === 'signed-out')) throw e
              if (e instanceof Stop && e.error.kind === 'rate-limited') waiting++
              else failed = true
            }
            if (done || (failed && tab.readAt != null)) {
              // Read, or refused after an earlier read: counts with what it had.
              tab.readAt = this.deps.now()
            } else if (failed && cache) {
              // Never read and refused: left out, as if not chosen, so a later
              // read doesn't book its maps as a gain.
              cache.tabs = cache.tabs.filter(t => t !== tab)
            }
            // Slowed down: the next read goes on from the sections read so far.
          } else {
            const reply = this.parse((await this.get(stashUrl(league, account, tab.index, false))).body)
            tab.items = reply.items
            tab.readAt = this.deps.now()
          }
        } catch (e) {
          waiting += todo.length - i
          throw e
        }
        if (!stale()) this.set({ progress: { done: i + 2, total } })
      }
      const doneAt = this.deps.now()
      await save()
      report({ running: false, progress: null, lastReadAt: doneAt, waiting, error: null })
    } catch (e) {
      const error: ReaderError = e instanceof Stop ? e.error : { kind: 'failed', message: e instanceof Error ? e.message : String(e) }
      if (error.kind === 'signed-out') this.account = null
      // Tabs read before the stop still count.
      const anyRead = cache?.tabs.some(t => t.readAt != null && t.readAt >= (cache?.listedAt ?? 0))
      try { await save() } catch {}
      report({ running: false, progress: null, waiting, error, account: this.account, lastReadAt: anyRead ? this.deps.now() : this.status.lastReadAt })
    } finally {
      // Turned off meanwhile: write nothing more.
      await save()
    }
    return this.current
  }
}
