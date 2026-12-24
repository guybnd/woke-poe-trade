// The last chunk of Client.txt, read once it's found, so the campaign widgets
// know where you are without waiting for a zone change.
import { hostRequest } from '../shared/host'

export interface LogTail {
  // null when Client.txt couldn't be found or opened.
  path: string | null
  lines: string[]
}

// A read in flight, shared by everyone who asks meanwhile. Once it's done the
// next ask reads again: a widget turned on later needs the lines since.
let pending: Promise<LogTail> | null = null
// The log that read was asked for, when one was named.
let pendingFor: string | null = null
// The earliest time that read covers (null: just the last 256 KB).
let pendingSince: number | null = null

// Reads that found no log and wait to try again.
const waiting = new Set<() => void>()
let opened = 0
// The app opened a log: those try again now. What is written during a wait would
// come as old lines, and a map entered then never met the map you checked for it.
export function logOpened () {
  opened++
  for (const again of [...waiting]) again()
}
async function pause (ms: number) {
  await new Promise<void>(resolve => {
    const again = () => { clearTimeout(timer); waiting.delete(again); resolve() }
    const timer = setTimeout(again, ms)
    waiting.add(again)
  })
}

async function load (since: number | null): Promise<LogTail> {
  // The log watcher starts once the overlay sends its config, which can be
  // a moment after widgets mount: retry a few times before giving up.
  for (let attempt = 0; attempt < 4; attempt++) {
    const before = opened
    try {
      const tail = await hostRequest('game-log-tail', since != null ? { since } : {}, 20_000)
      if (tail.path) return tail
    } catch {}
    if (opened === before) await pause(2500)
    // A log opening is a try of its own, not one of the four.
    if (opened !== before) attempt--
  }
  return { path: null, lines: [] }
}

// `path`: a log that just opened. A read started before it (for no log
// named, or another) can still have the old log's lines: read again.
// `since`: lines from then on are wanted, past the last 256 KB if need be.
export function logTail (path?: string, since?: number | null): Promise<LogTail> {
  // 0 (replay whatever the tail has) asks for no more than the tail.
  if (since != null && !(since > 0)) since = null
  // A read shared only when it fits: one with no time asked keeps to the
  // last 256 KB, so tools that replay the whole tail don't get days of it.
  const covers = since == null ? pendingSince == null : (pendingSince != null && pendingSince <= since)
  if (pending && (path == null || pendingFor === path) && covers) return pending
  const loading: Promise<LogTail> = load(since ?? null).finally(() => {
    if (pending === loading) pending = null
  })
  pending = loading
  pendingFor = path ?? null
  pendingSince = since ?? null
  return loading
}

// "2026/11/04 12:22:37 …" at the start of every Client.txt line, local time.
export function lineTime (line: string): number | null {
  const m = /^(\d{4})\/(\d\d)\/(\d\d) (\d\d):(\d\d):(\d\d)/.exec(line)
  if (!m) return null
  return new Date(+m[1], +m[2] - 1, +m[3], +m[4], +m[5], +m[6]).getTime()
}
