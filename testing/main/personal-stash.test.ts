// The stash reader (main/src/woke/personal): silent until the player signs in,
// on and off at runtime, the rate limiter, the reply parser and a whole read against
// fixtures. No live calls.
import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest'
import fs from 'fs'
import os from 'os'
import path from 'path'
import { net } from 'electron'
import { initPersonal, personalFlagOn, PERSONAL_FLAG, READER_OPS } from '../../main/src/woke/personal'
import { setActiveGame } from '../../main/src/woke/game'
import type { PersonalPrefs } from '../../main/src/woke/personal'
import { RateLimiter, parseRateHeaders, parseRetryAfter } from '../../main/src/woke/personal/rate-limit'
import { entersHideout, parseStashReply, StashApiError } from '../../main/src/woke/personal/stash-parse'
import { StashReader, readCache, AUTO_TABS } from '../../main/src/woke/personal/stash-reader'
import type { HttpReply, ReaderStatus } from '../../main/src/woke/personal/stash-reader'

const fixture = (name: string) => fs.readFileSync(path.join(__dirname, '..', 'fixtures', 'stash', name), 'utf8')

function fakeContext (prefs: PersonalPrefs = { experimental: false, stashReader: false }) {
  const handlers = new Map<string, unknown>()
  const ops: string[] = []
  const gameLog = { onLines: null as ((lines: string[]) => void) | null }
  let signOuts = 0
  return {
    ops,
    handlers,
    gameLog,
    prefs,
    signOuts: () => signOuts,
    ctx: {
      register: (op: string, h: unknown) => { ops.push(op); handlers.set(op, h) },
      unregister: (op: string) => { handlers.delete(op) },
      broadcast: () => {},
      logger: { write: () => {} } as never,
      gameLog,
      prefs: { get: () => ({ ...prefs }), set: (patch: Partial<PersonalPrefs>) => { Object.assign(prefs, patch) } },
      signOut: async () => { signOuts++ }
    }
  }
}

afterEach(() => { setActiveGame('poe1') })
beforeEach(() => {
  process.env.WOKE_FAKE_USER_DATA = fs.mkdtempSync(path.join(os.tmpdir(), 'woke-personal-'))
})

describe('stash reader gate', () => {
  it('registers nothing and leaves the game log alone for a player who turned it off', () => {
    const { ops, gameLog, ctx } = fakeContext()
    expect(personalFlagOn()).toBe(false)
    const control = initPersonal(ctx)
    expect(control.state()).toEqual({ on: false, forced: false, unlocked: false, signedIn: false })
    expect(ops).toEqual([])
    expect(gameLog.onLines).toBeNull()
  })

  it('unlocked but not turned on is still nothing', () => {
    const { ops, gameLog, ctx } = fakeContext({ experimental: true, stashReader: false })
    expect(initPersonal(ctx).state()).toEqual({ on: false, forced: false, unlocked: true, signedIn: false })
    expect(ops).toEqual([])
    expect(gameLog.onLines).toBeNull()
  })

  it('a folder named personal.flag is not the flag', () => {
    fs.mkdirSync(path.join(process.env.WOKE_FAKE_USER_DATA!, PERSONAL_FLAG))
    expect(personalFlagOn()).toBe(false)
  })

  it('turns on with the flag, and the switch cannot turn it off', async () => {
    fs.writeFileSync(path.join(process.env.WOKE_FAKE_USER_DATA!, PERSONAL_FLAG), '')
    const { handlers, gameLog, ctx, signOuts } = fakeContext()
    const control = initPersonal(ctx)
    expect(control.state()).toEqual({ on: true, forced: true, unlocked: true, signedIn: true })
    expect([...handlers.keys()].sort()).toEqual([...READER_OPS].sort())
    expect(gameLog.onLines).toBeTypeOf('function')
    expect(await control.setOn(false)).toMatchObject({ on: true, forced: true })
    expect(await control.setUnlocked(false)).toMatchObject({ on: true })
    expect(handlers.size).toBe(READER_OPS.length)
    expect(signOuts()).toBe(0)
  })

  it('starts on when the player turned it on last time', () => {
    const { handlers, gameLog, ctx } = fakeContext({ experimental: true, stashReader: true })
    expect(initPersonal(ctx).state().on).toBe(true)
    expect(handlers.has('stash-reader-read')).toBe(true)
    expect(gameLog.onLines).toBeTypeOf('function')
  })

  it('a stashReader pref starts it without the experimental unlock', () => {
    const { handlers, ctx } = fakeContext({ experimental: false, stashReader: true })
    expect(initPersonal(ctx).state()).toEqual({ on: true, forced: false, unlocked: false, signedIn: false })
    expect(handlers.has('stash-reader-read')).toBe(true)
  })

  // The Account name setting is what reads fall back on without a sign-in.
  for (const game of ['poe1', 'poe2'] as const) {
    it(`${game}: on but never signed in, no op or log line reaches the site`, async () => {
      setActiveGame(game)
      const request = vi.spyOn(net, 'request')
      const { handlers, gameLog, ctx } = fakeContext({ experimental: false, stashReader: true, poe2StashSync: true })
      const control = initPersonal(ctx)
      const op = async (name: string, args: unknown = null) => await (handlers.get(name) as (a: unknown) => Promise<unknown>)(args)
      await op('stash-reader-config', { league: 'Mercenaries', accountName: 'Guy#1234' })
      await op('stash-tab-choice', { league: 'Mercenaries', template: 'league', ids: [] })
      await op('character-sync', { character: 'Someone', auto: true })
      expect(await op('stash-auth-status', { verify: true })).toEqual({ signedIn: false, account: null })
      // No "signed out, sign in again" for someone who never signed in.
      expect(await op('stash-reader-read')).toMatchObject({ error: null, running: false })
      expect(await op('stash-tab-list')).toHaveProperty('error')
      expect(await op('worn-items', { character: 'Someone' })).toHaveProperty('error')
      await op('character-sync', { read: 'now' })
      expect(await op('trade-history', { league: 'Mercenaries', read: 'manual' })).toMatchObject({ error: null })
      await op('poe2-stash', { league: 'Mercenaries', read: 'manual' })
      const hideout = ['2026/12/23 10:00:00 1 a [DEBUG Client 1] Generating level 60 area "HideoutLuxurious" with seed 1']
      gameLog.onLines!(hideout)
      await new Promise(resolve => setTimeout(resolve, 50))
      expect(request).not.toHaveBeenCalled()
      expect(control.state().signedIn).toBe(false)

      // The same read once signed in does ask.
      await control.setOn(false)
      const signed = fakeContext({ experimental: false, stashReader: true, stashSignedIn: true })
      initPersonal(signed.ctx)
      const signedOp = async (name: string, args: unknown) => await (signed.handlers.get(name) as (a: unknown) => Promise<unknown>)(args)
      await signedOp('stash-reader-config', { league: 'Mercenaries', accountName: 'Guy#1234' })
      await signedOp('stash-tab-choice', { league: 'Mercenaries', template: 'league', ids: [] })
      signed.gameLog.onLines!(hideout)
      await vi.waitFor(() => { expect(request).toHaveBeenCalled() })
      request.mockRestore()
    })
  }

  it('signing out, or turning it off, makes it silent again', async () => {
    const { handlers, prefs, ctx } = fakeContext({ experimental: false, stashReader: true, stashSignedIn: true })
    const control = initPersonal(ctx)
    expect(control.state().signedIn).toBe(true)
    await (handlers.get('stash-sign-out') as (a: unknown) => Promise<unknown>)(null)
    expect(prefs.stashSignedIn).toBe(false)
    expect(control.state()).toMatchObject({ on: true, signedIn: false })
    prefs.stashSignedIn = true
    await control.setOn(false)
    expect(prefs.stashSignedIn).toBe(false)
  })

  it('closing the sign-in window without a login leaves you signed out, even when the site is down', async () => {
    const request = vi.spyOn(net, 'request').mockImplementation((() => {
      const on = new Map<string, (x: unknown) => void>()
      return {
        on: (e: string, fn: (x: unknown) => void) => { on.set(e, fn) },
        end: () => { on.get('response')?.({ statusCode: 503, headers: {}, on: (e: string, fn: () => void) => { if (e === 'end') fn() } }) },
        abort () {},
        write () {}
      }
    }) as never)
    const { handlers, prefs, ctx } = fakeContext({ experimental: false, stashReader: true })
    const control = initPersonal(ctx)
    const signIn = handlers.get('stash-sign-in') as (a: unknown) => Promise<unknown>
    // Asked twice, from Settings and from Net worth: one window answers both.
    expect(await Promise.all([signIn(null), signIn(null)])).toEqual([{ signedIn: false, account: null }, { signedIn: false, account: null }])
    expect(request).toHaveBeenCalled()
    expect(prefs.stashSignedIn).not.toBe(true)
    expect(control.state().signedIn).toBe(false)
    request.mockRestore()
  })

  it('a login check still on its way does not undo a sign-out', async () => {
    let answer: ((r: unknown) => void) | null = null
    const request = vi.spyOn(net, 'request').mockImplementation((() => {
      const on = new Map<string, (x: unknown) => void>()
      answer = () => {
        const res = { statusCode: 200, headers: {}, on: (e: string, fn: (x?: unknown) => void) => {
          if (e === 'data') fn(Buffer.from('<title>View Profile - Path of Exile - Tester#1234</title>'))
          if (e === 'end') fn()
        } }
        on.get('response')?.(res)
      }
      return { on: (e: string, fn: (x: unknown) => void) => { on.set(e, fn) }, end () {}, abort () {}, write () {} }
    }) as never)
    const { handlers, prefs, ctx } = fakeContext({ experimental: false, stashReader: true, stashSignedIn: true })
    initPersonal(ctx)
    const op = async (name: string, args: unknown = null) => await (handlers.get(name) as (a: unknown) => Promise<unknown>)(args)
    const check = op('stash-auth-status', { verify: true })
    await vi.waitFor(() => { expect(answer).not.toBeNull() })
    await op('stash-sign-out')
    answer!(null)
    expect(await check).toEqual({ signedIn: false, account: null })
    expect(await op('stash-auth-status')).toEqual({ signedIn: false, account: null })
    expect(prefs.stashSignedIn).toBe(false)
    request.mockRestore()
  })

  it('never takes the OCR stash read op name', () => {
    expect(READER_OPS).not.toContain('stash-read')
    expect(READER_OPS).not.toContain('stash-watch-stop')
  })
})

describe('stash reader on and off at runtime', () => {
  it('turning on registers the reader and hooks the game log; off removes both and signs out', async () => {
    const { handlers, gameLog, prefs, ctx, signOuts } = fakeContext()
    const control = initPersonal(ctx)
    expect(await control.setUnlocked(true)).toEqual({ on: false, forced: false, unlocked: true, signedIn: false })
    expect(prefs.experimental).toBe(true)
    expect(handlers.size).toBe(0)

    expect(await control.setOn(true)).toEqual({ on: true, forced: false, unlocked: true, signedIn: false })
    expect(prefs.stashReader).toBe(true)
    expect([...handlers.keys()].sort()).toEqual([...READER_OPS].sort())
    expect(gameLog.onLines).toBeTypeOf('function')

    expect(await control.setOn(false)).toEqual({ on: false, forced: false, unlocked: true, signedIn: false })
    expect(prefs.stashReader).toBe(false)
    expect(handlers.size).toBe(0)
    expect(gameLog.onLines).toBeNull()
    expect(signOuts()).toBe(1)

    // And back on again.
    await control.setOn(true)
    expect(handlers.size).toBe(READER_OPS.length)
  })

  it('off leaves a game log hook it did not set alone', async () => {
    const { gameLog, ctx } = fakeContext({ experimental: true, stashReader: true })
    const control = initPersonal(ctx)
    const other = () => {}
    gameLog.onLines = other
    await control.setOn(false)
    expect(gameLog.onLines).toBe(other)
  })

  it('turns on while experimental settings are hidden', async () => {
    const { handlers, prefs, ctx } = fakeContext()
    const control = initPersonal(ctx)
    expect(await control.setOn(true)).toEqual({ on: true, forced: false, unlocked: false, signedIn: false })
    expect(prefs).toMatchObject({ experimental: false, stashReader: true })
    expect(handlers.size).toBe(READER_OPS.length)
  })

  it('hiding experimental settings leaves the reader on', async () => {
    const { handlers, prefs, ctx, signOuts } = fakeContext({ experimental: true, stashReader: true })
    const control = initPersonal(ctx)
    expect(await control.setUnlocked(false)).toEqual({ on: true, forced: false, unlocked: false, signedIn: false })
    expect(prefs).toMatchObject({ experimental: false, stashReader: true })
    expect(handlers.size).toBe(READER_OPS.length)
    expect(signOuts()).toBe(0)
  })

  it('switches apply in order', async () => {
    const { handlers, ctx } = fakeContext({ experimental: true, stashReader: false })
    const control = initPersonal(ctx)
    const results = await Promise.all([control.setOn(true), control.setOn(false), control.setOn(true)])
    expect(results.map(r => r.on)).toEqual([true, false, true])
    expect(handlers.size).toBe(READER_OPS.length)
  })

  it('a reader turned off makes no more calls', async () => {
    let calls = 0
    const reader = new StashReader({
      fetch: async () => { calls++; return { status: 200, headers: {}, body: '{"accountName":"x"}' } },
      now: () => 0,
      sleep: async () => {},
      onStatus: () => {}
    })
    await reader.setLeague('Standard')
    reader.stop()
    const s = await reader.read('manual')
    expect(calls).toBe(0)
    expect(s.running).toBe(false)
  })
})

describe('rate limit headers', () => {
  const headers = {
    'X-Rate-Limit-Rules': 'Account,Ip',
    'X-Rate-Limit-Account': '45:60:60,240:240:900',
    'X-Rate-Limit-Account-State': '3:60:0,10:240:0',
    'x-rate-limit-ip': '60:60:120',
    'x-rate-limit-ip-state': '1:60:0'
  }

  it('reads rules, windows and state', () => {
    const rules = parseRateHeaders(headers)
    expect(rules.map(r => r.name)).toEqual(['Account', 'Ip'])
    expect(rules[0].windows).toEqual([{ max: 45, period: 60, penalty: 60 }, { max: 240, period: 240, penalty: 900 }])
    expect(rules[0].state[1]).toEqual({ hits: 10, period: 240, active: 0 })
  })

  it('reads Retry-After as seconds or a date', () => {
    expect(parseRetryAfter('30', 1000)).toBe(31_000)
    expect(parseRetryAfter('nonsense', 0)).toBeNull()
    expect(parseRetryAfter(undefined, 0)).toBeNull()
  })
})

describe('RateLimiter', () => {
  it('spaces calls by the short window, using only part of it', () => {
    const rl = new RateLimiter({ minGapMs: 1000, share: 0.5, assumed: [{ max: 10, period: 10, penalty: 10 }] })
    expect(rl.delay(0)).toBe(0)
    rl.record(0)
    // 10 per 10 s at half share: one call every 2 s.
    expect(rl.delay(500)).toBe(1500)
    expect(rl.delay(2000)).toBe(0)
  })

  it('waits for the window to free once its share is used', () => {
    const rl = new RateLimiter({ minGapMs: 0, share: 1, assumed: [{ max: 3, period: 600, penalty: 60 }] })
    rl.record(0); rl.record(1000); rl.record(2000)
    // Long window: no pacing, but full until the first call drops out.
    expect(rl.delay(3000)).toBe(597_000)
  })

  it('counts hits the server reports that we did not make', () => {
    const rl = new RateLimiter({ minGapMs: 0, share: 1, assumed: [] })
    rl.update(200, { 'x-rate-limit-rules': 'Account', 'x-rate-limit-account': '5:300:60', 'x-rate-limit-account-state': '5:300:0' }, 10_000)
    expect(rl.delay(10_000)).toBe(300_000)
  })

  it('honours a penalty in the state and Retry-After on 429', () => {
    const rl = new RateLimiter()
    rl.update(200, { 'x-rate-limit-rules': 'Account', 'x-rate-limit-account': '45:60:60', 'x-rate-limit-account-state': '46:60:42' }, 0)
    expect(rl.delay(0)).toBe(42_000)
    const rl2 = new RateLimiter()
    rl2.update(429, { 'retry-after': '120' }, 0)
    expect(rl2.delay(1000)).toBe(119_000)
  })
})

describe('stash reply parser', () => {
  it('reads tabs and currency', () => {
    const r = parseStashReply(fixture('tab-list.json'))
    expect(r.tabs!.map(t => [t.index, t.name, t.colour])).toEqual([[0, 'Currency', '#7c5436'], [1, 'Dump', '#000000'], [2, 'Old (Remove-only)', '#ffffff']])
    expect(r.items).toEqual([
      { name: '', typeLine: 'Divine Orb', baseType: 'Divine Orb', frame: 5, stack: 12, icon: 'https://web.poecdn.com/divine.png' },
      { name: '', typeLine: 'Chaos Orb', baseType: 'Chaos Orb', frame: 5, stack: 340, icon: 'https://web.poecdn.com/chaos.png' }
    ])
  })

  it('reads gear, gems, maps and cards, and skips broken items', () => {
    const r = parseStashReply(fixture('tab-dump.json'))
    expect(r.tabs).toBeNull()
    expect(r.items).toHaveLength(5)
    const [hh, gem, body, map, card] = r.items
    expect(hh.name).toBe('Headhunter')
    expect(hh.mods).toHaveLength(3)
    expect(gem).toMatchObject({ gemLevel: 5, quality: 20, corrupted: true, frame: 4 })
    expect(body).toMatchObject({ links: 3, frame: 2 })
    expect(body.mods).toEqual(['+90 to maximum Life', '+20% to Fire Resistance'])
    expect(map.mapTier).toBe(16)
    expect(card).toMatchObject({ typeLine: 'The Apothecary', stack: 3, frame: 6 })
  })

  it('turns an error reply into an error', () => {
    expect(() => parseStashReply('{"error":{"code":6,"message":"Forbidden"}}')).toThrow(StashApiError)
    expect(() => parseStashReply('<html>')).toThrow(StashApiError)
  })

  it('spots entering a hideout', () => {
    expect(entersHideout(['2026/11/12 10:00:00 1 2 [DEBUG Client 1] Generating level 1 area "HideoutCelestial" with seed 1'])).toBe(true)
    expect(entersHideout(['2026/11/12 10:00:00 1 2 [DEBUG Client 1] Generating level 83 area "MapWorldsStrand" with seed 1'])).toBe(false)
  })
})

describe('StashReader', () => {
  const RATE = { 'x-rate-limit-rules': 'Account', 'x-rate-limit-account': '45:60:60', 'x-rate-limit-account-state': '1:60:0' }

  function makeReader (answer: (url: URL) => HttpReply) {
    let clock = 1_000_000
    const calls: URL[] = []
    const statuses: ReaderStatus[] = []
    const reader = new StashReader({
      fetch: async (url) => { const u = new URL(url); calls.push(u); return answer(u) },
      now: () => clock,
      sleep: async (ms) => { clock += ms },
      onStatus: (s) => { statuses.push(s) }
    })
    return { reader, calls, statuses, advance: (ms: number) => { clock += ms } }
  }

  const normal = (u: URL): HttpReply => {
    if (u.pathname.endsWith('/my-account')) return { status: 200, headers: {}, body: PROFILE }
    const tab = Number(u.searchParams.get('tabIndex'))
    return { status: 200, headers: RATE, body: tab === 0 ? fixture('tab-list.json') : fixture('tab-dump.json') }
  }

  it('reads every tab (remove-only ones aside) and caches them', async () => {
    const { reader, calls } = makeReader(normal)
    await reader.setLeague('Mercenaries')
    const s = await reader.read('manual')
    expect(s.error).toBeNull()
    const stash = calls.filter(u => u.pathname.endsWith('get-stash-items'))
    expect(stash.map(u => u.searchParams.get('tabIndex'))).toEqual(['0', '1'])
    expect(stash[0].searchParams.get('accountName')).toBe('Guy#1234')
    expect(stash[0].searchParams.get('tabs')).toBe('1')
    const cache = await readCache('Mercenaries')
    expect(cache!.tabs.map(t => t.items.length)).toEqual([2, 5])
  })

  it.each(['poe1', 'poe2'] as const)("never saves over a stash file it can't read right now (%s)", async (game) => {
    setActiveGame(game)
    let limited = false
    const { reader, advance } = makeReader((u) => limited && u.searchParams.get('tabIndex') === '1' ? { status: 429, headers: { 'retry-after': '900' }, body: '' } : normal(u))
    await reader.setLeague('Mercenaries')
    await reader.read('manual')
    advance(3_600_000)
    limited = true
    const real = fs.promises.readFile
    const spy = vi.spyOn(fs.promises, 'readFile').mockImplementation(async (...a: Parameters<typeof real>) => {
      if (String(a[0]).endsWith('Mercenaries.json')) throw Object.assign(new Error('EBUSY'), { code: 'EBUSY' })
      return await real(...a)
    })
    const s = await reader.read('manual')
    spy.mockRestore()
    expect((await readCache('Mercenaries'))!.tabs.map(t => t.items.length)).toEqual([2, 5])
    expect(s.error).toEqual({ kind: 'failed', message: "Couldn't read your saved stash. Try again in a moment." })
  })

  it('in Standard, leaves remove-only tabs out of the read and the cache', async () => {
    const { reader, calls } = makeReader(normal)
    await reader.setLeague('Standard')
    const s = await reader.read('manual')
    expect(s.error).toBeNull()
    expect(s.skipped).toBe(1)
    const stash = calls.filter(u => u.pathname.endsWith('get-stash-items'))
    expect(stash.map(u => u.searchParams.get('tabIndex'))).toEqual(['0', '1'])
    const cache = await readCache('Standard')
    expect(cache!.tabs.map(t => t.name)).toEqual(['Currency', 'Dump'])
    expect(cache!.skipped).toBe(1)
    // Known again after a restart.
    const again = makeReader(normal).reader
    await again.setLeague('Standard')
    expect(again.current.skipped).toBe(1)
  })

  it('in Standard, a remove-only tab 0 brings no items', async () => {
    const list = JSON.parse(fixture('tab-list.json')) as { tabs: Array<{ n: string, i: number }> }
    list.tabs[0].n = '~b/o 2 chaos (Remove-only)'
    const { reader, calls } = makeReader((u) => {
      if (u.pathname.endsWith('/my-account')) return { status: 200, headers: {}, body: PROFILE }
      const tab = Number(u.searchParams.get('tabIndex'))
      return { status: 200, headers: RATE, body: tab === 0 ? JSON.stringify(list) : fixture('tab-dump.json') }
    })
    await reader.setLeague('Standard')
    const s = await reader.read('manual')
    expect(s.skipped).toBe(2)
    expect(calls.filter(u => u.pathname.endsWith('get-stash-items')).map(u => u.searchParams.get('tabIndex'))).toEqual(['0', '1'])
    const cache = await readCache('Standard')
    expect(cache!.tabs.map(t => [t.name, t.items.length])).toEqual([['Dump', 5]])
  })

  it('every league leaves remove-only tabs out', async () => {
    const { reader } = makeReader(normal)
    await reader.setLeague('Mercenaries')
    expect((await reader.read('manual')).skipped).toBe(1)
  })

  it('stops when signed out', async () => {
    const { reader, calls } = makeReader((u) => u.pathname.endsWith('/my-account')
      ? { status: 200, headers: {}, body: PROFILE }
      : { status: 403, headers: RATE, body: '' })
    await reader.setLeague('Mercenaries')
    const s = await reader.read('manual')
    expect(s.error?.kind).toBe('signed-out')
    expect(s.account).toBeNull()
    expect(calls.filter(u => u.pathname.endsWith('get-stash-items'))).toHaveLength(1)
  })

  it('stops on 429 and keeps what it read', async () => {
    const { reader } = makeReader((u) => {
      if (u.searchParams.get('tabIndex') === '1') return { status: 429, headers: { ...RATE, 'retry-after': '300' }, body: '' }
      return normal(u)
    })
    await reader.setLeague('Mercenaries')
    const s = await reader.read('manual')
    expect(s.error?.kind).toBe('rate-limited')
    expect(s.error?.retryAt).toBeGreaterThan(0)
    expect(s.waiting).toBe(1)
    const cache = await readCache('Mercenaries')
    expect(cache!.tabs.map(t => t.readAt != null)).toEqual([true, false])
  })

  it('quiet reads skip remove-only tabs already read, and wait 10 minutes', async () => {
    const { reader, calls, advance } = makeReader(normal)
    await reader.setLeague('Mercenaries')
    await reader.read('manual')
    calls.length = 0
    expect(reader.readIfDue()).toBeNull()
    advance(11 * 60 * 1000)
    await reader.readIfDue()
    const stash = calls.filter(u => u.pathname.endsWith('get-stash-items'))
    expect(stash.map(u => u.searchParams.get('tabIndex'))).toEqual(['0', '1'])
    expect(AUTO_TABS).toBeGreaterThan(2)
  })
})

describe('StashReader quiet reads after a failure', () => {
  it('does not retry at every hideout', async () => {
    let clock = 5_000_000
    let calls = 0
    const reader = new StashReader({
      fetch: async () => { calls++; return { status: 500, headers: {}, body: '' } },
      now: () => clock,
      sleep: async (ms) => { clock += ms },
      onStatus: () => {}
    })
    reader.account = 'Guy#1234'
    await reader.setLeague('Mercenaries')
    await reader.readIfDue()
    expect(calls).toBe(1)
    clock += 60_000
    expect(reader.readIfDue()).toBeNull()
    clock += 10 * 60_000
    await reader.readIfDue()
    expect(calls).toBe(2)
  })
})

// What pathofexile.com/my-account sends when signed in (cut down).
const PROFILE = '<!DOCTYPE html><html lang="en">\n<head>\n<title>View Profile - Path of Exile - Guy#1234</title>' +
  '<meta property="og:title" content="View Profile - Path of Exile - Guy#1234"></head><body>' +
  '<span class="profile-link"><a href="/account/view-profile/Guy-1234">Guy#1234</a></span></body></html>'

describe('account name', () => {
  it('reads it from the account page, since get-account-name is gone', async () => {
    const { fetchAccountName } = await import('../../main/src/woke/personal/stash-reader')
    const asked: string[] = []
    const name = await fetchAccountName(async (url) => {
      asked.push(new URL(url).pathname)
      return { status: 200, headers: {}, body: PROFILE }
    })
    expect(name).toBe('Guy#1234')
    expect(asked).toEqual(['/my-account'])
  })

  it('signed out: the account page redirects to the login', async () => {
    const { fetchAccountName } = await import('../../main/src/woke/personal/stash-reader')
    expect(await fetchAccountName(async () => ({ status: 302, headers: { location: '/login' }, body: '' }))).toBeNull()
  })

  it('a page it does not know (the old 404, a login form) is no answer, not a name', async () => {
    const { fetchAccountName } = await import('../../main/src/woke/personal/stash-reader')
    expect(await fetchAccountName(async () => ({ status: 404, headers: {}, body: '<!DOCTYPE html><title>Path of Exile</title>' }))).toBeUndefined()
    expect(await fetchAccountName(async () => ({ status: 200, headers: {}, body: '<title>Login - Path of Exile</title>' }))).toBeUndefined()
  })

  it('reads the title, the og:title, and decodes entities', async () => {
    const { profileName } = await import('../../main/src/woke/personal/stash-reader')
    expect(profileName('<title>\n View Profile - Path of Exile - a&amp;b#1 \n</title>')).toBe('a&b#1')
    expect(profileName('<meta property="og:title" content="View Profile - Path of Exile - x_y#77">')).toBe('x_y#77')
    expect(profileName('<title>Path of Exile</title>')).toBeNull()
  })
})

describe('review fixes', () => {
  const ok = { status: 200, headers: {}, body: PROFILE }

  it('a busy or Cloudflare answer is not a sign-out', async () => {
    const { fetchAccountName } = await import('../../main/src/woke/personal/stash-reader')
    expect(await fetchAccountName(async () => ({ status: 503, headers: {}, body: '' }))).toBeUndefined()
    expect(await fetchAccountName(async () => ({ status: 403, headers: {}, body: '<html>cf</html>' }))).toBeUndefined()
    expect(await fetchAccountName(async () => ({ status: 401, headers: {}, body: '' }))).toBeNull()
    expect(await fetchAccountName(async () => ok)).toBe('Guy#1234')
  })

  it('a league switch mid-read keeps the old run out of the new league', async () => {
    let clock = 9_000_000
    let switchNow: (() => Promise<void>) | null = null
    const reader: StashReader = new StashReader({
      fetch: async (url) => {
        const u = new URL(url)
        if (u.pathname.endsWith('/my-account')) return ok
        if (u.searchParams.get('tabIndex') === '1' && switchNow) { const f = switchNow; switchNow = null; await f() }
        return { status: 200, headers: {}, body: u.searchParams.get('tabIndex') === '0' ? fixture('tab-list.json') : fixture('tab-dump.json') }
      },
      now: () => clock,
      sleep: async (ms) => { clock += ms },
      onStatus: () => {}
    })
    await reader.setLeague('Mercenaries')
    switchNow = async () => { await reader.setLeague('Standard') }
    const s = await reader.read('manual')
    expect(s.league).toBe('Standard')
    expect(s.lastReadAt).toBeNull()
    expect(s.running).toBe(false)
  })

  it('a sign-out during a read stays', async () => {
    let clock = 9_000_000
    const reader: StashReader = new StashReader({
      fetch: async (url) => {
        const u = new URL(url)
        if (u.searchParams.get('tabIndex') === '1') reader.signedOut()
        return { status: 200, headers: {}, body: u.searchParams.get('tabIndex') === '0' ? fixture('tab-list.json') : fixture('tab-dump.json') }
      },
      now: () => clock,
      sleep: async (ms) => { clock += ms },
      onStatus: () => {}
    })
    reader.account = 'Guy#1234'
    await reader.setLeague('Mercenaries')
    const s = await reader.read('manual')
    expect(s.error?.kind).toBe('signed-out')
  })
})

describe('PoE 2 stash sync ops', () => {
  it('poe2-sync-exclusions reads, sets all, and sets or clears one type', async () => {
    const { handlers, ctx, prefs } = fakeContext({ experimental: false, stashReader: true })
    const control = initPersonal(ctx)
    const op = handlers.get('poe2-sync-exclusions') as (a: unknown) => Promise<{ excluded: string[], options: Array<{ key: string, label: string }> }>
    const first = await op({})
    expect(first.excluded).toEqual([])
    expect(first.options.find(o => o.key === 'gem')?.label).toBe('Gems')
    expect((await op({ category: 'gem', excluded: true })).excluded).toEqual(['gem'])
    expect((await op({ category: 'currency', excluded: true })).excluded).toEqual(['gem', 'currency'])
    // Twice is once; unknown types are ignored.
    expect((await op({ category: 'gem', excluded: true })).excluded).toEqual(['currency', 'gem'])
    expect((await op({ category: 'nope', excluded: true })).excluded).toEqual(['currency', 'gem'])
    expect((await op({ category: 'gem', excluded: false })).excluded).toEqual(['currency'])
    expect((await op({ exclude: ['map', 'bad'] })).excluded).toEqual(['map'])
    expect(prefs.poe2StashExclude).toEqual(['map'])
    await control.setOn(false)
  })
})
