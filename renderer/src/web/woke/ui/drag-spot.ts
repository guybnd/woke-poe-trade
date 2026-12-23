// Dragging an on-screen pop-up by a handle (the big-hit popup): moves
// its top centre with the pointer, kept on screen, as a share of the screen so
// the spot holds at any resolution. `onMove` gets each step; `done` once, when
// the drag ends (pointer-drag.ts, or the capture lost when the overlay closes).
import { followPointer } from './pointer-drag'

export interface Spot { x: number, y: number }

// `el` takes the pointer (the handle); `box` is what moves (measured), by default the same.
// `slack`: a press that moves less than this many px is a click, not a drag.
// `end` runs once either way. Returns a stop function, for a pop-up closed mid-drag.
export function dragSpot (e: PointerEvent, el: HTMLElement, onMove: (spot: Spot, done: boolean) => void, boxEl: HTMLElement = el, { slack = 0, end }: { slack?: number, end?: () => void } = {}): () => void {
  if (e.button !== 0) return () => {}
  e.preventDefault()
  const box = boxEl.getBoundingClientRect()
  const dx = e.clientX - (box.left + box.width / 2)
  const dy = e.clientY - box.top
  const halfW = Math.min(0.5, box.width / 2 / window.innerWidth)
  try { el.setPointerCapture(e.pointerId) } catch {}
  const at = (ev: PointerEvent): Spot => ({
    // Its centre, kept far enough in that no edge leaves the screen.
    x: Math.min(1 - halfW, Math.max(halfW, (ev.clientX - dx) / window.innerWidth)),
    y: Math.max(0, Math.min(1 - box.height / window.innerHeight, (ev.clientY - dy) / window.innerHeight))
  })
  let last: Spot | null = null
  const stop = followPointer((ev) => {
    if (!last && Math.hypot(ev.clientX - e.clientX, ev.clientY - e.clientY) < slack) return
    last = at(ev)
    onMove(last, false)
  }, () => {
    el.removeEventListener('lostpointercapture', stop)
    if (last) onMove(last, true)
    end?.()
  })
  el.addEventListener('lostpointercapture', stop)
  return stop
}

// Fixed-position style for a spot; none keeps the pop-up's own default place.
export function spotStyle (spot: Spot | null | undefined): Record<string, string> | undefined {
  return spot ? { position: 'fixed', left: `${spot.x * 100}%`, top: `${spot.y * 100}%`, width: 'max-content', transform: 'translateX(-50%)' } : undefined
}
