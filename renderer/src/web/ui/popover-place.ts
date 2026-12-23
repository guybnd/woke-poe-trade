// Where a popover goes: beside its target on the side asked for, on the other
// side (or lined up with the target's other end) where it wouldn't fit there,
// and moved along the target to stay inside its window. All in screen px.
export type Side = 'top' | 'bottom' | 'left' | 'right'
export type Placement = Side | `${Side}-start` | `${Side}-end`
type Align = 'start' | 'end' | undefined
export interface Box { left: number, top: number, right: number, bottom: number }

/** The part of `a` that is inside `b`. */
export const cut = (a: Box, b: Box): Box => ({
  left: Math.max(a.left, b.left),
  top: Math.max(a.top, b.top),
  right: Math.min(a.right, b.right),
  bottom: Math.min(a.bottom, b.bottom)
})

/** `box`, `by` smaller on every side (or larger, below 0). */
export const inset = (box: Box, by: number): Box =>
  ({ left: box.left + by, top: box.top + by, right: box.right - by, bottom: box.bottom - by })

export const holds = (box: Box, x: number, y: number) =>
  x >= box.left && x <= box.right && y >= box.top && y <= box.bottom

const OTHER_SIDE: Record<Side, Side> = { top: 'bottom', bottom: 'top', left: 'right', right: 'left' }
const upright = (side: Side) => side === 'top' || side === 'bottom'

function besides (target: Box, w: number, h: number, side: Side, align: Align, gap: number): Box {
  const along = (start: number, end: number, size: number) =>
    align === 'start' ? start : align === 'end' ? end - size : (start + end - size) / 2
  const left = side === 'left'
    ? target.left - gap - w
    : side === 'right' ? target.right + gap : along(target.left, target.right, w)
  const top = side === 'top'
    ? target.top - gap - h
    : side === 'bottom' ? target.bottom + gap : along(target.top, target.bottom, h)
  return { left, top, right: left + w, bottom: top + h }
}

const within = (n: number, min: number, max: number) => Math.max(min, Math.min(n, max))

export interface Placed {
  side: Side
  left: number
  top: number
  /** The target's middle, from the popover's own left (or top) edge. */
  arrow: number
}

export function placePopover (o: {
  target: Box
  width: number
  height: number
  placement: Placement
  gap: number
  /** What the popover would be cut off by: it changes sides to fit in this. */
  clip: Box
  /** What it stays inside of, moving along its target. */
  bounds: Box
}): Placed {
  const [side, align] = o.placement.split('-') as [Side, Align]
  const at = (s: Side, a: Align) => besides(o.target, o.width, o.height, s, a, o.gap)
  const roomOn = (s: Side, b: Box) => ({
    top: b.top - o.clip.top, bottom: o.clip.bottom - b.bottom, left: b.left - o.clip.left, right: o.clip.right - b.right
  })[s] >= 0
  const fitsAlong = (s: Side, b: Box) => upright(s)
    ? b.left >= o.clip.left && b.right <= o.clip.right
    : b.top >= o.clip.top && b.bottom <= o.clip.bottom

  const otherEnd: Align = align && (align === 'start' ? 'end' : 'start')
  const spots = [side, OTHER_SIDE[side]].flatMap(s =>
    (align ? [align, otherEnd] : [align]).map(a => ({ side: s, box: at(s, a) })))
  const best = spots.find(s => roomOn(s.side, s.box) && fitsAlong(s.side, s.box)) ??
    spots.find(s => roomOn(s.side, s.box)) ?? spots[0]

  let { left, top } = best.box
  if (upright(best.side)) left = within(left, o.bounds.left, o.bounds.right - o.width)
  else top = within(top, o.bounds.top, o.bounds.bottom - o.height)
  const arrow = upright(best.side)
    ? (o.target.left + o.target.right) / 2 - left
    : (o.target.top + o.target.bottom) / 2 - top
  return { side: best.side, left, top, arrow }
}

/** Whether the pointer is still with an open popover: on it, on its target,
 *  or in the gap between them. */
export function pointerStays (x: number, y: number, target: Box, pop: Box, side: Side, gap: number): boolean {
  const reach = inset(pop, -2)
  if (side === 'bottom') reach.top -= gap
  else if (side === 'top') reach.bottom += gap
  else if (side === 'right') reach.left -= gap
  else reach.right += gap
  return holds(reach, x, y) || holds(target, x, y)
}
