// src/util: our own small helpers, held to what the npm packages they replaced
// answered (checked side by side on 60,000 dates and every item name first).
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { effectScope, nextTick, shallowRef } from 'vue'
import { fnv1a } from '@/assets/fnv1a.mjs'
import { err, ok, type Result } from '@/util/result'
import { relativeTime } from '@/util/relative-time'
import { setPath } from '@/util/set-path'
import { LastingSocket } from '@/util/socket'
import { createGlobalState, useFrames, useWidth } from '@/util/vue'
import { smoothPath } from '@/web/price-check/trends/week-line'

it('fnv1a: the published test values, and UTF-8 for other alphabets', () => {
  expect([fnv1a(''), fnv1a('a'), fnv1a('foobar')]).toEqual([0x811c9dc5, 0xe40c292c, 0xbf9cf968])
  expect([fnv1a('ITEM::Maelström Staff'), fnv1a('Кольцо')]).toEqual([2671506446, 225942196])
})

describe('relativeTime', () => {
  const now = new Date(2026, 2, 31, 12).getTime()
  const ago = (y: number, mo: number, d: number, h = 12, mi = 0, s = 0) => relativeTime(new Date(y, mo, d, h, mi, s).getTime(), 'short', now, 'en-US')
  it('takes the largest whole unit', () => {
    expect([ago(2026, 2, 31, 11, 59, 30), ago(2026, 2, 31, 11, 55), ago(2026, 2, 31, 10, 30), ago(2026, 2, 30, 11), ago(2026, 2, 20), ago(2026, 1, 28), ago(2025, 2, 31)])
      .toEqual(['30 sec. ago', '5 min. ago', '1 hr. ago', '1 day ago', '11 days ago', '1 mo. ago', '1 yr. ago'])
  })
  it('long words, the future, ISO texts and no date', () => {
    expect(relativeTime(now - 3 * 3_600_000, 'long', now, 'en-AU')).toBe('3 hours ago')
    expect(relativeTime(now + 61_000, 'long', now, 'en-US')).toBe('in 1 minute')
    expect(relativeTime('2026-03-01T10:00:00Z', 'short', Date.parse('2026-03-01T10:05:00Z'), 'en-US')).toBe('5 min. ago')
    expect(relativeTime('', 'short', now)).toBe(null)
    expect(relativeTime(now - 7_200_000, 'long', now, 'de-DE')).toBe('vor 2 Stunden')
  })
})

it('results carry a value or a reason', () => {
  const half = (n: number): Result<number, string> => n % 2 ? err('odd') : ok(n / 2)
  expect(ok<number, string>(8).andThen(half).andThen(half)).toMatchObject({ value: 2 })
  const bad = ok<number, string>(6).andThen(half).andThen(half).mapErr(e => e.length)
  expect(bad.isErr() && bad.error).toBe(3)
  expect(bad.unwrapOr(null)).toBe(null)
  expect(() => bad._unsafeUnwrap()).toThrow()
})

it('setPath makes what is missing and keeps what is there', () => {
  const query: any = { trade_filters: { filters: { price: { option: 'chaos' } } } }
  setPath(query, 'trade_filters.filters.indexed.option', '1day')
  setPath(query, 'misc_filters.filters.quality.min', undefined)
  expect(query).toStrictEqual({ trade_filters: { filters: { price: { option: 'chaos' }, indexed: { option: '1day' } } }, misc_filters: { filters: { quality: { min: undefined } } } })
})

it('the week line runs edge to edge between its low and high', () => {
  expect(smoothPath([0, 10, 5], 0, 10)).toBe('M0,100 C17.5,100 32.5,0 50,0 C67.5,0 82.5,50 100,50')
  expect(smoothPath([3], 3, 3)).toBe('M0,50')
})

it('shared state is made once and outlives the first to ask', () => {
  const make = vi.fn((n: number) => ({ n }))
  const use = createGlobalState(make)
  const scope = effectScope()
  const first = scope.run(() => use(1))
  scope.stop()
  expect(use(2)).toBe(first)
  expect(make).toHaveBeenCalledTimes(1)
})

describe('in a browser', () => {
  let frames: Map<number, (t: number) => void>
  const flush = (t: number) => { const run = [...frames.values()]; frames.clear(); run.forEach(f => { f(t) }) }
  class Socket {
    static all: Socket[] = []
    sent: string[] = []
    onopen?: () => void; onmessage?: (e: { data: string }) => void; onclose?: (e: { code: number }) => void
    constructor (readonly url: string) { Socket.all.push(this) }
    send (t: string) { this.sent.push(t) }
  }
  let sizes: Array<{ tell: (w: number) => void, on: boolean }>
  beforeEach(() => {
    vi.useFakeTimers()
    frames = new Map(); sizes = []; Socket.all = []
    let id = 0
    vi.stubGlobal('requestAnimationFrame', (f: (t: number) => void) => { frames.set(++id, f); return id })
    vi.stubGlobal('cancelAnimationFrame', (n: number) => { frames.delete(n) })
    vi.stubGlobal('WebSocket', Socket)
    vi.stubGlobal('ResizeObserver', class {
      me: { tell: (w: number) => void, on: boolean }
      constructor (cb: (e: unknown[]) => void) { this.me = { tell: width => { cb([{ contentRect: { width } }]) }, on: false }; sizes.push(this.me) }
      observe () { this.me.on = true }
      disconnect () { this.me.on = false }
    })
  })
  afterEach(() => { vi.useRealTimers(); vi.unstubAllGlobals() })

  it('frames: one a frame, also after a pause and resume inside a tick; none once the owner is gone', () => {
    const scope = effectScope()
    const seen: number[] = []
    const run = scope.run(() => useFrames((t) => { seen.push(t); if (t === 2) { run.pause(); run.resume() } if (t === 4) run.pause() }))!
    for (const t of [1, 2, 3, 4, 5]) flush(t)
    expect(seen).toEqual([1, 2, 3, 4])
    expect(run.isActive.value).toBe(false)
    run.resume()
    scope.stop()
    expect(frames.size).toBe(0)
  })
  it('the socket comes back after a dropped connection, not after a normal close', () => {
    const got: string[] = []
    const open = vi.fn()
    const socket = new LastingSocket('ws://x/events', { open, message: d => { got.push(d) } })
    Socket.all[0].onopen!()
    Socket.all[0].onclose!({ code: 1006 })
    vi.advanceTimersByTime(999)
    expect(Socket.all.length).toBe(1)
    vi.advanceTimersByTime(1)
    Socket.all[1].onopen!()
    Socket.all[1].onmessage!({ data: 'hi' })
    socket.send('yo')
    expect([got, Socket.all[1].sent, open.mock.calls.length]).toEqual([['hi'], ['yo'], 2])
    Socket.all[1].onclose!({ code: 1005 })
    vi.advanceTimersByTime(5000)
    expect(Socket.all.length).toBe(2)
  })
  it('width: from the first draw, kept current, 0 once the element is gone', async () => {
    const el = shallowRef<HTMLElement | null>(null)
    const scope = effectScope()
    const width = scope.run(() => useWidth(el))!
    expect(width.value).toBe(0)
    el.value = { offsetWidth: 300 } as HTMLElement
    await nextTick()
    expect(width.value).toBe(300)
    sizes[0].tell(420)
    expect(width.value).toBe(420)
    el.value = null
    await nextTick()
    expect([width.value, sizes[0].on]).toEqual([0, false])
    scope.stop()
  })
})
