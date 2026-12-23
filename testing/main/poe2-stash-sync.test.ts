// PoE 2 stash sync (main/src/woke/personal/poe2-stash-sync.ts): parsing real
// trade2 fetch replies (sanitised), how a stash of more than 100 items splits
// into searches, the incremental resync, the per-sync cap, the rate-limit
// share, giving way to price checks, and Sync now's 15-minute cooldown. No
// live calls.
import { describe, it, expect, beforeEach } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import {
  AUTO_EVERY_MS, CATEGORIES, FETCH_LIMITS, MANUAL_GAP_MS, MAX_FETCHES, Poe2StashSync, SEARCH_LIMITS,
  EXCLUSIONS, changedWindow, cleanExclusions, entersHubArea, mergeItems, parseFetch, parseSearch, searchBody, splitBucket, startBucket
} from '../../main/src/woke/personal/poe2-stash-sync'
import type { Bucket, Poe2StashItem, Poe2StashProgress, Poe2StashReply } from '../../main/src/woke/personal/poe2-stash-sync'
import { RateLimiter } from '../../main/src/woke/personal/rate-limit'
import { parseTradeTag, tradeKind, TradeTraffic } from '../../main/src/woke/trade-traffic'
import type { HttpReply } from '../../main/src/woke/personal/stash-reader'

const FIX = path.join(__dirname, '../fixtures/poe2-trade2')
const UNPRICED = fs.readFileSync(path.join(FIX, 'fetch-stash-unpriced.json'), 'utf8')
const RINGS = fs.readFileSync(path.join(FIX, 'fetch-gold-rings.json'), 'utf8')
const TEMPLATE = (JSON.parse(UNPRICED) as { result: Array<Record<string, any>> }).result[3]

describe('parse (real PoE 2 trade replies)', () => {
  it('reads unpriced stash items: tab, place, no price note', () => {
    const items = parseFetch(UNPRICED, 5)!
    expect(items).toHaveLength(10)
    const ring = items.find(i => i.name === 'Phoenix Turn')!
    expect(ring).toMatchObject({ typeLine: 'Sapphire Ring', frameType: 2, tab: '4Q', x: 13, y: 13, ask: null, readAt: 5 })
    expect(items.filter(i => i.tab === 'gem').map(i => i.typeLine)).toContain('Uncut Support Gem (Level 1)')
    expect(items.every(i => i.ask === null && i.indexed > 0)).toBe(true)
    // No seller data in the fixture.
    expect(UNPRICED).not.toMatch(/whisper/)
  })

  it('reads a price note', () => {
    const items = parseFetch(RINGS, 1)!
    expect(items[0]).toMatchObject({ name: 'Honour Grasp', typeLine: 'Gold Ring', ask: { amount: 1, currency: 'transmute' } })
    expect(items.every(i => i.tab.length > 0)).toBe(true)
  })

  it("isn't fooled by a reply that isn't one", () => {
    expect(parseFetch('nope', 1)).toBeNull()
    expect(parseFetch('{"result":[{"id":"x"}]}', 1)).toEqual([])
    expect(parseSearch('{"id":"q","result":["a","b"],"total":250}')).toEqual({ id: 'q', total: 250, result: ['a', 'b'] })
    expect(parseSearch('{"error":{}}')).toBeNull()
  })

  it('knows a hideout or a town in Client.txt', () => {
    expect(entersHubArea(['2026/12/08 06:00:00 1 [DEBUG Client 1] Generating level 75 area "HideoutFelled" with seed 1'])).toBe(true)
    expect(entersHubArea(['Generating level 15 area "G1_town" with seed 1'])).toBe(true)
    expect(entersHubArea(['Generating level 79 area "MapBluff" with seed 1'])).toBe(false)
  })
})

describe('searches', () => {
  it('asks for every sale type by default (unpriced items are listed too)', () => {
    const q = JSON.parse(searchBody('exile0#1000', {})) as any
    expect(q.query.status.option).toBe('any')
    expect(q.query.filters.trade_filters.filters).toEqual({ account: { input: 'exile0#1000' }, sale_type: { option: 'any' } })
    const buy = JSON.parse(searchBody('a', { category: 'gem', sale: 'buyout', price: { min: 1, max: 3 } })) as any
    expect(buy.query.filters.trade_filters.filters.sale_type).toBeUndefined()
    expect(buy.query.filters.trade_filters.filters.price).toEqual({ min: 1, max: 3 })
    expect(buy.query.filters.type_filters.filters.category).toEqual({ option: 'gem' })
  })

  it('splits by category, sale type, sub-category, rarity, then price bands for buyouts', () => {
    // Currency first (LIST_ORDER), then the rest.
    expect(splitBucket({}).map(b => b.category)).toEqual(['currency', ...CATEGORIES.filter(c => c !== 'currency')])
    expect(splitBucket({ category: 'gem' }).map(b => b.sale)).toEqual(['buyout', 'priced_with_info', 'unpriced'])
    const subs = splitBucket({ category: 'gem', sale: 'unpriced' })
    expect(subs.map(b => b.category)).toEqual(['gem.activegem', 'gem.supportgem', 'gem.metagem'])
    expect(splitBucket(subs[0]).map(b => b.rarity)).toEqual(['normal', 'magic', 'rare', 'unique'])
    // Unpriced: item level bands (the last resort, below).
    expect(splitBucket({ ...subs[0], rarity: 'normal' })[0].ilvl).toEqual({ min: 1, max: 64 })
    const buy = { category: 'gem.activegem', sub: true, sale: 'buyout' as const, rarity: 'normal' }
    const bands = splitBucket(buy)
    expect(bands[0].price).toEqual({ min: 0, max: 1 })
    expect(bands.at(-1)!.price).toEqual({ min: 5000 })
    expect(splitBucket({ ...buy, price: { min: 1, max: 9 } }).map(b => b.price)).toEqual([{ min: 1, max: 3 }, { min: 3, max: 9 }])
    // Many items at one price: on to item level.
    expect(splitBucket({ ...buy, price: { min: 1, max: 1.01 } })[0].ilvl).toEqual({ min: 1, max: 64 })
    // Currency has no rarity: straight to price bands.
    expect(splitBucket({ category: 'currency.omen', sub: true, sale: 'buyout' })[0].price).toEqual({ min: 0, max: 1 })
    expect(splitBucket({ category: 'currency.omen', sub: true, sale: 'unpriced' })[0].stack).toEqual({ min: 1, max: 1 })
  })
})

// A fake trade site: a stash of `count` unpriced or priced-with-info
// accessories over 3 sub-categories and 4 rarities, search replies honouring
// the filters, fetch replies built from a real item.
// stack: a stack size (currency; gear has none); ilvl: 80 unless set;
// changedAt: when the site last indexed it again (a stack spent or added to).
interface SiteItem { id: string, sub: string, rarity: string, sale: string, tab: string, price?: number, stack?: number, ilvl?: number, changedAt?: number }
const HOURS: Record<string, number> = { '1hour': 1, '3hours': 3, '12hours': 12, '1day': 24, '3days': 72, '1week': 168, '2weeks': 336, '1month': 720, '2months': 1440 }
interface Site { items: SiteItem[] }
const SUBS = ['accessory.ring', 'accessory.amulet', 'accessory.belt']
const RARITY = ['normal', 'magic', 'rare', 'unique']
function item (id: string, i: number): SiteItem {
  return { id, sub: SUBS[i % 3], rarity: RARITY[Math.floor(i / 3) % 4], sale: Math.floor(i / 12) % 2 ? 'priced_with_info' : 'unpriced', tab: `Tab ${i % 5}` }
}
function makeSite (count: number): Site {
  return { items: Array.from({ length: count }, (_, i) => item(`id${String(i).padStart(4, '0')}`, i)) }
}

const HEADERS = {}

function setup (site: Site, opts: { busy?: () => number, failAt?: number, status?: number, exclude?: () => string[] } = {}) {
  let t = Date.parse('2026-12-08T06:00:00Z')
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-poe2-stash-'))
  const posts: Bucket[] = []
  const postTimes: number[] = []
  const gets: string[] = []
  let calls = 0
  const statuses: Array<Poe2StashReply | Poe2StashProgress> = []
  const reply = (status: number, body: string): HttpReply => ({ status, headers: HEADERS, body })
  const sync = new Poe2StashSync({
    post: async (_url, body) => {
      calls++
      if (opts.failAt === calls) return reply(opts.status ?? 429, '')
      const q = JSON.parse(body) as any
      const b: Bucket = {
        category: q.query.filters.type_filters?.filters.category?.option,
        sale: q.query.filters.trade_filters.filters.sale_type?.option,
        rarity: q.query.filters.type_filters?.filters.rarity?.option,
        price: q.query.filters.trade_filters.filters.price,
        stack: q.query.filters.misc_filters?.filters.stack_size,
        ilvl: q.query.filters.type_filters?.filters.ilvl,
        indexed: q.query.filters.trade_filters.filters.indexed?.option
      }
      posts.push(b)
      postTimes.push(t)
      // No sale_type: buyout or fixed price. The price filter includes both ends.
      const match = site.items.filter(i => {
        if (b.category && !(b.category === i.sub || i.sub.startsWith(`${b.category}.`))) return false
        if (!b.sale ? i.sale !== 'buyout' : b.sale !== 'any' && b.sale !== i.sale) return false
        if (b.price && (i.price == null || i.price < b.price.min || (b.price.max != null && i.price > b.price.max))) return false
        if (b.rarity && b.rarity !== i.rarity) return false
        const within = (v: number | undefined, r?: { min: number, max?: number }) => !r || (v != null && v >= r.min && (r.max == null || v <= r.max))
        if (!within(i.stack, b.stack) || !within(i.ilvl ?? 80, b.ilvl)) return false
        if (b.indexed && !(i.changedAt != null && i.changedAt >= t - HOURS[b.indexed] * 3_600_000)) return false
        return true
      })
      return reply(200, JSON.stringify({ id: `q${posts.length}`, total: match.length, result: match.slice(0, 100).map(i => i.id) }))
    },
    get: async (url) => {
      calls++
      if (opts.failAt === calls) return reply(opts.status ?? 429, '')
      gets.push(url)
      const ids = decodeURIComponent(url.split('/fetch/')[1].split('?')[0]).split(',')
      const result = ids.map(id => {
        const it = site.items.find(i => i.id === id)!
        // The item's rarity as the site sends it (frameType 3: unique).
        const frameType = it.rarity === 'unique' ? 3 : it.rarity === 'rare' ? 2 : it.rarity === 'magic' ? 1 : 0
        return { ...TEMPLATE, id, item: { ...TEMPLATE.item, frameType, ...(it.stack != null ? { stackSize: it.stack } : {}), ilvl: it.ilvl ?? 80 }, listing: { ...TEMPLATE.listing, stash: { name: it.tab, x: 1, y: 2 }, ...(it.price != null ? { price: { type: '~b/o', amount: it.price, currency: 'exalted' } } : {}) } }
      })
      return reply(200, JSON.stringify({ result }))
    },
    now: () => t,
    sleep: async (ms) => { t += ms },
    busyFor: opts.busy,
    exclude: opts.exclude,
    dir: () => dir,
    onStatus: (r) => { statuses.push(r) }
  })
  return { sync, posts, postTimes, gets, statuses, calls: () => calls, dir, advance: (ms: number) => { t += ms }, now: () => t }
}

const LEAGUE = 'Rise of the Abyssal'
const ACCOUNT = 'exile0#1000'

describe('a sync', () => {
  let s: ReturnType<typeof setup>
  beforeEach(() => { s = setup(makeSite(250)) })

  it('lists a stash of more than 100 by splitting, and reads every item once', async () => {
    const r = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.error).toBeNull()
    expect(r.items).toHaveLength(250)
    expect(new Set(r.items.map(i => i.id)).size).toBe(250)
    expect(r.items[0]).toMatchObject({ typeLine: 'Sapphire Ring', ask: null })
    expect(r.listed).toBe(250)
    expect(r.listedAt).not.toBeNull()
    expect(r.unseen).toBe(0)
    // Fetches of up to 10, one bucket at a time.
    expect(s.gets.length).toBeGreaterThanOrEqual(25)
    expect(s.gets.length).toBeLessThanOrEqual(30)
    // Root, categories, accessory's sale types, then its sub-categories.
    expect(s.posts.some(b => b.category === 'accessory.ring' && b.sale === 'unpriced')).toBe(true)
    // Progress events carry no items; the last one is the whole reply.
    expect(s.statuses.some(x => x.running && x.phase === 'reading' && 'statusOnly' in x && !('items' in x))).toBe(true)
    expect((s.statuses.at(-1) as Poe2StashReply).items).toHaveLength(250)
  })

  it('reads only new items on the next sync and drops ones no longer listed', async () => {
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    const site = makeSite(250)
    // 20 sold, 15 new.
    site.items.splice(0, 20)
    for (let i = 0; i < 15; i++) site.items.push(item(`new${i}`, i))
    const s2 = setup(site)
    fs.cpSync(s.dir, s2.dir, { recursive: true })
    // Past the first sync's end and its cooldown.
    s2.advance(s.now() - s2.now() + MANUAL_GAP_MS + 1)
    const r = await s2.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.items).toHaveLength(245)
    expect(r.items.some(i => i.id === 'id0000')).toBe(false)
    expect(r.items.filter(i => i.id.startsWith('new'))).toHaveLength(15)
    // Only the 15 new ones fetched.
    const fetched = s2.gets.flatMap(u => decodeURIComponent(u.split('/fetch/')[1].split('?')[0]).split(','))
    expect(fetched.sort()).toEqual(Array.from({ length: 15 }, (_, i) => `new${i}`).sort())
  })

  it('reads your priced items again every sync, so a reprice shows on the next one (the rest a day on)', async () => {
    const site = makeSite(40)
    for (const i of site.items.slice(0, 12)) i.price = 5
    const one = setup(site)
    await one.sync.read(LEAGUE, ACCOUNT, 'manual')
    // An hour on: one repriced, one note taken off.
    site.items[0].price = 3
    delete site.items[1].price
    const two = setup(site)
    fs.cpSync(one.dir, two.dir, { recursive: true })
    two.advance(one.now() - two.now() + 60 * 60 * 1000)
    const r = await two.sync.read(LEAGUE, ACCOUNT, 'manual')
    const fetched = two.gets.flatMap(u => decodeURIComponent(u.split('/fetch/')[1].split('?')[0]).split(','))
    // Only the 12 priced ones, in two fetches; the 28 unpriced wait for a day.
    expect(fetched.sort()).toEqual(site.items.slice(0, 12).map(i => i.id).sort())
    expect(two.gets).toHaveLength(2)
    expect(r.items.find(i => i.id === site.items[0].id)!.ask).toEqual({ amount: 3, currency: 'exalted' })
    expect(r.items.find(i => i.id === site.items[1].id)!.ask).toBeNull()
  })

  it('reads at most MAX_FETCHES per sync; the rest waits for the next one', async () => {
    const big = setup(makeSite(1300))
    const r = await big.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(big.gets.length).toBe(MAX_FETCHES)
    expect(r.items.length).toBeLessThanOrEqual(MAX_FETCHES * 10)
    // All listed, not all read: the rest is counted as waiting, and the stash
    // not as read once.
    expect(r).toMatchObject({ error: null, waiting: 1300 - r.items.length, readOnce: null })
    big.advance(AUTO_EVERY_MS)
    const next = await big.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(next).toMatchObject({ waiting: 0, readOnce: [] })
    expect(next.items).toHaveLength(1300)
  })

  it("counts what a bucket of more than 100 alike items can't show, and drops nothing", async () => {
    const site = makeSite(150)
    for (const i of site.items) Object.assign(i, { sub: 'accessory.ring', rarity: 'normal', sale: 'unpriced' })
    const s1 = setup(site)
    const r = await s1.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.items).toHaveLength(100)
    expect(r.unseen).toBe(50)
    expect(r.listedAt).toBeNull()
  })

  it('lists many buyouts at one round price without running out of searches', async () => {
    const site = makeSite(0)
    // 150 waystone-like buyouts all at exactly 1 ex, 40 at 3 ex, 20 at 0.5.
    const at = (n: number, price: number, tag: string) => Array.from({ length: n }, (_, i) => ({ ...item(`${tag}${i}`, 0), sale: 'buyout', price }))
    site.items = [...at(150, 1, 'one'), ...at(40, 3, 'three'), ...at(20, 0.5, 'half')]
    const s1 = setup(site)
    const r = await s1.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.error).toBeNull()
    // Well under the per-sync cap (80), with every category asked.
    expect(s1.posts.length).toBeLessThan(80)
    // The 0.5s and the 3s are all read; the 1s show their first 100.
    expect(r.items.filter(i => i.id.startsWith('half'))).toHaveLength(20)
    expect(r.items.filter(i => i.id.startsWith('three'))).toHaveLength(40)
    expect(r.unseen).toBe(50)
  })

  it("reads every buyout when a band holds all its parent's items but at many prices", async () => {
    const site = makeSite(0)
    // 300 rare rings from 1.1 to 2.9 ex: all in the 1-3 band.
    site.items = Array.from({ length: 300 }, (_, i) => ({ ...item(`r${i}`, 0), sub: 'accessory.ring', rarity: 'rare', sale: 'buyout', price: Math.round((1.1 + 1.8 * i / 299) * 100) / 100 }))
    const s1 = setup(site)
    const r = await s1.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.error).toBeNull()
    expect(r.unseen).toBe(0)
    expect(r.items).toHaveLength(300)
    expect(r.listedAt).not.toBeNull()
  })

  it("reads a small stash's items of a kind outside the categories from its first search", async () => {
    const site = makeSite(10)
    site.items.push({ ...item('odd', 0), sub: 'odd.kind' })
    const s1 = setup(site)
    const r = await s1.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.items.map(i => i.id)).toContain('odd')
    expect(r.items.find(i => i.id === 'odd')!.category).toBeUndefined()
    expect(r.listedAt).not.toBeNull()
    expect(r.requests.other.fetches).toBe(1)
  })

  it('two Sync nows at once start one sync', async () => {
    const s1 = setup(makeSite(30))
    const [a, b] = await Promise.all([s1.sync.begin(LEAGUE, ACCOUNT, 'manual'), s1.sync.begin(LEAGUE, ACCOUNT, 'manual')])
    expect([a, b].filter(Boolean)).toHaveLength(1)
    // Answered as soon as it starts, before any call to the site.
    expect(s1.posts).toHaveLength(0)
    await (a ?? b)!.done
    // One listing: the root search once.
    expect(s1.posts.filter(p => !p.category)).toHaveLength(1)
  })

  it("a stash file that can't be read now holds no cooldown (nothing was asked of the site)", async () => {
    const s1 = setup(makeSite(30))
    await s1.sync.read(LEAGUE, ACCOUNT, 'manual')
    const file = fs.readdirSync(s1.dir).find(f => !f.startsWith('_'))!
    const s2 = setup(makeSite(30))
    fs.mkdirSync(path.join(s2.dir, file))
    const r = await s2.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.error?.kind).toBe('failed')
    expect(r.nextSyncAt).toBeNull()
  })

  it("a stash file that can't be read now (locked) stops the sync and writes nothing over it", async () => {
    const s1 = setup(makeSite(30))
    await s1.sync.read(LEAGUE, ACCOUNT, 'manual')
    const file = fs.readdirSync(s1.dir).find(f => !f.startsWith('_'))!
    const s2 = setup(makeSite(30))
    // A path that can't be read as a file stands in for a locked one.
    fs.mkdirSync(path.join(s2.dir, file))
    const r = await s2.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.error?.kind).toBe('failed')
    expect(s2.posts).toHaveLength(0)
    expect(fs.statSync(path.join(s2.dir, file)).isDirectory()).toBe(true)
  })

  it('switched off and back on during a sync: it carries on', async () => {
    let flip: (() => void) | null = null
    const s1 = setup(makeSite(30), { busy: () => { flip?.(); flip = null; return 0 } })
    flip = () => { s1.sync.cancel(); s1.sync.resume() }
    const r = await s1.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.error).toBeNull()
    expect(r.items).toHaveLength(30)
    const s2 = setup(makeSite(30), { busy: () => { flip?.(); flip = null; return 0 } })
    flip = () => { s2.sync.cancel() }
    expect((await s2.sync.read(LEAGUE, ACCOUNT, 'manual')).error?.message).toMatch(/off/)
  })

  it('stops on a 429 and keeps what it read', async () => {
    const hit = setup(makeSite(250), { failAt: 20 })
    const r = await hit.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.error?.kind).toBe('rate-limited')
    expect(r.items.length).toBeGreaterThan(0)
    expect(r.items.length).toBeLessThan(250)
    expect(r.listedAt).toBeNull()
  })

  it("keeps the site's slow-down over a restart: no sync before it ends", async () => {
    const hit = setup(makeSite(250), { failAt: 3 })
    const r = await hit.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.error?.kind).toBe('rate-limited')
    const again = setup(makeSite(250))
    fs.cpSync(hit.dir, again.dir, { recursive: true })
    again.advance(hit.now() - again.now() + MANUAL_GAP_MS + 1)
    const r2 = await again.sync.read(LEAGUE, ACCOUNT, 'auto')
    expect(again.posts).toHaveLength(0)
    expect(r2.nextSyncAt).toBeGreaterThan(again.now())
  })

  // Price checks that keep the site's 5-minute fetch window full.
  const FULL = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '100:300:1800', 'x-rate-limit-ip-state': '60:300:0' }

  it('reads 400 items in one go: it waits out its share of the 5 minutes, says when it carries on, and keeps to a third', async () => {
    const s = setup(makeSite(400))
    const getTimes: number[] = []
    const push = s.gets.push.bind(s.gets)
    s.gets.push = (...x) => { getTimes.push(s.now()); return push(...x) }
    const r = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r).toMatchObject({ waiting: 0, error: null, readOnce: [], resumeAt: null })
    expect(r.items).toHaveLength(400)
    // Told while paused: running, still under way, up to 5 minutes ahead.
    const paused = s.statuses.filter(x => x.resumeAt != null)
    expect(paused.length).toBeGreaterThan(0)
    expect(paused.every(x => x.running && 'statusOnly' in x)).toBe(true)
    // Told again only when the time changes, and cleared once it carries on.
    expect(new Set(paused.map(x => x.resumeAt)).size).toBe(paused.length)
    expect(s.statuses.at(-2)!.resumeAt).toBeNull()
    // Never more than a third of any 5 minutes (100 fetches, 60 searches).
    for (const t of getTimes) expect(getTimes.filter(x => x >= t && x < t + 300_000).length).toBeLessThanOrEqual(33)
    for (const t of s.postTimes) expect(s.postTimes.filter(x => x >= t && x < t + 300_000).length).toBeLessThanOrEqual(20)
  })

  it('a price check during a pause pushes its end out, and a few of them minutes apart do not end the sync', async () => {
    const checks: number[] = []
    const s: ReturnType<typeof setup> = setup(makeSite(400), {
      busy: () => {
        const at = s.now()
        // Three price checks, 4 minutes apart, from the first pause on.
        if (s.gets.length === 33 && checks.length < 3 && at - (checks.at(-1) ?? 0) >= 240_000) {
          checks.push(at)
          s.sync.onTrade('fetch', 200, FULL)
          return 4000
        }
        return 0
      }
    })
    const r = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(checks).toHaveLength(3)
    expect(r).toMatchObject({ waiting: 0, error: null })
    expect(r.items).toHaveLength(400)
  })

  it('while a long sync runs, another league is not offered Sync now', async () => {
    let asked: Promise<Poe2StashReply> | null = null
    const from = { at: 0 }
    const s: ReturnType<typeof setup> = setup(makeSite(1000), { busy: () => { if (!asked && s.now() - from.at > MANUAL_GAP_MS) asked = s.sync.read('Other', ACCOUNT, 'none'); return 0 } })
    from.at = s.now()
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(asked).not.toBeNull()
    expect((await asked!).nextSyncAt).not.toBeNull()
  })

  it('signing out during a pause ends the sync there, keeps what it read, and a new login syncs again', async () => {
    let calls = -1
    const s: ReturnType<typeof setup> = setup(makeSite(400), { busy: () => { if (calls < 0 && s.gets.length === 33) { calls = s.calls(); s.sync.signedOut() } return 0 } })
    const r = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(s.calls()).toBe(calls)
    expect(r).toMatchObject({ running: false, resumeAt: null, error: { kind: 'signed-out' } })
    expect(r.items.length).toBeGreaterThan(300)
    s.advance(AUTO_EVERY_MS)
    expect(await s.sync.read(LEAGUE, ACCOUNT, 'manual')).toMatchObject({ error: null, waiting: 0 })
  })

  it('quitting during a pause keeps what was read: the next start reads only the rest', async () => {
    let quit = false
    const s: ReturnType<typeof setup> = setup(makeSite(400), { busy: () => { if (!quit && s.gets.length === 33 && s.statuses.at(-1)?.resumeAt != null) { quit = true; s.sync.stop() } return 0 } })
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(quit).toBe(true)
    const next = setup(makeSite(400))
    fs.cpSync(s.dir, next.dir, { recursive: true })
    next.advance(s.now() - next.now() + AUTO_EVERY_MS)
    // Not a finished sync: no time, and its rest won't read as gained.
    expect(await next.sync.read(LEAGUE, ACCOUNT, 'none')).toMatchObject({ readAt: null, readOnce: null, listedAt: null })
    const r = await next.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.items).toHaveLength(400)
    expect(next.gets.length).toBeLessThanOrEqual(15)
  })

  it("its own pacing isn't called the trade site asking to slow down", async () => {
    let busy = true
    const s: ReturnType<typeof setup> = setup(makeSite(400), { busy: () => { if (busy && s.gets.length >= 20) s.sync.onTrade('fetch', 200, FULL); return 0 } })
    const r = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    busy = false
    // Every reply was a 200: price checks kept the window full, and the sync gave up on it.
    expect(s.gets.length).toBeLessThan(MAX_FETCHES)
    expect(r.waiting).toBeGreaterThan(0)
    expect(r.error).toEqual({ kind: 'busy', message: 'Paused to leave room for price checks. The rest is read on the next sync.' })
    // Only the usual cooldown, no slow-down time of the site's.
    expect(r.nextSyncAt).toBe(r.readAt! + MANUAL_GAP_MS)
    // Until everything was read once, the file says so; an older file doesn't.
    expect(r.readOnce).toBeNull()
    s.advance(AUTO_EVERY_MS)
    const next = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(next).toMatchObject({ waiting: 0, error: null, readOnce: [] })
  })

  it('a file from before the app kept that, over a stash whose every sync ends paused, still counts as read once', async () => {
    // Priced items are read again every sync: here price checks fill the site's
    // window meanwhile, so it ends paused with nothing new unread.
    let from = Infinity
    const s: ReturnType<typeof setup> = setup({ items: makeSite(400).items.map((i, n) => ({ ...i, sale: 'buyout', price: 1 + n % 50 })) }, { busy: () => { if (s.gets.length >= from) s.sync.onTrade('fetch', 200, FULL); return 0 } })
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    const file = path.join(s.dir, `${LEAGUE}.json`)
    const { readOnce: _, ...old } = JSON.parse(fs.readFileSync(file, 'utf8'))
    expect(old.items).toHaveLength(400)
    fs.writeFileSync(file, JSON.stringify(old))
    s.advance(AUTO_EVERY_MS)
    from = s.gets.length + 5
    const r = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r).toMatchObject({ waiting: 0, error: { kind: 'busy' }, readOnce: [] })
  })

  it('stops when signed out', async () => {
    const out = setup(makeSite(5), { failAt: 1, status: 401 })
    const r = await out.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.error?.kind).toBe('signed-out')
  })

  it('waits while a price check is under way, and gives up after a few minutes of it', async () => {
    let busy = 3
    const waits = setup(makeSite(5), { busy: () => busy-- > 0 ? 4000 : 0 })
    const r = await waits.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.error).toBeNull()
    expect(r.items).toHaveLength(5)
    const always = setup(makeSite(5), { busy: () => 8000 })
    const r2 = await always.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r2.error?.kind).toBe('busy')
    expect(always.posts).toHaveLength(0)
  })

  it("'none' answers from the file without calling the site", async () => {
    const r = await s.sync.read(LEAGUE, ACCOUNT, 'none')
    expect(r.items).toEqual([])
    expect(s.posts).toHaveLength(0)
  })

  it("doesn't show another account's stash", async () => {
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(await s.sync.cache(LEAGUE, 'other#1')).toBeNull()
  })
})

describe('left-out categories', () => {
  it('never searches or reads them and drops their items from the answer (the file keeps them)', async () => {
    let exclude: string[] = []
    const site = makeSite(60)
    // 20 gems besides the 60 accessories.
    for (let i = 0; i < 20; i++) site.items.push({ ...item(`gem${i}`, i), sub: 'gem.activegem' })
    const s = setup(site, { exclude: () => exclude })
    const first = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(first.items.filter(i => i.category === 'gem')).toHaveLength(20)
    expect(first.excluded).toEqual([])
    expect(first.requests.accessory.fetches).toBeGreaterThan(0)
    expect(first.requests.all.searches).toBe(1)

    exclude = ['accessory', 'nonsense']
    // At once: the answer drops them, before any sync.
    const shown = await s.sync.read(LEAGUE, ACCOUNT, 'none')
    expect(shown.excluded).toEqual(['accessory'])
    expect(shown.items).toHaveLength(20)
    expect(shown.items.every(i => i.category === 'gem')).toBe(true)

    s.advance(MANUAL_GAP_MS + 60 * 60 * 1000)
    const before = s.posts.length
    const r = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    const asked = s.posts.slice(before)
    expect(asked.some(b => !b.category)).toBe(false)
    expect(asked.some(b => b.category?.startsWith('accessory'))).toBe(false)
    expect(r.requests.accessory).toBeUndefined()
    expect(r.requests.gem.searches).toBeGreaterThan(0)
    expect(r.listedAt).not.toBeNull()
    expect(r.items.every(i => i.category === 'gem')).toBe(true)
    const file = fs.readdirSync(s.dir).find(f => !f.startsWith('_'))!
    expect((JSON.parse(fs.readFileSync(path.join(s.dir, file), 'utf8')) as { items: Poe2StashItem[] }).items.filter(i => i.category === 'accessory')).toHaveLength(60)
  })
})

describe('rare and magic gear left out (the default)', () => {
  it('searches gear for uniques only, reads no other gear, and still counts the rest', async () => {
    const site = makeSite(60)
    for (let i = 0; i < 20; i++) site.items.push({ ...item(`orb${i}`, i), sub: 'currency', rarity: '' })
    for (let i = 0; i < 5; i++) site.items.push({ ...item(`way${i}`, i), sub: 'map.waystone', rarity: 'normal' })
    const s = setup(site, { exclude: () => ['nonunique'] })
    const r = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    // Every gear search asks for uniques; nothing asks for the whole stash.
    expect(s.posts.some(b => !b.category)).toBe(false)
    const gear = s.posts.filter(b => /^(weapon|armour|accessory|jewel)/.test(b.category ?? ''))
    expect(gear.length).toBeGreaterThan(0)
    expect(gear.every(b => b.rarity === 'unique')).toBe(true)
    const uniques = site.items.filter(i => i.sub.startsWith('accessory') && i.rarity === 'unique').map(i => i.id)
    const fetched = s.gets.flatMap(u => decodeURIComponent(u.split('/fetch/')[1].split('?')[0]).split(','))
    expect(fetched.filter(id => id.startsWith('id')).sort()).toEqual(uniques.sort())
    // Uniques, currency and waystones: counted. Normal waystones aren't gear.
    expect(r.items).toHaveLength(uniques.length + 25)
    expect(r.excluded).toEqual(['nonunique'])
  })

  it('hides rare gear read before at once, and keeps it in the file', async () => {
    let exclude: string[] = []
    const site = makeSite(24)
    const s = setup(site, { exclude: () => exclude })
    expect((await s.sync.read(LEAGUE, ACCOUNT, 'manual')).items).toHaveLength(24)
    exclude = ['nonunique']
    const shown = await s.sync.read(LEAGUE, ACCOUNT, 'none')
    expect(shown.items.map(i => i.frameType)).toEqual(shown.items.map(() => 3))
    expect(shown.items).toHaveLength(site.items.filter(i => i.rarity === 'unique').length)
    s.advance(MANUAL_GAP_MS + 60 * 60 * 1000)
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    const file = fs.readdirSync(s.dir).find(f => !f.startsWith('_'))!
    expect((JSON.parse(fs.readFileSync(path.join(s.dir, file), 'utf8')) as { items: Poe2StashItem[] }).items).toHaveLength(24)
  })

  it('is offered first in the picker and survives cleaning', () => {
    expect(EXCLUSIONS[0]).toBe('nonunique')
    expect(cleanExclusions(['nonunique', 'gem', 'x'])).toEqual(['nonunique', 'gem'])
    expect(startBucket('weapon', ['nonunique'])).toEqual({ category: 'weapon', rarity: 'unique' })
    expect(startBucket('currency', ['nonunique'])).toEqual({ category: 'currency' })
    expect(startBucket('weapon', [])).toEqual({ category: 'weapon' })
  })
})

describe('left-out categories, counted again', () => {
  it('keeps their items in the file, so counting them again reads nothing new', async () => {
    let exclude: string[] = []
    const site = makeSite(30)
    for (let i = 0; i < 20; i++) site.items.push({ ...item(`gem${i}`, i), sub: 'gem.activegem' })
    const s = setup(site, { exclude: () => exclude })
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    exclude = ['gem']
    s.advance(MANUAL_GAP_MS + 60 * 60 * 1000)
    const out = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(out.items.some(i => i.category === 'gem')).toBe(false)
    exclude = []
    const back = await s.sync.read(LEAGUE, ACCOUNT, 'none')
    expect(back.items.filter(i => i.category === 'gem')).toHaveLength(20)
    s.advance(MANUAL_GAP_MS + 60 * 60 * 1000)
    const gets = s.gets.length
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(s.gets.length).toBe(gets)
  })
})

describe("Sync now's 15-minute cooldown (enforced in main)", () => {
  it('turns down Sync now within 15 minutes of the last sync, and says when it is allowed', async () => {
    expect(MANUAL_GAP_MS).toBe(15 * 60 * 1000)
    const s = setup(makeSite(30))
    const first = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(first.nextSyncAt).toBe(first.readAt! + MANUAL_GAP_MS)
    const calls = s.posts.length
    s.advance(14 * 60 * 1000)
    const again = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(s.posts).toHaveLength(calls)
    expect(again.nextSyncAt).toBe(first.readAt! + MANUAL_GAP_MS)
    s.advance(60 * 1000 + 1)
    const later = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(s.posts.length).toBeGreaterThan(calls)
    expect(later.nextSyncAt).toBe(later.readAt! + MANUAL_GAP_MS)
  })

  it('counts an automatic sync too, and a sync from before a restart (the file)', async () => {
    const s = setup(makeSite(30))
    await s.sync.read(LEAGUE, ACCOUNT, 'auto')
    const calls = s.posts.length
    s.advance(5 * 60 * 1000)
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(s.posts).toHaveLength(calls)
    // A new reader (app restart) over the same file still waits.
    const s2 = setup(makeSite(30))
    fs.cpSync(s.dir, s2.dir, { recursive: true })
    s2.advance(5 * 60 * 1000)
    const r = await s2.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(s2.posts).toHaveLength(0)
    expect(r.nextSyncAt).not.toBeNull()
  })

  it('the hourly quiet sync waits its hour over a restart too', async () => {
    const s = setup(makeSite(30))
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    const s2 = setup(makeSite(30))
    fs.cpSync(s.dir, s2.dir, { recursive: true })
    s2.advance(s.now() - s2.now() + 60_000)
    await s2.sync.read(LEAGUE, ACCOUNT, 'auto')
    expect(s2.posts).toHaveLength(0)
    s2.advance(AUTO_EVERY_MS)
    await s2.sync.read(LEAGUE, ACCOUNT, 'auto')
    expect(s2.posts.length).toBeGreaterThan(0)
  })

  it("a sync saved while the PC's clock was a year ahead doesn't stop them all until then", async () => {
    for (const mode of ['auto', 'manual'] as const) {
      const s2 = setup(makeSite(30))
      fs.writeFileSync(path.join(s2.dir, '_last-sync.json'), JSON.stringify({ at: s2.now() + 365 * 24 * 3_600_000, retryAt: 0 }))
      await s2.sync.read(LEAGUE, ACCOUNT, mode)
      expect(s2.posts.length, mode).toBeGreaterThan(0)
    }
  })

  it('holds across leagues: the site counts per account, not per league', async () => {
    const s = setup(makeSite(30))
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    const s2 = setup(makeSite(30))
    fs.cpSync(s.dir, s2.dir, { recursive: true })
    s2.advance(s.now() - s2.now() + 60_000)
    await s2.sync.read('Standard', ACCOUNT, 'manual')
    expect(s2.posts).toHaveLength(0)
  })

  it('auto syncs at most once an hour (counted from the last one starting)', async () => {
    const s = setup(makeSite(30))
    const t0 = s.now()
    await s.sync.read(LEAGUE, ACCOUNT, 'auto')
    const calls = s.posts.length
    s.advance(t0 + AUTO_EVERY_MS - 60_000 - s.now())
    await s.sync.read(LEAGUE, ACCOUNT, 'auto')
    expect(s.posts).toHaveLength(calls)
    s.advance(120_000)
    await s.sync.read(LEAGUE, ACCOUNT, 'auto')
    expect(s.posts.length).toBeGreaterThan(calls)
  })
})

describe('the shared allowance', () => {
  it("reports each of the sync's own replies", async () => {
    const s = setup(makeSite(30))
    const seen: string[] = []
    const cats: Array<string | undefined> = []
    ;(s.sync as unknown as { deps: { report: (k: string, st: number, h: unknown, c?: string) => void } }).deps.report = (k, _st, _h, c) => { seen.push(k); cats.push(c) } // the deps object setup() made
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(seen.filter(k => k === 'search')).toHaveLength(s.posts.length)
    expect(seen.filter(k => k === 'fetch')).toHaveLength(s.gets.length)
    // The first search is over everything; the rest name their item type.
    expect(cats[0]).toBeUndefined()
    expect(cats.slice(1).every(c => c && ['weapon', 'armour', 'accessory', 'gem', 'jewel', 'flask', 'map', 'card', 'sanctum.relic', 'currency'].includes(c))).toBe(true)
  })
})

describe('rate-limit share', () => {
  it("a sync's searches keep to a third of the site's windows", async () => {
    const s = setup(makeSite(250))
    await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    // Search rules: 3 in 5 s, 8 in 10 s, 15 in 60 s: a third is 1, 2, 5.
    for (const t of s.postTimes) {
      expect(s.postTimes.filter(x => x >= t && x < t + 5000)).toHaveLength(1)
      expect(s.postTimes.filter(x => x >= t && x < t + 60_000).length).toBeLessThanOrEqual(5)
    }
  })

  it('uses a third of each window the site announces', () => {
    const lim = new RateLimiter(FETCH_LIMITS)
    let t = 0
    // The site's fetch rules: 12 calls in 4 s per IP.
    const headers = { 'x-rate-limit-rules': 'Ip', 'x-rate-limit-ip': '12:4:60', 'x-rate-limit-ip-state': '0:4:0' }
    lim.update(200, headers, t)
    let made = 0
    for (;;) {
      t += lim.delay(t)
      if (t >= 4000) break
      lim.record(t)
      made++
    }
    expect(made).toBeGreaterThanOrEqual(3)
    expect(made).toBeLessThanOrEqual(4)
    expect(SEARCH_LIMITS.share).toBeCloseTo(1 / 3)
  })
})

describe('mergeItems', () => {
  const item = (id: string, readAt = 1): Poe2StashItem => ({ id, tab: 't', x: 0, y: 0, ask: null, indexed: 0, readAt, name: '', typeLine: 'x', baseType: 'x', frameType: 0, icon: '', stack: 1 } as Poe2StashItem)
  it('keeps old items unless a complete listing left them out', () => {
    const fresh = new Map([['b', item('b', 2)]])
    expect(mergeItems([item('a'), item('b')], fresh, null).map(i => [i.id, i.readAt])).toEqual([['a', 1], ['b', 2]])
    expect(mergeItems([item('a'), item('b')], fresh, new Map([['b', 'q']])).map(i => i.id)).toEqual(['b'])
  })
})

describe('trade traffic (the overlay\'s own trade calls)', () => {
  it('knows trade calls by path, PoE 1 and PoE 2', () => {
    expect(tradeKind('/api/trade2/search/poe2/Standard')).toBe('search')
    expect(tradeKind('/api/trade/fetch/a,b')).toBe('fetch')
    expect(tradeKind('/api/trade2/exchange/poe2/Standard')).toBe('other')
    expect(tradeKind('/character-window/get-stash-items')).toBeNull()
  })

  it('is busy while a price check is in flight and for a moment after', () => {
    let now = 100_000
    const tt = new TradeTraffic(() => now)
    expect(tt.busyFor()).toBe(0)
    tt.started()
    expect(tt.busyFor()).toBeGreaterThan(0)
    now += 1000
    tt.ended('search', 200, {})
    expect(tt.busyFor()).toBeGreaterThan(0)
    now += 60_000
    expect(tt.busyFor()).toBe(0)
  })

  it("a stuck call's late end doesn't forget a newer call under way", () => {
    let now = 100_000
    const tt = new TradeTraffic(() => now)
    const old = tt.started()
    now += 61_000
    tt.started()
    tt.ended('search', 200, {}, old)
    now += 20_000
    // The newer one is still under way.
    expect(tt.busyFor()).toBeGreaterThan(0)
  })

  it("a call that never ends stops counting after a minute, and doesn't hold later ones", () => {
    let now = 100_000
    const tt = new TradeTraffic(() => now)
    tt.started()
    now += 61_000
    expect(tt.busyFor()).toBe(0)
    tt.started()
    now += 1000
    tt.ended('fetch', 200, {})
    now += 9000
    expect(tt.busyFor()).toBe(0)
  })
})

// Pause sync 1 h (the trade allowance card's button, WOKEPOET-942).
describe('pause', () => {
  it('starts no sync while paused, stops one under way, and runs again once over', async () => {
    const s = setup(makeSite(250))
    s.sync.pause(s.now() + 60 * 60_000)
    expect(s.sync.pausedUntil).toBe(s.now() + 60 * 60_000)
    expect(await s.sync.begin(LEAGUE, ACCOUNT, 'manual')).toBeNull()
    expect(s.calls()).toBe(0)
    s.advance(60 * 60_000 + 1)
    expect(s.sync.pausedUntil).toBeNull()
    const r = await s.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.items).toHaveLength(250)
  })

  it('a pause during a sync ends it at its next call with its own message', async () => {
    const s = setup(makeSite(250))
    const run = await s.sync.begin(LEAGUE, ACCOUNT, 'manual')
    s.sync.pause(s.now() + 60 * 60_000)
    const r = await run!.done
    expect(r.error?.message).toMatch(/paused/)
    expect(r.items.length).toBeLessThan(250)
  })

  it('pause(0) resumes at once', async () => {
    const s = setup(makeSite(250))
    s.sync.pause(s.now() + 60 * 60_000)
    s.sync.pause(0)
    expect(s.sync.pausedUntil).toBeNull()
    expect(await s.sync.begin(LEAGUE, ACCOUNT, 'manual')).not.toBeNull()
  })

  it('Resume leaves the off switch as it was', async () => {
    const s = setup(makeSite(250))
    const run = await s.sync.begin(LEAGUE, ACCOUNT, 'manual')
    // Turned off, then paused and resumed: the sync still stops as turned off.
    s.sync.cancel()
    s.sync.pause(s.now() + 60 * 60_000)
    s.sync.pause(0)
    const r = await run!.done
    expect(r.error).toBeTruthy()
    expect(r.error?.message).not.toMatch(/paused/)
    expect(r.items.length).toBeLessThan(250)
  })
})

// The overlay's X-Woke-Trade header (renderer trade-allowance/type-label.ts).
describe('trade call tag', () => {
  it('reads the tool and the item type, and defaults to other tools', () => {
    expect(parseTradeTag('price-check;Rare%20belts')).toEqual({ tool: 'price-check', type: 'Rare belts' })
    expect(parseTradeTag('price-check;%3DThe%20Eternal%20Spark')).toEqual({ tool: 'price-check', type: '=The Eternal Spark' })
    expect(parseTradeTag(undefined)).toEqual({ tool: 'other', type: null })
    expect(parseTradeTag('anything')).toEqual({ tool: 'other', type: null })
    // A broken escape is dropped, not thrown.
    expect(parseTradeTag('price-check;%E0%A4%A')).toEqual({ tool: 'price-check', type: null })
  })

  it('passes the tag to listeners', () => {
    const t = new TradeTraffic(() => 0)
    const seen: unknown[] = []
    t.listen((_k, _s, _h, tag) => seen.push(tag))
    t.ended('fetch', 200, {}, t.started(), { tool: 'price-check', type: 'Skill gems' })
    t.ended('search', 200, {}, t.started())
    expect(seen).toEqual([{ tool: 'price-check', type: 'Skill gems' }, { tool: 'other', type: null }])
  })
})

// Net worth said 87 Divine Orbs for a player holding 40 (22 Dec): every
// spent, merged or moved stack since 17 Dec was still counted, because one
// over-full bucket kept the whole listing from ever ending complete, and a
// stack that changed size under its old id wasn't read again for a day.
describe('spent and changed stacks', () => {
  const orb = (id: string, stack: number, extra: Partial<SiteItem> = {}): SiteItem => ({ id, sub: 'currency', rarity: '', sale: 'unpriced', tab: '$CUR', stack, ...extra })
  const ring = (id: string): SiteItem => ({ id, sub: 'accessory.ring', rarity: 'normal', sale: 'unpriced', tab: 'Rings' })
  const later = (a: ReturnType<typeof setup>, site: Site, ms = 60 * 60 * 1000) => {
    const b = setup(site)
    fs.cpSync(a.dir, b.dir, { recursive: true })
    b.advance(a.now() - b.now() + ms)
    return b
  }
  const fetchedIds = (x: ReturnType<typeof setup>) => x.gets.flatMap(u => decodeURIComponent(u.split('/fetch/')[1].split('?')[0]).split(','))

  it('drops a spent stack while another category is too full to list whole', async () => {
    const site: Site = { items: [...Array.from({ length: 150 }, (_, i) => ring(`ring${i}`)), orb('whet-a', 5), orb('divine', 87), orb('chaos', 275)] }
    const one = setup(site)
    const r1 = await one.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r1.unseen).toBe(50)
    expect(r1.items.filter(i => i.category === 'currency')).toHaveLength(3)
    // The whetstones merged into a new stack, the old id gone.
    site.items = site.items.filter(i => i.id !== 'whet-a')
    site.items.push(orb('whet-b', 23))
    const two = later(one, site)
    const r2 = await two.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r2.items.map(i => i.id)).not.toContain('whet-a')
    expect(r2.items.map(i => i.id)).toContain('whet-b')
    // The rings that couldn't all be listed stay as they were.
    expect(r2.items.filter(i => i.category === 'accessory')).toHaveLength(100)
    expect(r2.listedAt).toBeNull()
  })

  it('reads a stack again when the site indexed it since the last sync (87 Divine Orbs, 47 spent)', async () => {
    const site: Site = { items: [orb('divine', 87), orb('chaos', 275), ...Array.from({ length: 30 }, (_, i) => ring(`ring${i}`))] }
    const one = setup(site)
    await one.sync.read(LEAGUE, ACCOUNT, 'manual')
    const two = later(one, site, 2 * 60 * 60 * 1000)
    site.items[0].stack = 40
    site.items[0].changedAt = two.now() - 30 * 60 * 1000
    const r = await two.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.items.find(i => i.id === 'divine')!.stack).toBe(40)
    // A search for what changed in each category held, the shortest window past the gap.
    expect(two.posts.filter(p => p.indexed).map(p => [p.category, p.indexed])).toEqual([['currency', '3hours'], ['accessory', '3hours']])
    // Only stacks read again: no ring.
    expect(fetchedIds(two).filter(id => id.startsWith('ring'))).toEqual([])
    expect(fetchedIds(two)[0]).toBe('divine')
  })

  it('reads the changed stack first even when 100 others are due before it', async () => {
    const site: Site = { items: Array.from({ length: 160 }, (_, i) => orb(`o${i}`, 2 + (i % 40))) }
    const one = setup(site)
    await one.sync.read(LEAGUE, ACCOUNT, 'manual')
    // o159 was read last of all: the in-turn reads wouldn't reach it this sync.
    const two = later(one, site)
    site.items[159].stack = 1
    site.items[159].changedAt = two.now() - 10 * 60 * 1000
    const r = await two.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(fetchedIds(two)[0]).toBe('o159')
    expect(r.items.find(i => i.id === 'o159')!.stack).toBe(1)
  })

  it('measures the changed window from the last sync that got that far, not a stopped one', async () => {
    const site: Site = { items: [orb('divine', 87), orb('chaos', 275)] }
    const one = setup(site)
    await one.sync.read(LEAGUE, ACCOUNT, 'manual')
    // Four hours on, a sync stops on its first search (the site fails).
    const two = setup(site, { failAt: 1, status: 500 })
    fs.cpSync(one.dir, two.dir, { recursive: true })
    two.advance(one.now() - two.now() + 4 * 60 * 60 * 1000)
    await two.sync.read(LEAGUE, ACCOUNT, 'manual')
    const three = later(two, site, 30 * 60 * 1000)
    await three.sync.read(LEAGUE, ACCOUNT, 'manual')
    // 4.5 hours since the good one: 12hours, not 1hour.
    expect(three.posts.find(p => p.indexed)!.indexed).toBe('12hours')
  })

  it('lists more than 100 currency stacks at one tab-wide price whole', async () => {
    const site: Site = { items: Array.from({ length: 150 }, (_, i) => orb(`p${i}`, 1 + (i % 30), { sale: 'buyout', price: 1 })) }
    const one = setup(site)
    const r1 = await one.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r1.unseen).toBe(0)
    expect(r1.items).toHaveLength(150)
    site.items.shift()
    const two = later(one, site)
    const r2 = await two.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r2.items.map(i => i.id)).not.toContain('p0')
    expect(r2.items).toHaveLength(149)
  })

  it('reads stacks again in turn even when the site gives no new indexed time', async () => {
    const site: Site = { items: Array.from({ length: 150 }, (_, i) => orb(`o${i}`, 2 + (i % 40))) }
    const one = setup(site)
    await one.sync.read(LEAGUE, ACCOUNT, 'manual')
    site.items[149].stack = 1
    const two = later(one, site)
    await two.sync.read(LEAGUE, ACCOUNT, 'manual')
    // STACK_FETCHES a sync, oldest read first: not all 150.
    // Ids are read 10 a fetch per search they came from: up to 100.
    expect(fetchedIds(two).length).toBeGreaterThan(80)
    expect(fetchedIds(two).length).toBeLessThanOrEqual(100)
    const three = later(two, site)
    const r = await three.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.items.find(i => i.id === 'o149')!.stack).toBe(1)
  })

  it('lists more than 100 unpriced currency stacks whole by stack size', async () => {
    const sizes = [1, 1, 2, 3, 4, 6, 8, 12, 15, 25, 40, 60, 120, 1000]
    const site: Site = { items: Array.from({ length: 260 }, (_, i) => orb(`c${i}`, sizes[i % sizes.length])) }
    const one = setup(site)
    const r = await one.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.unseen).toBe(0)
    expect(r.items).toHaveLength(260)
    expect(r.listedAt).not.toBeNull()
    expect(one.posts.some(p => p.stack)).toBe(true)
  })

  it('lists more than 100 unpriced magic tablets whole by item level', async () => {
    const levels = [65, 73, 76, 80, 81, 81, 82, 82]
    const site: Site = { items: Array.from({ length: 190 }, (_, i) => ({ id: `t${i}`, sub: 'map.tablet', rarity: 'magic', sale: 'unpriced', tab: '1', ilvl: levels[i % levels.length] })) }
    const one = setup(site)
    const r = await one.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.unseen).toBe(0)
    expect(r.items).toHaveLength(190)
    expect(r.listedAt).not.toBeNull()
  })

  it('drops nothing of a category whose listing was cut short', async () => {
    const site: Site = { items: [orb('a', 3), orb('b', 4)] }
    const one = setup(site)
    await one.sync.read(LEAGUE, ACCOUNT, 'manual')
    site.items.pop()
    // The first search of the next sync answers 429.
    const two = setup(site, { failAt: 1 })
    fs.cpSync(one.dir, two.dir, { recursive: true })
    two.advance(one.now() - two.now() + 60 * 60 * 1000)
    const r = await two.sync.read(LEAGUE, ACCOUNT, 'manual')
    expect(r.error?.kind).toBe('rate-limited')
    expect(r.items.map(i => i.id).sort()).toEqual(['a', 'b'])
  })
})

describe('last-resort splits and the changed search', () => {
  it('splits currency by stack size and the rest by item level, in whole-number bands', () => {
    const cur = splitBucket({ category: 'currency', sale: 'unpriced' })
    expect(cur.map(b => b.stack)).toEqual([{ min: 1, max: 1 }, { min: 2, max: 4 }, { min: 5, max: 9 }, { min: 10, max: 19 }, { min: 20, max: 49 }, { min: 50, max: 99 }, { min: 100, max: 999 }, { min: 1000 }])
    expect(splitBucket(cur[1]).map(b => b.stack)).toEqual([{ min: 2, max: 3 }, { min: 4, max: 4 }])
    expect(splitBucket(cur[0])).toEqual([])
    const tab = splitBucket({ category: 'map.tablet', sub: true, sale: 'unpriced', rarity: 'magic' })
    expect(tab[0].ilvl).toEqual({ min: 1, max: 64 })
    expect(tab.at(-1)!.ilvl).toEqual({ min: 84, max: 100 })
    // Many buyouts at one price: on to item level.
    expect(splitBucket({ category: 'gem.activegem', sub: true, sale: 'buyout', rarity: 'normal', price: { min: 1, max: 1.01 } })[0].ilvl).toEqual({ min: 1, max: 64 })
    const q = JSON.parse(searchBody('a', { category: 'currency', sale: 'unpriced', stack: { min: 2, max: 4 } })) as any
    expect(q.query.filters.misc_filters.filters.stack_size).toEqual({ min: 2, max: 4 })
    const t = JSON.parse(searchBody('a', { category: 'map.tablet', ilvl: { min: 80, max: 81 } })) as any
    expect(t.query.filters.type_filters.filters.ilvl).toEqual({ min: 80, max: 81 })
    expect((JSON.parse(searchBody('a', { indexed: '3hours' })) as any).query.filters.trade_filters.filters.indexed).toEqual({ option: '3hours' })
  })

  it('picks the shortest indexed window past the gap and the site lag', () => {
    expect(changedWindow(30 * 60 * 1000)).toBe('1hour')
    expect(changedWindow(50 * 60 * 1000)).toBe('3hours')
    expect(changedWindow(2 * 24 * 3600e3)).toBe('3days')
    expect(changedWindow(90 * 24 * 3600e3)).toBeNull()
  })
})
