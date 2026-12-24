// Client.txt lines for every module: one listener on APT's log stream, each
// line parsed once (parseLogLine), handed to every subscriber. Modules that
// need what happened while the app was closed use followGameLog, which
// replays the start-up tail first and holds live lines until it's done. If
// Client.txt can't be found yet, or the app moves to the running game's own
// copy, the same happens again.
import { getCurrentScope, onScopeDispose } from 'vue'
import { Host } from '@/web/background/IPC'
import { parseLogLine } from '../campaign/log-parse'
import type { LogEvent } from '../campaign/log-parse'
import { lineTime, logOpened, logTail } from '../campaign/log-tail'
import type { LogTail } from '../campaign/log-tail'

export interface LogLine {
  line: string
  // ms: arrival time for live lines, the log's own timestamp for replayed ones.
  at: number
  // Area / zone / level event, when the line is one.
  ev: LogEvent | null
}

// A line from the tail that is news all the same: written after this page began
// to load (by the log's time, whole seconds), so nobody was there to hear it.
// Not one from long ago, in a log found later.
const NEWS_MS = 60_000
export function missedWhileStarting (at: number): boolean {
  return at >= Math.ceil(performance.timeOrigin / 1000) * 1000 && Date.now() - at < NEWS_MS
}

type Batch = (lines: LogLine[]) => void

const subscribers = new Set<Batch>()
const openedSubscribers = new Set<(path: string) => void>()
let listening = false

function listen () {
  if (listening) return
  listening = true
  Host.onEvent('MAIN->CLIENT::game-log', (e) => {
    if (!subscribers.size) return
    const at = Date.now()
    const batch = e.lines.map(line => ({ line, at, ev: parseLogLine(line) }))
    for (const sub of [...subscribers]) sub(batch)
  })
  Host.onEvent('MAIN->CLIENT::game-log-opened', (e) => {
    logOpened()
    for (const sub of [...openedSubscribers]) sub(e.path)
  })
}

// Stops with the calling component (or effect scope), or with the returned function.
function autoStop (stop: () => void): () => void {
  if (getCurrentScope()) onScopeDispose(stop)
  return stop
}

// Live lines, as they're written.
export function onGameLog (cb: Batch): () => void {
  listen()
  subscribers.add(cb)
  return autoStop(() => { subscribers.delete(cb) })
}

// A subscriber that needs data still on its way (PoE 2's own chunks): lines
// that come before it are kept and handed over once `ready` settles, instead
// of being read without it and lost.
export function heldUntil (ready: Promise<unknown>, cb: Batch): Batch {
  let held: LogLine[][] | null = []
  const release = () => {
    const batches = held ?? []
    held = null
    for (const lines of batches) {
      // As live: one batch that fails costs only itself.
      try { cb(lines) } catch (e) { console.warn('[game-log] held lines', e) }
    }
  }
  ready.then(release, release)
  if (getCurrentScope()) onScopeDispose(() => { held = held && [] })
  return (lines) => { if (held) held.push(lines); else cb(lines) }
}

// Main looks for new lines about twice a second.
const LIVE_LAG_MS = 5000

// Live lines, after replaying the start-up tail. `since()` (ms) picks which
// tail lines replay: only those written after it (null: none). `onTail` sees
// each tail read (path null: Client.txt wasn't found, and it's called again when it is).
export function followGameLog (opts: {
  since: () => number | null
  onLines: (lines: LogLine[], live: boolean) => void
  onTail?: (tail: LogTail) => void
}): () => void {
  let caughtUp = false
  let stopped = false
  let loading = false
  let missing = false
  let tailPath: string | null = null
  let openedWhileLoading: string | null = null
  const queued: LogLine[][] = []
  // The last read's lines: one written just before it still arrives live after.
  let replayed = new Set<string>()
  let replayedAt = 0
  const stop = onGameLog((lines) => {
    if (!caughtUp) {
      queued.push(lines)
      return
    }
    if (replayed.size) {
      if (Date.now() - replayedAt > LIVE_LAG_MS) replayed = new Set()
      else lines = lines.filter(l => !replayed.has(l.line))
    }
    if (lines.length) opts.onLines(lines, true)
  })
  const isNewLog = (path: string) => missing || path !== tailPath
  function catchUp (path?: string) {
    caughtUp = false
    loading = true
    openedWhileLoading = null
    logTail(path, opts.since()).then(tail => {
      if (stopped) return
      missing = tail.path == null
      tailPath = tail.path
      opts.onTail?.(tail)
      const since = opts.since()
      if (since == null) return
      const sinceSec = Math.floor(since / 1000) * 1000
      const replay: LogLine[] = []
      for (const line of tail.lines) {
        const at = lineTime(line)
        if (at != null && at > sinceSec) replay.push({ line, at, ev: parseLogLine(line) })
      }
      if (replay.length) opts.onLines(replay, false)
      // Lines that arrived live while the tail was read can be in it too
      // (each line has its own counter, so the same text is the same line).
      replayed = new Set(replay.map(l => l.line))
      replayedAt = Date.now()
      if (replay.length && queued.length) {
        for (let i = 0; i < queued.length; i++) queued[i] = queued[i].filter(l => !replayed.has(l.line))
      }
    }).catch(() => {}).finally(() => {
      caughtUp = true
      loading = false
      if (stopped) return
      for (const lines of queued.splice(0)) if (lines.length) opts.onLines(lines, true)
      // One may have opened after that read looked.
      if (openedWhileLoading && isNewLog(openedWhileLoading)) catchUp(openedWhileLoading)
    })
  }
  function onOpened (path: string) {
    if (loading) openedWhileLoading = path
    else if (isNewLog(path)) catchUp(path)
  }
  openedSubscribers.add(onOpened)
  catchUp()
  return autoStop(() => {
    stopped = true
    openedSubscribers.delete(onOpened)
    stop()
  })
}
