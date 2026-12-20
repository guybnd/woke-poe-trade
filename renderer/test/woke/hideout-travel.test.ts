import { describe, it, expect, vi, beforeEach } from 'vitest'

const proxy = vi.fn()
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: (...a: unknown[]) => proxy(...a) } }))
vi.mock('@/web/price-check/trade/common', () => ({ getTradeEndpoint: () => 'www.pathofexile.com' }))
const hostRequest = vi.fn()
vi.mock('@/web/woke/shared/host', () => ({ hostRequest: (...a: unknown[]) => hostRequest(...a) }))

const { tokenExpiry, tokenExpired, readReply, travelToHideout, travelStates, travelState, travelNeedsSignIn, travelSignIn, signInForTravel, travelDoor, nextDoorChange, TICK_MS } = await import('@/web/woke/hideout-travel/travel')

// A same-shape stand-in for the site's JWT: only the payload is read.
function fakeToken (payload: object): string {
  const b64u = (o: object) => btoa(JSON.stringify(o)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '')
  return `${b64u({ alg: 'HS256' })}.${b64u(payload)}.sig`
}
const fresh = () => fakeToken({ exp: Math.floor(Date.now() / 1000) + 240 })
const json = (body: unknown, status = 200, headers: Record<string, string> = {}) =>
  new Response(JSON.stringify(body), { status, headers })

beforeEach(() => {
  proxy.mockReset()
  travelStates.clear()
})

describe('token expiry', () => {
  it('reads exp from the payload', () => {
    expect(tokenExpiry(fakeToken({ exp: 1700000000 }))).toBe(1700000000 * 1000)
  })
  it('is null for a token it cannot read', () => {
    expect(tokenExpiry('nope')).toBeNull()
    expect(tokenExpiry('a.%%%.c')).toBeNull()
    expect(tokenExpiry(fakeToken({ iat: 1 }))).toBeNull()
  })
  it('counts a token inside the margin as expired', () => {
    const exp = 1700000000
    expect(tokenExpired(fakeToken({ exp }), exp * 1000 - 20_000)).toBe(false)
    expect(tokenExpired(fakeToken({ exp }), exp * 1000 - 5_000)).toBe(true)
  })
  it('lets the site decide on an unreadable token', () => {
    expect(tokenExpired('nope')).toBe(false)
  })
})

describe('readReply', () => {
  it('maps the site answers', () => {
    expect(readReply(200, { success: true }, null, 1000)).toEqual({ kind: 'travelling', at: 1000 })
    expect(readReply(200, { success: false }, null)).toEqual({ kind: 'in-demand' })
    expect(readReply(200, { error: { code: 2, message: 'Resource not found' } }, null)).toEqual({ kind: 'failed', reason: 'Resource not found' })
    expect(readReply(400, { error: { code: 2 } }, null)).toEqual({ kind: 'failed', reason: 'Trade site error 2' })
    expect(readReply(429, null, 30, 1000)).toEqual({ kind: 'limited', until: 31_000 })
    expect(readReply(429, null, null)).toEqual({ kind: 'limited', until: null })
    expect(readReply(503, null, null)).toEqual({ kind: 'failed', reason: 'Trade site answered 503' })
    expect(readReply(200, {}, null).kind).toBe('failed')
  })
})

describe('travelToHideout', () => {
  it('posts the token once and records travelling', async () => {
    const token = fresh()
    proxy.mockResolvedValueOnce(json({ success: true }))
    await travelToHideout(token)
    expect(proxy).toHaveBeenCalledTimes(1)
    const [url, init] = proxy.mock.calls[0] as [string, RequestInit]
    expect(url).toBe('www.pathofexile.com/api/trade/whisper')
    expect(init.method).toBe('POST')
    expect(JSON.parse(init.body as string)).toEqual({ token })
    expect((init.headers as Record<string, string>)['X-Requested-With']).toBe('XMLHttpRequest')
    expect(travelStates.get(token)).toMatchObject({ kind: 'travelling' })
  })

  it('sends continue on the click after in demand', async () => {
    const token = fresh()
    proxy.mockResolvedValueOnce(json({ success: false })).mockResolvedValueOnce(json({ success: true }))
    await travelToHideout(token)
    expect(travelStates.get(token)).toEqual({ kind: 'in-demand' })
    await travelToHideout(token)
    expect(JSON.parse((proxy.mock.calls[1][1] as RequestInit).body as string)).toEqual({ token, continue: true })
    expect(travelStates.get(token)).toMatchObject({ kind: 'travelling' })
  })

  it('sends nothing more while the door shows its tick, then travels again', async () => {
    const token = fresh()
    proxy.mockResolvedValue(json({ success: true }))
    await travelToHideout(token)
    await travelToHideout(token)
    expect(proxy).toHaveBeenCalledTimes(1)
    // The tick is over: the door is a door again and a click goes again (no continue).
    travelStates.set(token, { kind: 'travelling', at: Date.now() - TICK_MS - 1 })
    await travelToHideout(token)
    expect(proxy).toHaveBeenCalledTimes(2)
    expect(JSON.parse((proxy.mock.calls[1][1] as RequestInit).body as string)).toEqual({ token })
  })

  it('records a rate limit with the Retry-After seconds', async () => {
    const token = fresh()
    proxy.mockResolvedValueOnce(json({}, 429, { 'retry-after': '60' }))
    const t0 = Date.now()
    await travelToHideout(token)
    const s = travelStates.get(token)
    expect(s?.kind).toBe('limited')
    const until = (s as { until: number }).until
    expect(until).toBeGreaterThanOrEqual(t0 + 60_000)
    expect(until).toBeLessThanOrEqual(Date.now() + 60_000)
  })

  it('sends nothing while the rate limit counts down', async () => {
    const token = fresh()
    proxy.mockResolvedValueOnce(json({}, 429, { 'retry-after': '60' }))
    await travelToHideout(token)
    // A second click during the wait would only lengthen it.
    await travelToHideout(token)
    expect(proxy).toHaveBeenCalledTimes(1)
    expect(travelStates.get(token)?.kind).toBe('limited')
  })

  it('starts clean for the same listing after a new search', async () => {
    const old = fakeToken({ exp: Math.floor(Date.now() / 1000) + 100 })
    proxy.mockResolvedValueOnce(json({ success: false })).mockResolvedValueOnce(json({ success: false }))
    await travelToHideout(old)
    const renewed = fresh()
    expect(travelState(renewed)).toBeUndefined()
    await travelToHideout(renewed)
    expect(JSON.parse((proxy.mock.calls[1][1] as RequestInit).body as string)).toEqual({ token: renewed })
  })

  it('sends nothing for an expired token', async () => {
    const token = fakeToken({ exp: Math.floor(Date.now() / 1000) - 1 })
    await travelToHideout(token)
    expect(proxy).not.toHaveBeenCalled()
    expect(travelStates.get(token)).toEqual({ kind: 'expired' })
  })

  it('ignores a second click while the first is in flight', async () => {
    let answer!: (r: Response) => void
    proxy.mockReturnValueOnce(new Promise<Response>(r => { answer = r }))
    const token = fresh()
    const first = travelToHideout(token)
    await travelToHideout(token)
    expect(proxy).toHaveBeenCalledTimes(1)
    answer(json({ success: true }))
    await first
    expect(travelStates.get(token)).toMatchObject({ kind: 'travelling' })
  })

  it('shows a network failure and a non-JSON answer', async () => {
    proxy.mockRejectedValueOnce(new Error('net::ERR_FAILED'))
    const token = fresh()
    await travelToHideout(token)
    expect(travelStates.get(token)).toEqual({ kind: 'failed', reason: 'net::ERR_FAILED' })
    proxy.mockResolvedValueOnce(new Response('<html>', { status: 403 }))
    const token2 = fakeToken({ exp: Math.floor(Date.now() / 1000) + 200 })
    await travelToHideout(token2)
    expect(travelStates.get(token2)).toEqual({ kind: 'failed', reason: 'Trade site answered 403' })
  })
})

// Signed out, the trade site leaves the pass off every listing, PoE 1 and PoE 2
// alike (seen live on 14 Dec: trade and trade2 fetches with `fee` and no token).
describe('sign-in door', () => {
  const merchant = (token?: string, isMine = false) => ({ hasFee: true, hideoutToken: token, isMine })
  const stash = { hasFee: false, isMine: false }

  it('is wanted when no merchant row has a pass', () => {
    expect(travelNeedsSignIn([merchant(), merchant(), stash])).toBe(true)
  })
  it('is not wanted once any row has a pass (signed in)', () => {
    expect(travelNeedsSignIn([merchant(), merchant('tok'), merchant()])).toBe(false)
  })
  it('is not wanted with only stash listings or your own', () => {
    expect(travelNeedsSignIn([stash, stash])).toBe(false)
    expect(travelNeedsSignIn([merchant(undefined, true)])).toBe(false)
    expect(travelNeedsSignIn([])).toBe(false)
  })

  it('opens the app sign-in once and says whether it worked', async () => {
    hostRequest.mockReset()
    let done!: (v: unknown) => void
    hostRequest.mockResolvedValueOnce({ signedIn: false, account: null })
    hostRequest.mockReturnValueOnce(new Promise((resolve) => { done = resolve }))
    const first = signInForTravel()
    expect(travelSignIn.value).toBe('waiting')
    // A second click while the window is open sends nothing more.
    expect(await signInForTravel()).toBe('no')
    await vi.waitFor(() => expect(hostRequest).toHaveBeenCalledTimes(2))
    expect(hostRequest.mock.calls.map(c => c[0])).toEqual(['stash-auth-status', 'stash-sign-in'])
    done({ signedIn: true, account: 'me#1' })
    expect(await first).toBe('signed-in')
    expect(travelSignIn.value).toBe('idle')
  })
  it('opens no window when the app is signed in already', async () => {
    hostRequest.mockReset()
    hostRequest.mockResolvedValueOnce({ signedIn: true, account: 'me#1' })
    expect(await signInForTravel()).toBe('already')
    expect(hostRequest).toHaveBeenCalledTimes(1)
  })
  it('is no when the window closes signed out or the reader is off', async () => {
    hostRequest.mockReset()
    hostRequest.mockResolvedValueOnce({ signedIn: false, account: null })
    hostRequest.mockResolvedValueOnce({ signedIn: false, account: null })
    expect(await signInForTravel()).toBe('no')
    hostRequest.mockRejectedValueOnce(new Error('No handler'))
    expect(await signInForTravel()).toBe('no')
    expect(travelSignIn.value).toBe('idle')
  })
})

// The door carries the trip (picks H1 B, H2 A, H3 A); the Listed time never
// changes. The same trade site answers in PoE 1 (trade) and PoE 2 (trade2).
describe('the door', () => {
  const now = 1_700_000_000_000
  const pass = fakeToken({ exp: now / 1000 + 240 })
  const old = fakeToken({ exp: now / 1000 - 1 })

  it('is a plain door with a good pass and nothing sent', () => {
    expect(travelDoor(undefined, pass, now)).toMatchObject({ look: 'idle', icon: 'fas fa-door-open', label: 'Travel', title: "Travel to the seller's hideout" })
  })
  it('dims once the pass is too old, before any click (H1 B)', () => {
    const d = travelDoor(undefined, old, now)
    expect(d.look).toBe('dim')
    expect(d.title).toMatch(/^Search again to travel/)
    // Inside the 10 s margin counts as too old too.
    expect(travelDoor(undefined, fakeToken({ exp: now / 1000 + 5 }), now).look).toBe('dim')
    // A click that found it too old reads the same.
    expect(travelDoor({ kind: 'expired' }, pass, now).look).toBe('dim')
    // An unreadable pass: the site decides, the door stays a door.
    expect(travelDoor(undefined, 'nope', now).look).toBe('idle')
  })
  it('spins while sending, ticks green for 5 s, then is a door again (H2 A)', () => {
    expect(travelDoor({ kind: 'sending' }, pass, now)).toMatchObject({ look: 'busy', icon: expect.stringContaining('fa-spin') })
    const yes = { kind: 'travelling', at: now } as const
    expect(travelDoor(yes, pass, now + 1000)).toMatchObject({ look: 'ok', icon: 'fas fa-check' })
    expect(travelDoor(yes, pass, now + TICK_MS)).toMatchObject({ look: 'idle', icon: 'fas fa-door-open' })
    // The spinner and the tick show even if the pass ran out meanwhile.
    expect(travelDoor({ kind: 'sending' }, old, now).look).toBe('busy')
  })
  it('in demand: an amber door with "!" that says click again (H3 A)', () => {
    const d = travelDoor({ kind: 'in-demand' }, pass, now)
    expect(d).toMatchObject({ look: 'warn', mark: '!', label: 'Again' })
    expect(d.title).toMatch(/others are buying/i)
    expect(d.title).toMatch(/click again/i)
  })
  it('rate limited: the seconds left, counting down, back to a door at 0 (H3 A)', () => {
    const s = { kind: 'limited', until: now + 60_000 } as const
    expect(travelDoor(s, pass, now)).toMatchObject({ look: 'wait', count: 60 })
    expect(travelDoor(s, pass, now)?.icon).toBeUndefined()
    expect(travelDoor(s, pass, now).title).toMatch(/Rate limited.*60s/)
    expect(travelDoor(s, pass, now + 1500).count).toBe(59)
    expect(travelDoor(s, pass, now + 59_999).count).toBe(1)
    expect(travelDoor(s, pass, now + 60_000).look).toBe('idle')
    // No Retry-After: an hourglass, no number.
    expect(travelDoor({ kind: 'limited', until: null }, pass, now)).toMatchObject({ look: 'wait', icon: 'fas fa-hourglass-half' })
  })
  it('an error is a red "!" door whose title is the reason', () => {
    const d = travelDoor({ kind: 'failed', reason: 'Resource not found' }, pass, now)
    expect(d).toMatchObject({ look: 'bad', mark: '!' })
    expect(d.title).toContain('Resource not found')
  })
})

describe('the door clock', () => {
  const now = 1_700_000_000_000
  it('waits for nothing when nothing changes', () => {
    expect(nextDoorChange([], [], now)).toBeNull()
    expect(nextDoorChange([{ kind: 'in-demand' }, { kind: 'failed', reason: 'x' }], ['nope'], now)).toBeNull()
  })
  it('wakes at the next second of a countdown, the end of a tick, or a pass running out', () => {
    expect(nextDoorChange([{ kind: 'limited', until: now + 2500 }], [], now)).toBe(now + 500)
    expect(nextDoorChange([{ kind: 'limited', until: now + 3000 }], [], now)).toBe(now + 1000)
    expect(nextDoorChange([{ kind: 'travelling', at: now - 1000 }], [], now)).toBe(now - 1000 + TICK_MS)
    const pass = fakeToken({ exp: now / 1000 + 240 })
    // The pass dims 10 s before its exp (the margin).
    expect(nextDoorChange([], [pass], now)).toBe(now + 230_000 + 1)
    expect(nextDoorChange([], [fakeToken({ exp: now / 1000 - 1 })], now)).toBeNull()
  })
})
