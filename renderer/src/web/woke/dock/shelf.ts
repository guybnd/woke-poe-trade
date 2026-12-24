// The message shelf: one strip beside the icon row that holds every icon's
// messages (an offer, a step, a new layout), so the icons never move or
// grow. Each message counts down and can be closed.

export interface DockMessage {
  // One line per key: a new message with the same key replaces the old one.
  key: string
  text: string
  // When it went up (newest first in the shelf).
  at: number
  // When it goes. Infinity: until its icon takes it down.
  until: number
  // How long it was given, for the countdown bar.
  ms: number
}

// The one line an icon shows when it doesn't name one.
export const MAIN_KEY = 'main'

// Puts a line up, or replaces the one with its key. The same text keeps its
// place (an offer refreshed by later trade activity doesn't jump to the top),
// and its full time, so the countdown bar doesn't refill while seconds fall.
export function putMessage (list: readonly DockMessage[], key: string, text: string, now: number, ms: number): DockMessage[] {
  const old = list.find(m => m.key === key)
  const same = old != null && old.text === text
  const until = Number.isFinite(ms) ? now + ms : Infinity
  const next: DockMessage = { key, text, at: same ? old.at : now, until, ms: same && Number.isFinite(old.ms) ? Math.max(old.ms, ms) : ms }
  return [...list.filter(m => m.key !== key), next]
}

export function dropMessage (list: readonly DockMessage[], key?: string): DockMessage[] {
  return key == null ? [] : list.filter(m => m.key !== key)
}

export function liveMessages (list: readonly DockMessage[], now: number): DockMessage[] {
  return list.filter(m => m.until > now)
}

export interface ShelfLine<T> { owner: T, msg: DockMessage }

// Every icon's live lines, newest first. Two show; the rest fold into "+N
// more" until it's clicked open.
export const SHELF_SHOWN = 2
export function shelfLines<T> (owners: ReadonlyArray<{ owner: T, messages: readonly DockMessage[] }>, now: number, open: boolean): { lines: Array<ShelfLine<T>>, more: number } {
  const all = owners.flatMap(o => liveMessages(o.messages, now).map(msg => ({ owner: o.owner, msg })))
    // Put up together (offers read back at a start), the last one is the newest.
    .reverse().sort((a, b) => b.msg.at - a.msg.at)
  if (open || all.length <= SHELF_SHOWN) return { lines: all, more: 0 }
  return { lines: all.slice(0, SHELF_SHOWN), more: all.length - SHELF_SHOWN }
}

// Seconds left, rounded up, for the countdown.
export function secondsLeft (m: DockMessage, now: number): number | null {
  return Number.isFinite(m.until) ? Math.max(0, Math.ceil((m.until - now) / 1000)) : null
}
// "28s", or "4:59" past a minute; nothing past an hour (a line kept until
// the next map).
export function countdownText (m: DockMessage, now: number): string | null {
  const s = secondsLeft(m, now)
  if (s == null || s >= 3600) return null
  return s < 60 ? `${s}s` : `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`
}

// Lines closed with their x are kept down when put up again with the same text,
// only for keyed lines (one per offer): a tool's one main line comes back the
// next time it has something to say.
export function staysClosed (closed: ReadonlyArray<{ key: string, text: string }>, key: string, text: string): boolean {
  return key !== MAIN_KEY && closed.some(c => c.key === key && c.text === text)
}

// Where the shelf sits: under the row, or above it when the row is in the
// bottom half of the screen (Guy's note on pick A). A row stood on its side
// gets it beside, on the side with more room.
export type ShelfSide = 'below' | 'above' | 'right' | 'left'
export function shelfSide (dock: { x: number, y: number, vertical: boolean }): ShelfSide {
  if (dock.vertical) return dock.x > 60 ? 'left' : 'right'
  return dock.y > 50 ? 'above' : 'below'
}
// A row far right lines the shelf up with its right end, so it stays on
// screen (the cards flip there too).
export function shelfAlignEnd (dock: { x: number, vertical: boolean }): boolean {
  return !dock.vertical && dock.x > 55
}
