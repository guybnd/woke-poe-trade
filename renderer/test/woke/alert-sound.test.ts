// The sounds that call you back: played once the sound's clock moves, tried a
// second time when it doesn't, never twice, always closed, and in the log when
// nothing could play.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const said = vi.hoisted(() => [] as string[])
vi.mock('@/web/woke/app/ui-trace', () => ({ uiTrace: (text: string) => { said.push(text) } }))

// A sound context whose clock starts after `late` ms (null: never).
let lates: Array<number | null> = []
let made: Fake[] = []
class Node_ {
  onended: (() => void) | null = null
  type = 'sine'
  frequency = { value: 0 }
  gain = { value: 1, setValueAtTime: () => {}, exponentialRampToValueAtTime: () => {} }
  constructor (readonly ctx: Fake, readonly kind: string) {}
  connect (to: unknown) { return to }
  start () { if (this.kind === 'note') this.ctx.notes.push(this.frequency.value) }
  stop (at: number) {
    if (this.ctx.halts && this.kind === 'note') return
    const wait = this.ctx.startsAt == null ? null : Math.max(0, this.ctx.startsAt + at * 1000 - Date.now())
    if (wait != null) setTimeout(() => { if (!this.ctx.closed) this.onended?.() }, wait)
  }
}
let halts = false
class Fake {
  notes: number[] = []
  closed = false
  resumed = 0
  halts = halts
  destination = {}
  startsAt: number | null
  constructor () {
    const late = lates.length ? lates.shift()! : 0
    this.startsAt = late == null ? null : Date.now() + late
    made.push(this)
  }

  get running () { return !this.closed && this.startsAt != null && Date.now() >= this.startsAt }
  get state () { return this.closed ? 'closed' : this.running ? 'running' : 'suspended' }
  get currentTime () { return this.startsAt == null ? 0 : Math.max(0, Date.now() - this.startsAt) / 1000 }
  createConstantSource () { return new Node_(this, 'lead') }
  createOscillator () { return new Node_(this, 'note') }
  createGain () { return new Node_(this, 'gain') }
  async resume () { this.resumed++ }
  async close () { this.closed = true }
}

async function load () { return (await import('@/web/woke/shared/alert-sound')).playAlert }
const NOTE = [{ freq: 660, gain: 0.12, fade: 0.4 }]
const played = () => made.flatMap(c => c.notes)

beforeEach(() => {
  vi.stubGlobal('window', new EventTarget())
  vi.resetModules()
  vi.useFakeTimers()
  vi.stubGlobal('AudioContext', Fake)
  lates = []; made = []; said.length = 0; halts = false
})
afterEach(() => { vi.useRealTimers(); vi.unstubAllGlobals(); vi.restoreAllMocks() })

describe('alert sounds', () => {
  it('plays once, at once, and closes', async () => {
    const done = (await load())('whisper', NOTE)
    await vi.advanceTimersByTimeAsync(100)
    expect(played()).toEqual([660])
    await vi.advanceTimersByTimeAsync(1000)
    expect(await done).toBe(true)
    expect(made.map(c => c.closed)).toEqual([true])
    expect(said).toEqual([])
  })

  it('no note before the clock moves', async () => {
    lates = [1500]
    const done = (await load())('whisper', NOTE)
    expect(made[0].resumed).toBe(1)
    await vi.advanceTimersByTimeAsync(1400)
    expect(played()).toEqual([])
    await vi.advanceTimersByTimeAsync(1000)
    expect(await done).toBe(true)
    expect(made).toHaveLength(1)
  })

  it('one that never starts: the second plays, and both close', async () => {
    lates = [null, 100]
    const done = (await load())('whisper', NOTE)
    await vi.advanceTimersByTimeAsync(4000)
    expect(await done).toBe(true)
    expect(played()).toEqual([660])
    expect(made.map(c => c.closed)).toEqual([true, true])
  })

  it('the first starts after all, while the second still waits: once', async () => {
    lates = [3000, 3000]
    const done = (await load())('whisper', NOTE)
    await vi.advanceTimersByTimeAsync(9000)
    expect(await done).toBe(true)
    expect(played()).toEqual([660])
    expect(made.map(c => c.closed)).toEqual([true, true])
  })

  it('nothing starts: a line in the log, and all closed', async () => {
    lates = [null, null]
    const done = (await load())('whisper', NOTE)
    await vi.advanceTimersByTimeAsync(11_000)
    expect(await done).toBe(false)
    expect(said).toEqual(['alert sound not played: whisper (sound suspended, suspended)'])
    expect(made.map(c => c.closed)).toEqual([true, true])
  })

  it('stops halfway: a line in the log', async () => {
    halts = true
    const done = (await load())('big card', NOTE)
    await vi.advanceTimersByTimeAsync(7000)
    expect(await done).toBe(false)
    expect(said[0]).toContain('not played to its end: big card')
    expect(made[0].closed).toBe(true)
  })

  it('no sound on this PC at all: a line in the log, nothing thrown', async () => {
    vi.stubGlobal('AudioContext', function () { throw new Error('no device') })
    const done = (await load())('whisper', NOTE)
    await vi.advanceTimersByTimeAsync(11_000)
    expect(await done).toBe(false)
    expect(said).toHaveLength(1)
  })

  it('says when its first note was heard, for each whisper it stands for, and not when none did', async () => {
    lates = [1000, null, null]
    const play = await load()
    const heard: string[] = []
    play('whisper', NOTE, () => { heard.push('a') })
    play('whisper', NOTE, () => { heard.push('b') })
    await vi.advanceTimersByTimeAsync(900)
    expect(heard).toEqual([])
    await vi.advanceTimersByTimeAsync(200)
    // Playing, but only just.
    expect(played()).toEqual([660])
    expect(heard).toEqual([])
    await vi.advanceTimersByTimeAsync(100)
    expect(heard).toEqual(['a', 'b'])
    await vi.advanceTimersByTimeAsync(2000)
    play('whisper', NOTE, () => { heard.push('c') })
    await vi.advanceTimersByTimeAsync(11_000)
    expect(heard).toEqual(['a', 'b'])
  })

  it('a page that ends before the late timer says so all the same, once, and not for a note only just begun', async () => {
    const play = await load()
    const heard: string[] = []
    let now = 5000
    vi.spyOn(performance, 'now').mockImplementation(() => now)
    play('whisper', NOTE, () => { heard.push('a') })
    await vi.advanceTimersByTimeAsync(50)
    expect(played()).toEqual([660])
    now += 100
    window.dispatchEvent(new Event('pagehide'))
    expect(heard).toEqual([])
    now += 100
    window.dispatchEvent(new Event('pagehide'))
    expect(heard).toEqual(['a'])
    await vi.advanceTimersByTimeAsync(2000)
    window.dispatchEvent(new Event('pagehide'))
    expect(heard).toEqual(['a'])
  })

  it('three whispers while the first waits are one sound; a later one is its own, and other alerts too', async () => {
    lates = [1000, 1000]
    const play = await load()
    for (let i = 0; i < 3; i++) play('whisper', NOTE)
    play('live search', [{ freq: 880, gain: 0.15, fade: 0.35 }])
    await vi.advanceTimersByTimeAsync(3000)
    expect(played().sort()).toEqual([660, 880])
    play('whisper', NOTE)
    await vi.advanceTimersByTimeAsync(3000)
    expect(played().sort()).toEqual([660, 660, 880])
  })
})
