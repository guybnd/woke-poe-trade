// Drag a row out to pin it (WOKEPOET-1039): press on any item row (a row with
// the item tooltip: a trade listing's item, a currency, a card...), drag it past
// its window's edge and let go. A small card with the item and its poe.ninja
// price stays there, like every pin (PinFrame: move it, fade it, close it).
// Let go inside the window and nothing happens, so a short slip never pins.
import type { ItemTipRef } from '../ui/tooltip/item-tip'
import type { Game } from '../game'
import type { Pin, PinSpot } from './pins'

// How far the mouse goes before a press becomes a drag.
export const DRAG_START_PX = 8

export type ItemPin = Omit<Pin, 'opacity' | 'spots'> & { at?: PinSpot }

/** The pin an item makes: one per item and game. */
export function itemPinOf (ref: ItemTipRef, game: Game, at?: PinSpot): ItemPin {
  const data: Record<string, string> = { name: ref.name, game }
  if (ref.type) data.type = ref.type
  if (ref.variant) data.variant = ref.variant
  return {
    id: `item:${game}:${ref.name}:${ref.variant ?? ''}`,
    kind: 'item-price',
    // Not the bare name: the card under it is the item's row (with its tooltip).
    title: `${ref.name} price`,
    icon: 'fas fa-coins',
    data,
    ...(at ? { at } : {})
  }
}

/** Where a drop lands, in percent of the window (pins keep spots that way). */
export function spotAt (x: number, y: number, width: number, height: number): PinSpot {
  return { x: (x / Math.max(1, width)) * 100, y: (y / Math.max(1, height)) * 100 }
}

type Box = { left: number, top: number, right: number, bottom: number }

/** Whether a point is past a box's edge. */
export function outside (box: Box, x: number, y: number): boolean {
  return x < box.left || x > box.right || y < box.top || y > box.bottom
}

/** A window's box on screen. Its widget element may draw no box of its own
 *  (display: contents): then the union of what it holds. */
export function boxOf (el: Element): Box {
  const r = el.getBoundingClientRect()
  if (r.width > 0 && r.height > 0) return r
  let box: Box | null = null
  for (const c of el.children) {
    const b = boxOf(c)
    if (b.right <= b.left || b.bottom <= b.top) continue
    box = box
      ? { left: Math.min(box.left, b.left), top: Math.min(box.top, b.top), right: Math.max(box.right, b.right), bottom: Math.max(box.bottom, b.bottom) }
      : { left: b.left, top: b.top, right: b.right, bottom: b.bottom }
  }
  return box ?? r
}

let installed = false

export function installDragToPin (opts: {
  refOf: (el: Element | null) => ItemTipRef | null
  game: () => Game
  pin: (p: ItemPin) => void
}) {
  if (installed) return
  installed = true
  let start: { x: number, y: number, ref: ItemTipRef, from: HTMLElement } | null = null
  let ghost: HTMLElement | null = null
  let swallow = false

  function end () {
    start = null
    ghost?.remove()
    ghost = null
    document.documentElement.classList.remove('w-pin-dragging')
    window.removeEventListener('mousemove', move, true)
    window.removeEventListener('mouseup', up, true)
  }

  function move (e: MouseEvent) {
    if (!start) return
    if (!(e.buttons & 1)) { end(); return }
    if (!ghost) {
      if (Math.hypot(e.clientX - start.x, e.clientY - start.y) < DRAG_START_PX) return
      ghost = document.createElement('div')
      ghost.className = 'w-pin-ghost'
      ghost.dataset.pinGhost = ''
      ghost.dataset.noItemTip = 'the row being dragged, its own row has the tooltip'
      ghost.textContent = start.ref.name
      document.body.appendChild(ghost)
      document.documentElement.classList.add('w-pin-dragging')
      window.getSelection()?.removeAllRanges()
    }
    const out = outside(boxOf(start.from), e.clientX, e.clientY)
    ghost.toggleAttribute('data-out', out)
    ghost.style.transform = `translate(${e.clientX + 12}px, ${e.clientY + 8}px)`
  }

  function up (e: MouseEvent) {
    const s = start
    const dragged = ghost != null
    end()
    if (!s || !dragged) return
    // The release would click whatever is under it.
    swallow = true
    setTimeout(() => { swallow = false }, 0)
    if (!outside(boxOf(s.from), e.clientX, e.clientY)) return
    opts.pin(itemPinOf(s.ref, opts.game(), spotAt(e.clientX, e.clientY, window.innerWidth, window.innerHeight)))
  }

  window.addEventListener('mousedown', (e) => {
    if (e.button !== 0 || e.ctrlKey || e.shiftKey || e.altKey || e.metaKey) return
    const t = e.target instanceof Element ? e.target : null
    // Fields, and rows that already drag (sortable lists), keep their own press.
    if (!t || t.closest('input, textarea, select, [draggable="true"], [data-no-pin-drag]')) return
    const from = t.closest<HTMLElement>('[id^="widget-"]')
    const ref = from && opts.refOf(t)
    if (!from || !ref || !ref.name) return
    start = { x: e.clientX, y: e.clientY, ref, from }
    window.addEventListener('mousemove', move, true)
    window.addEventListener('mouseup', up, true)
  })
  window.addEventListener('click', (e) => {
    if (!swallow) return
    swallow = false
    e.stopPropagation()
    e.preventDefault()
  }, true)
}
