// The app can start before the game: Client.txt not found at first mustn't
// stick once it's there.
import { afterEach, describe, it, expect, vi } from 'vitest'
import { appendFileSync, mkdtempSync, rmSync, writeFileSync } from 'fs'
import { tmpdir } from 'os'
import { join } from 'path'

type Listener = (e: any) => void

function mockHost (tails: Array<{ path: string | null, lines: string[] }>) {
  const listeners = new Map<string, Listener>()
  const requests = { count: 0 }
  vi.doMock('@/web/background/IPC', () => ({
    Host: {
      onEvent: (name: string, cb: Listener) => {
        listeners.set(name, cb)
        return { abort () {} }
      }
    }
  }))
  vi.doMock('@/web/woke/shared/host', () => ({
    hostRequest: async () => {
      requests.count++
      return tails.length > 1 ? tails.shift() : tails[0]
    }
  }))
  return { requests, emit: (name: string, payload: unknown) => listeners.get(name)!(payload) }
}

const AT_12 = '2026/11/04 12:05:00 1 2 [INFO Client 1] : You have entered Lioneye\'s Watch.'
const NEXT = '2026/11/04 12:06:00 1 2 [INFO Client 1] : You have entered The Coast.'
const LOG = { path: 'F:\Client.txt', lines: [AT_12] }
const MISSING = { path: null, lines: [] }
const OPENED = 'MAIN->CLIENT::game-log-opened'

describe('Client.txt found late', () => {
  afterEach(() => {
    vi.useRealTimers()
    vi.resetModules()
    vi.doUnmock('@/web/background/IPC')
    vi.doUnmock('@/web/woke/shared/host')
  })

  it('tells onTail again and replays what it missed', async () => {
    vi.useFakeTimers()
    vi.resetModules()
    const host = mockHost([MISSING, MISSING, MISSING, MISSING, LOG])
    const { followGameLog } = await import('@/web/woke/shared/game-log')
    const tails: Array<string | null> = []
    const got: Array<[string, boolean]> = []
    followGameLog({
      since: () => 0,
      onTail: tail => tails.push(tail.path),
      onLines: (lines, live) => { for (const l of lines) got.push([l.ev?.kind ?? 'other', live]) }
    })
    await vi.advanceTimersByTimeAsync(11_000)
    expect(tails).toEqual([null])
    const asked = host.requests.count
    await vi.advanceTimersByTimeAsync(60_000)
    expect(host.requests.count).toBe(asked) // No polling while it's missing.

    host.emit(OPENED, { path: LOG.path })
    await vi.advanceTimersByTimeAsync(0)
    expect(tails).toEqual([null, LOG.path])
    expect(got).toEqual([['zone', false]])

    // Found stays found: a later open doesn't read the tail again.
    host.emit(OPENED, { path: LOG.path })
    await vi.advanceTimersByTimeAsync(0)
    expect(tails).toHaveLength(2)
  })

  it('holds live lines back until the late replay is done, in order', async () => {
    vi.useFakeTimers()
    vi.resetModules()
    const host = mockHost([MISSING, MISSING, MISSING, MISSING, LOG])
    const { followGameLog } = await import('@/web/woke/shared/game-log')
    const got: boolean[] = []
    followGameLog({ since: () => 0, onLines: (lines, live) => { got.push(live) } })
    await vi.advanceTimersByTimeAsync(11_000)
    host.emit(OPENED, { path: LOG.path })
    // A line written after the tail was read.
    host.emit('MAIN->CLIENT::game-log', { lines: [AT_12.replace(' 1 2 ', ' 3 4 ')] })
    expect(got).toEqual([])
    await vi.advanceTimersByTimeAsync(0)
    expect(got).toEqual([false, true])
  })

  it('drops a held live line that the late replay already had', async () => {
    vi.useFakeTimers()
    vi.resetModules()
    const host = mockHost([MISSING, MISSING, MISSING, MISSING, LOG])
    const { followGameLog } = await import('@/web/woke/shared/game-log')
    const got: Array<[string, boolean]> = []
    followGameLog({ since: () => 0, onLines: (lines, live) => { for (const l of lines) got.push([l.line, live]) } })
    await vi.advanceTimersByTimeAsync(11_000)
    host.emit(OPENED, { path: LOG.path })
    host.emit('MAIN->CLIENT::game-log', { lines: [AT_12] })
    await vi.advanceTimersByTimeAsync(0)
    expect(got.filter(([line]) => line === AT_12)).toEqual([[AT_12, false]])
  })

  it('catches an open that lands after the last try saw nothing', async () => {
    vi.useFakeTimers()
    vi.resetModules()
    const host = mockHost([MISSING, MISSING, MISSING, MISSING, LOG])
    const { followGameLog } = await import('@/web/woke/shared/game-log')
    const tails: Array<string | null> = []
    followGameLog({ since: () => null, onTail: tail => tails.push(tail.path), onLines: () => {} })
    await vi.advanceTimersByTimeAsync(9_000)
    host.emit(OPENED, { path: LOG.path })
    await vi.advanceTimersByTimeAsync(2_000)
    // That try's wait ends at once, and the log is found without giving up first.
    expect(tails).toEqual([LOG.path])
  })

  // Read as old lines, a map entered then took no mods from the map you had checked.
  for (const [game, id] of [['PoE 1', 'MapWorldsStrand'], ['PoE 2', 'MapCrypt']]) {
    it(`a map entered just after the log opened is live, not from before the start (${game})`, async () => {
      vi.useFakeTimers()
      vi.resetModules()
      const log = { path: LOG.path, lines: [AT_12] }
      const host = mockHost([MISSING, log])
      const { followGameLog } = await import('@/web/woke/shared/game-log')
      const got: Array<[string, boolean]> = []
      followGameLog({ since: () => 0, onLines: (lines, live) => { for (const l of lines) got.push([l.line, live]) } })
      // The first read is back, with no log yet.
      await vi.advanceTimersByTimeAsync(500)
      host.emit(OPENED, { path: LOG.path })
      await vi.advanceTimersByTimeAsync(100)
      const entered = `2026/11/04 12:06:00 1 2 [DEBUG Client 1] Generating level 79 area "${id}" with seed 42`
      log.lines.push(entered)
      host.emit('MAIN->CLIENT::game-log', { lines: [entered] })
      await vi.advanceTimersByTimeAsync(3000)
      expect(got).toEqual([[AT_12, false], [entered, true]])
      expect(host.requests.count).toBe(2)
    })
  }

  it('a log opened over and over costs none of the tries, and leaves no timer behind', async () => {
    vi.useFakeTimers()
    vi.resetModules()
    const host = mockHost([MISSING, MISSING, MISSING, MISSING, MISSING, MISSING, LOG])
    const { followGameLog } = await import('@/web/woke/shared/game-log')
    const tails: Array<string | null> = []
    followGameLog({ since: () => 0, onTail: tail => tails.push(tail.path), onLines: () => {} })
    for (let i = 0; i < 5; i++) {
      await vi.advanceTimersByTimeAsync(10)
      host.emit(OPENED, { path: LOG.path })
    }
    await vi.advanceTimersByTimeAsync(10)
    expect(tails).toEqual([])
    await vi.advanceTimersByTimeAsync(2_500)
    expect(tails).toEqual([LOG.path])
    expect(vi.getTimerCount()).toBe(0)
  })

  it('a line in both the read and the live feed counts once, as old, when the log opens during the wait', async () => {
    vi.useFakeTimers()
    vi.resetModules()
    const host = mockHost([MISSING, { path: LOG.path, lines: [AT_12, NEXT] }])
    const { followGameLog } = await import('@/web/woke/shared/game-log')
    const got: Array<[string, boolean]> = []
    followGameLog({ since: () => 0, onLines: (lines, live) => { for (const l of lines) got.push([l.line, live]) } })
    await vi.advanceTimersByTimeAsync(500)
    host.emit(OPENED, { path: LOG.path })
    host.emit('MAIN->CLIENT::game-log', { lines: [NEXT] })
    await vi.advanceTimersByTimeAsync(400)
    // Or it only arrives live after that read.
    host.emit('MAIN->CLIENT::game-log', { lines: [AT_12] })
    expect(got).toEqual([[AT_12, false], [NEXT, false]])
    // Only for that moment.
    await vi.advanceTimersByTimeAsync(10_000)
    host.emit('MAIN->CLIENT::game-log', { lines: [AT_12] })
    expect(got.at(-1)).toEqual([AT_12, true])
  })

  // Read as old lines, a map entered then took no mods from the map you had checked.
  for (const [game, id] of [['PoE 1', 'MapWorldsStrand'], ['PoE 2', 'MapCrypt']]) {
    it(`a map entered just after the log opened is live, not from before the start (${game})`, async () => {
      vi.useFakeTimers()
      vi.resetModules()
      const log = { path: LOG.path, lines: [AT_12] }
      const host = mockHost([MISSING, log])
      const { followGameLog } = await import('@/web/woke/shared/game-log')
      const got: Array<[string, boolean]> = []
      followGameLog({ since: () => 0, onLines: (lines, live) => { for (const l of lines) got.push([l.line, live]) } })
      // The first read is back, with no log yet.
      await vi.advanceTimersByTimeAsync(500)
      host.emit(OPENED, { path: LOG.path })
      await vi.advanceTimersByTimeAsync(100)
      const entered = `2026/11/04 12:06:00 1 2 [DEBUG Client 1] Generating level 79 area "${id}" with seed 42`
      log.lines.push(entered)
      host.emit('MAIN->CLIENT::game-log', { lines: [entered] })
      await vi.advanceTimersByTimeAsync(3000)
      expect(got).toEqual([[AT_12, false], [entered, true]])
      expect(host.requests.count).toBe(2)
    })
  }

  it('every follower recovers, from one read', async () => {
    vi.useFakeTimers()
    vi.resetModules()
    const host = mockHost([MISSING, MISSING, MISSING, MISSING, LOG])
    const { followGameLog } = await import('@/web/woke/shared/game-log')
    const a: Array<string | null> = []
    const b: Array<string | null> = []
    followGameLog({ since: () => null, onTail: t => a.push(t.path), onLines: () => {} })
    followGameLog({ since: () => null, onTail: t => b.push(t.path), onLines: () => {} })
    await vi.advanceTimersByTimeAsync(11_000)
    const asked = host.requests.count
    host.emit(OPENED, { path: LOG.path })
    await vi.advanceTimersByTimeAsync(0)
    expect(a).toEqual([null, LOG.path])
    expect(b).toEqual([null, LOG.path])
    expect(host.requests.count).toBe(asked + 1)
  })
})

describe('moving to another log', () => {
  afterEach(() => {
    vi.useRealTimers()
    vi.resetModules()
    vi.doUnmock('@/web/background/IPC')
    vi.doUnmock('@/web/woke/shared/host')
  })

  it('reads the new log\'s tail once, and shares it', async () => {
    vi.useFakeTimers()
    vi.resetModules()
    const REAL = { path: 'F:\\real\\Client.txt', lines: [AT_12] }
    const host = mockHost([LOG, REAL])
    const { followGameLog } = await import('@/web/woke/shared/game-log')
    const a: Array<string | null> = []
    const b: Array<string | null> = []
    const got: boolean[] = []
    followGameLog({ since: () => 0, onTail: t => a.push(t.path), onLines: (_l, live) => got.push(live) })
    followGameLog({ since: () => null, onTail: t => b.push(t.path), onLines: () => {} })
    await vi.advanceTimersByTimeAsync(0)
    expect(a).toEqual([LOG.path])
    expect(host.requests.count).toBe(1)

    host.emit(OPENED, { path: REAL.path })
    await vi.advanceTimersByTimeAsync(0)
    expect(a).toEqual([LOG.path, REAL.path])
    expect(b).toEqual([LOG.path, REAL.path])
    expect(host.requests.count).toBe(2)
    expect(got).toEqual([false, false])

    // The same log reopened (rotated or cleared): nothing to read again.
    host.emit(OPENED, { path: REAL.path })
    await vi.advanceTimersByTimeAsync(0)
    expect(host.requests.count).toBe(2)
  })
})

describe('a follower started later', () => {
  afterEach(() => {
    vi.useRealTimers()
    vi.resetModules()
    vi.doUnmock('@/web/background/IPC')
    vi.doUnmock('@/web/woke/shared/host')
  })

  it('reads the tail again, with the lines written since', async () => {
    vi.useFakeTimers()
    vi.resetModules()
    const LATER = { path: LOG.path, lines: [AT_12, NEXT] }
    const host = mockHost([LOG, LATER])
    const { followGameLog } = await import('@/web/woke/shared/game-log')
    followGameLog({ since: () => null, onLines: () => {} })
    await vi.advanceTimersByTimeAsync(0)
    expect(host.requests.count).toBe(1)

    // A widget turned on an hour later.
    await vi.advanceTimersByTimeAsync(3_600_000)
    const got: string[] = []
    followGameLog({ since: () => 0, onLines: (lines) => { for (const l of lines) got.push(l.line) } })
    await vi.advanceTimersByTimeAsync(0)
    expect(host.requests.count).toBe(2)
    expect(got).toEqual([AT_12, NEXT])
  })

  it("doesn't take a read started before a new log opened for that log's tail", async () => {
    vi.useFakeTimers()
    vi.resetModules()
    const REAL = { path: 'F:\\real\\Client.txt', lines: [AT_12] }
    const host = mockHost([LOG, MISSING, REAL])
    const { followGameLog } = await import('@/web/woke/shared/game-log')
    const b: Array<string | null> = []
    followGameLog({ since: () => null, onTail: t => b.push(t.path), onLines: () => {} })
    await vi.advanceTimersByTimeAsync(0)
    // Another follower starts a read, still going (Client.txt not there yet)…
    followGameLog({ since: () => null, onLines: () => {} })
    await vi.advanceTimersByTimeAsync(0)
    expect(host.requests.count).toBe(2)
    // …when the app moves to the game's own log: the idle one reads it now.
    host.emit(OPENED, { path: REAL.path })
    await vi.advanceTimersByTimeAsync(0)
    expect(b).toEqual([LOG.path, REAL.path])
  })
})

describe('GameLogWatcher', () => {
  it('waits for a set path that does not exist yet, then follows it', async () => {
    const { GameLogWatcher } = await import('../../../main/src/host-files/GameLogWatcher')
    const { readGameLogTail } = await import('../../../main/src/woke/game-log-tail')
    const dir = mkdtempSync(join(tmpdir(), 'woke-log-'))
    const file = join(dir, 'Client.txt')
    const events: Array<{ name: string, payload: any }> = []
    const server = { sendEventTo: (_to: string, e: { name: string, payload: unknown }) => events.push(e) }
    const watcher = new GameLogWatcher(server as never, { write () {} } as never)
    try {
      await watcher.restart(file)
      expect(events).toEqual([])
      expect(await readGameLogTail(watcher, undefined)).toEqual({ path: null, lines: [] })

      // What's already in it isn't live: that comes from the tail, once.
      writeFileSync(file, `${AT_12}\n`)
      await vi.waitFor(() => { expect(events.length).toBe(1) }, { timeout: 5000 })
      expect(events[0]).toEqual({ name: 'MAIN->CLIENT::game-log-opened', payload: { path: file } })
      expect(await readGameLogTail(watcher, undefined)).toEqual({ path: file, lines: [AT_12] })

      appendFileSync(file, `${NEXT}\n`)
      await vi.waitFor(() => { expect(events.length).toBe(2) }, { timeout: 5000 })
      expect(events[1]).toEqual({ name: 'MAIN->CLIENT::game-log', payload: { lines: [NEXT] } })
    } finally {
      await watcher.stop()
      rmSync(dir, { recursive: true, force: true })
    }
  })
})
