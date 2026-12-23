// Where a widget sits: a spot on the screen, in percent, and which point of the
// widget is held there. Growing, it grows away from that point.
import type { Anchor } from './widgets'

// Top, center, bottom, then left, center, right.
export const HOLD_POINTS = ['tl', 'tc', 'tr', 'cl', 'cc', 'cr', 'bl', 'bc', 'br'] as const

const SHARE: Record<string, number> = { t: 0, l: 0, c: 0.5, b: 1, r: 1 }

/** How far across and down the widget its held point is, from 0 to 1. */
export function holdPoint (pos: string): { x: number, y: number } {
  return { x: SHARE[pos[1]], y: SHARE[pos[0]] }
}

// The widest it can be, in percent of the screen, without leaving it.
function room (at: number, share: number): number {
  if (share === 0) return 100 - at
  return share === 1 ? at : 2 * Math.min(at, 100 - at)
}

/** Styles that hold a widget at its anchor. `shift` (px) draws it off its spot;
 *  `floor` (px) is a usable size it keeps near a screen edge. */
export function anchoredStyle (anchor: Anchor, shift: { x: number, y: number }, floor: { w: number, h: number }) {
  const { x, y } = holdPoint(anchor.pos)
  const place = (at: number, px: number) => px ? `calc(${at}% + ${px}px)` : `${at}%`
  return {
    left: place(anchor.x, shift.x),
    top: place(anchor.y, shift.y),
    maxWidth: `max(${room(anchor.x, x)}%, ${floor.w}px)`,
    maxHeight: `max(${room(anchor.y, y)}%, ${floor.h}px)`,
    // None at the top left: text stays on whole pixels.
    transform: x || y ? `translate(${-100 * x}%, ${-100 * y}%)` : undefined
  }
}

/** A handle on a held point of the widget. */
export function handleOnWidget (pos: string) {
  const { x, y } = holdPoint(pos)
  return { left: `calc(${100 * x}% - 0.5rem)`, top: `calc(${100 * y}% - 0.5rem)` }
}

/** The handle at the anchor itself, kept whole on the screen. */
export function handleOnScreen (anchor: Anchor) {
  const inside = (at: number) => `clamp(0%, calc(${at}% - 0.5rem), calc(100% - 1rem))`
  return { left: inside(anchor.x), top: inside(anchor.y) }
}

const HANDLE_SETS: Record<string, (pos: string) => boolean> = {
  'center': pos => pos === 'cc',
  'corners': pos => !pos.includes('c'),
  'top-bottom': pos => pos[0] !== 'c'
}

/** The points a widget may be held by: its own list, a named set, or all of them. */
export function allowedPoints (handles: string | string[] | undefined): readonly string[] {
  if (Array.isArray(handles)) return handles
  if (!handles) return HOLD_POINTS
  const inSet = HANDLE_SETS[handles]
  return inSet ? HOLD_POINTS.filter(inSet) : []
}
